// server-books.js: a server's books (docs/design/money-page.md, 2026-12-22): what running a server
// costs, what comes in, and every payment its owner wrote down, published for anyone to read.
//
// The twin of crates/humanity-protocol/src/server_books.rs, whose comments hold the why: the shape and
// its limits, the one encoding, the rule that a published line stays, and the page's arithmetic.
// scripts/tests/fixtures/server-books-v1.json holds the two to the same bytes, the same refusals and the
// same sums (scripts/tests/server-books-web.test.js here, server_books_tests.rs there): change them
// together.
//
// Who draws with it: web/shared/money-view.js (the Donate page's Money part and the editor's preview);
// who writes with it: web/pages/server-settings-books.js.

import { cborArray, cborMap, cborText, decodeCanonicalCbor } from './canonical-cbor.js';
import { buildSignedObject, verifyObjectSubmission } from './pq-object.js';

/** The signed object's type. */
export const OBJECT_TYPE = 'server_books_v1';

// The limits (server_books.rs).
export const BOOKS_MAX = 20;
export const ITEMS_MAX = 200;
export const ENTRIES_MAX = 1500;
export const HOLDINGS_MAX = 200;
export const PAYLOAD_MAX = 256 * 1024;
export const ID_MAX = 32;
export const TITLE_MAX = 80;
export const NAME_MAX = 80;
export const WHO_MAX = 60;
export const BOOK_NOTE_MAX = 2000;
export const NOTE_LANGUAGES_MAX = 20;
export const COVERS_MAX = 120;
export const ENTRY_NOTE_MAX = 200;
export const LINK_MAX = 300;
export const CENTS_MAX = 1000000000;
/** After this many days a holding is marked as not updated since its day. */
export const HOLDING_STALE_DAYS = 31;

const DAY_MS = 86400000;

// ── The four shapes: a field's name, its kind, and whether it may be left out. An optional field that
// is empty (or false) is never written, so the books have one set of bytes. ──────────────────────────
const T = 'text';
const SHAPES = {
  // `coin` makes it a coin's book, which is kept apart from the server's money (server_books.rs).
  books: [['id', T], ['title', T], ['note', T, true], ['note_in', 'texts', true], ['counts_for_server', 'bool', true], ['coin', T, true], ['covers', T, true], ['complete_since', T, true]],
  // `kind`: what kind of income it is, an id (server_books.rs says where the kinds are).
  items: [['id', T], ['book', T], ['name', T], ['paid_to_or_by', T], ['in_or_out', 'way'], ['kind', T, true], ['amount', T], ['currency', T],
    ['usd_about', T, true], ['every', 'every'], ['next_due', T, true], ['link', T, true], ['ended', T, true], ['replaced_by', T, true]],
  entries: [['id', T], ['book', T], ['date', T], ['name', T], ['paid_to_or_by', T], ['in_or_out', 'way'], ['kind', T, true], ['amount', T], ['currency', T],
    ['usd_then', T, true], ['regular_item', T, true], ['note', T, true], ['coin_amount', T, true], ['held_after', T, true], ['promotion', 'bool', true],
    ['post_says_paid', 'bool', true], ['link', T, true], ['corrected', T, true], ['replaced_by', T, true]],
  holdings: [['id', T], ['book', T], ['what', T], ['amount', T], ['as_of', T], ['corrected', T, true]],
};
const LISTS = ['books', 'items', 'entries', 'holdings'];
const WORDS = { way: ['in', 'out'], every: ['month', 'year'] };

/** Books with nothing in them. */
export function empty() {
  return { books: [], items: [], entries: [], holdings: [] };
}

/** Is it a plain object, the way a line and a note's languages are kept? */
const isMap = (v) => !!v && typeof v === 'object' && !Array.isArray(v) && !(v instanceof Uint8Array);
/** Is a field's value the empty one, which is never written? */
const isEmpty = (v) => v === undefined || v === '' || v === false || (isMap(v) && Object.keys(v).length === 0);

/** A line of `list` with every field there: what is left out reads as empty (false for a switch). */
export function filled(list, line) {
  const out = {};
  for (const [name, kind] of SHAPES[list]) {
    const v = line[name];
    // The languages in one order, so two copies of the same books compare as the same.
    if (kind === 'texts') out[name] = Object.fromEntries(Object.keys(v || {}).sort().map((k) => [k, v[k]]));
    else out[name] = kind === 'bool' ? v === true : (v === undefined ? '' : v);
  }
  return out;
}

/** The books with every field of every line there, from an object that may leave empty ones out. */
export function whole(b) {
  const out = {};
  for (const list of LISTS) out[list] = (b[list] || []).map((line) => filled(list, line));
  return out;
}

/** The books as they are kept and compared: empty fields left out, fields in the shape's order. */
export function written(b) {
  const out = {};
  for (const list of LISTS) {
    out[list] = b[list].map((line) => {
      const row = {};
      for (const [name, , optional] of SHAPES[list]) {
        if (!optional || !isEmpty(line[name])) row[name] = line[name];
      }
      return row;
    });
  }
  return out;
}

// ── What is refused ──────────────────────────────────────────────────────────────────────────────

/** Why books are refused: a code (`books.problem_<code>`), the list and the line's id. */
export function problemOf(code, list, id) {
  return { code, list, id: id || '' };
}

export const isId = (id) => typeof id === 'string' && /^[a-z0-9-]{1,32}$/.test(id);
export const isCurrency = (c) => typeof c === 'string' && /^[A-Z0-9]{2,10}$/.test(c);
/** A language's code, as the files in data/i18n are named. */
export const isLanguage = (code) => /^[a-z-]{2,8}$/.test(code);

/** A web address a person may open: https, printable ASCII, no quote, angle bracket, backslash or space. */
export function isLink(link) {
  return typeof link === 'string' && link.length <= LINK_MAX && /^https:\/\/[^/\s][\x21-\x7e]*$/.test(link) && !/["<>\\`]/.test(link) && /^[\x21-\x7e]+$/.test(link);
}

// Control characters, then the marks nobody sees (those that turn text round, the spaces of no width).
const CONTROL = /[\u0000-\u001f\u007f-\u009f]/;
const UNSEEN = /[\u061c\u200b\u200e\u200f\u202a-\u202e\u2066-\u2069\ufeff]/;
// What Rust's `trim` takes off an end (Unicode's White_Space).
const SPACE_END = /^[\s\u0085]|[\s\u0085]$/;

/** Words that may be shown: at most `max` characters, no space at either end, nothing unseen. */
export function words(text, max, lines) {
  if (typeof text !== 'string') return false;
  const plain = lines ? text.replace(/\n/g, ' ') : text;
  if (CONTROL.test(plain) || UNSEEN.test(text) || SPACE_END.test(text)) return false;
  // Half of a surrogate pair is no character: Rust's text cannot hold one.
  if (/[\ud800-\udbff](?![\udc00-\udfff])|(?<![\ud800-\udbff])[\udc00-\udfff]/.test(text)) return false;
  return [...text].length <= max;
}

/** The digits before and after the dot of a plain amount, or null. */
function splitAmount(text, decimals) {
  const m = typeof text === 'string' ? /^(0|[1-9][0-9]{0,14})(?:\.([0-9]+))?$/.exec(text) : null;
  if (!m || (m[2] || '').length > decimals) return null;
  return [m[1], m[2] || ''];
}

/** An amount of dollars in cents, or null: at most two digits after the dot, more than nothing. */
export function cents(text) {
  const p = splitAmount(text, 2);
  if (!p || p[0].length > 8) return null;
  const c = Number(p[0]) * 100 + Number((p[1] + '00').slice(0, 2));
  return c >= 1 && c <= CENTS_MAX ? c : null;
}

/** Is it a plain amount of any currency or thing, more than nothing? */
export function isAmount(text) {
  const p = splitAmount(text, 9);
  return !!p && /[1-9]/.test(p[0] + p[1]);
}

function lineCents(amount, currency, usd) {
  if (currency === 'USD') return usd === '' ? cents(amount) : null;
  return isCurrency(currency) && isAmount(amount) ? cents(usd) : null;
}

/** What a regular item comes to each time, in US cents. */
export const itemCents = (i) => lineCents(i.amount, i.currency, i.usd_about) || 0;
/** What a payment came to, in US cents. */
export const entryCents = (e) => lineCents(e.amount, e.currency, e.usd_then) || 0;

// ── Days ─────────────────────────────────────────────────────────────────────────────────────────

/** The day number of `YYYY-MM-DD`, or null when it is not a real date. */
export function parseDate(s) {
  const m = typeof s === 'string' ? /^(\d{4})-(\d{2})-(\d{2})$/.exec(s) : null;
  if (!m) return null;
  const day = dayOf(Number(m[1]), Number(m[2]), Number(m[3]));
  return dateString(day) === s ? day : null;
}

function dayOf(y, m, d) {
  const at = new Date(0);
  at.setUTCFullYear(y, m - 1, d); // Date.UTC reads years 0 to 99 as 1900 and on.
  return Math.round(at.getTime() / DAY_MS);
}

/** `YYYY-MM-DD` for a day number. */
export function dateString(day) {
  const at = new Date(day * DAY_MS);
  const pad = (n, w) => String(n).padStart(w, '0');
  return `${pad(at.getUTCFullYear(), 4)}-${pad(at.getUTCMonth() + 1, 2)}-${pad(at.getUTCDate(), 2)}`;
}

/** The day `n` months after `day`: the same day of the month, or the month's last day. */
export function addMonths(day, n) {
  const at = new Date(day * DAY_MS);
  const months = at.getUTCFullYear() * 12 + at.getUTCMonth() + n;
  const y = Math.floor(months / 12);
  const m = months - y * 12 + 1;
  const last = new Date(dayOf(y, m + 1, 1) * DAY_MS - DAY_MS).getUTCDate();
  return dayOf(y, m, Math.min(at.getUTCDate(), last));
}

/** The day a signed object says it was made. */
export const dayOfMs = (ms) => Math.floor(ms / DAY_MS);

/** The day an item is next due on or after `today`, or null (server_books.rs `due_from`). */
export function dueFrom(i, today) {
  if (i.ended) return null;
  const first = parseDate(i.next_due);
  if (first === null) return null;
  if (first >= today) return first;
  const step = i.every === 'year' ? 12 : 1;
  const a = new Date(first * DAY_MS);
  const b = new Date(today * DAY_MS);
  const months = (b.getUTCFullYear() - a.getUTCFullYear()) * 12 + b.getUTCMonth() - a.getUTCMonth();
  const n = Math.floor(months / step) * step;
  const day = addMonths(first, n);
  return day >= today ? day : addMonths(first, n + step);
}

// ── The check of the whole ───────────────────────────────────────────────────────────────────────

/** The first problem in books (every field there) published on `day`, or null. */
export function problem(b, day) {
  const all = (code) => problemOf(code, 'books');
  if (b.books.length > BOOKS_MAX || b.items.length > ITEMS_MAX || b.entries.length > ENTRIES_MAX || b.holdings.length > HOLDINGS_MAX) return all('too_many');
  const past = (d) => { const n = parseDate(d); return n !== null && n <= day + 1; };
  const mark = (d) => d === '' || past(d);

  const books = new Map();
  for (const k of b.books) {
    const bad = (code) => problemOf(code, 'book', k.id);
    if (!isId(k.id) || books.has(k.id)) return bad('id');
    books.set(k.id, k);
    const notes = Object.entries(k.note_in);
    if (!k.title || !words(k.title, TITLE_MAX, false) || !words(k.note, BOOK_NOTE_MAX, true) || notes.length > NOTE_LANGUAGES_MAX
      || !notes.every(([code, n]) => isLanguage(code) && n && words(n, BOOK_NOTE_MAX, true))) return bad('words');
    if (!mark(k.complete_since)) return bad('date');
    if (!k.coin) {
      if (k.covers) return bad('coin_book');
      continue;
    }
    if (!isCurrency(k.coin) || k.counts_for_server) return bad('coin_book');
    if (!k.note) return bad('coin_note');
    // A figure that does not say what it counts can mislead while every line of it is true.
    if (!k.covers) return bad('coin_covers');
    if (!words(k.covers, COVERS_MAX, false)) return bad('words');
  }

  const items = new Map(b.items.map((i) => [i.id, i]));
  if (items.size !== b.items.length) return all('id');
  for (const i of b.items) {
    const bad = (code) => problemOf(code, 'item', i.id);
    if (!isId(i.id)) return bad('id');
    if (!books.has(i.book)) return bad('no_book');
    if (books.get(i.book).coin) return bad('coin_book');
    if (!i.name || !words(i.name, NAME_MAX, false) || !i.paid_to_or_by || !words(i.paid_to_or_by, WHO_MAX, false)) return bad('words');
    if (!kindFits(i.kind, i.in_or_out === 'in')) return bad('kind');
    if (lineCents(i.amount, i.currency, i.usd_about) === null) return bad('amount');
    if (!(i.next_due === '' || parseDate(i.next_due) !== null) || !mark(i.ended)) return bad('date');
    if (!(i.link === '' || isLink(i.link))) return bad('link');
    if (i.replaced_by && (!i.ended || i.replaced_by === i.id || !items.has(i.replaced_by))) return bad('replaced');
  }

  const entries = new Set(b.entries.map((e) => e.id));
  if (entries.size !== b.entries.length) return all('id');
  for (const e of b.entries) {
    const bad = (code) => problemOf(code, 'entry', e.id);
    if (!isId(e.id)) return bad('id');
    const book = books.get(e.book);
    if (!book) return bad('no_book');
    if (!coinLine(e, book)) return bad('coin_line');
    // A trade is its two sides: it has no name and nobody it was paid to.
    const named = isTrade(e) ? !e.name && !e.paid_to_or_by : e.name && e.paid_to_or_by;
    if (!named || !words(e.name, NAME_MAX, false) || !words(e.paid_to_or_by, WHO_MAX, false) || !words(e.note, ENTRY_NOTE_MAX, false)) return bad('words');
    if (!kindFits(e.kind, e.in_or_out === 'in' && !isTrade(e))) return bad('kind');
    // A coin's book may leave out what an amount was worth in dollars.
    const worth = lineCents(e.amount, e.currency, e.usd_then) !== null
      || (book.coin && !e.usd_then && e.currency !== 'USD' && isCurrency(e.currency) && isAmount(e.amount));
    if (!worth || (isTrade(e) && !(isAmount(e.coin_amount) && (e.held_after === '0' || isAmount(e.held_after))))) return bad('amount');
    if (!(e.link === '' || isLink(e.link))) return bad('link');
    if (!past(e.date) || !mark(e.corrected)) return bad('date');
    if (e.regular_item && !(items.has(e.regular_item) && items.get(e.regular_item).book === e.book)) return bad('no_item');
    if (e.replaced_by && (!e.corrected || e.replaced_by === e.id || !entries.has(e.replaced_by))) return bad('replaced');
  }

  const holdings = new Set();
  for (const h of b.holdings) {
    const bad = (code) => problemOf(code, 'holding', h.id);
    if (!isId(h.id) || holdings.has(h.id)) return bad('id');
    holdings.add(h.id);
    if (!books.has(h.book)) return bad('no_book');
    if (!h.what || !words(h.what, NAME_MAX, false)) return bad('words');
    if (!isAmount(h.amount)) return bad('amount');
    if (!past(h.as_of) || !mark(h.corrected)) return bad('date');
  }
  return null;
}

/** Is it a trade of the coin its book is about? */
export const isTrade = (e) => !!(e.coin_amount || e.held_after);

/** Does a line say what kind of income it is exactly when it is income? Any id will do (server_books.rs). */
const kindFits = (kind, income) => (income ? isId(kind) : kind === '');

/** Do the fields of a coin's book stand only where they mean something (server_books.rs `coin_line`)? */
function coinLine(e, book) {
  const trade = isTrade(e);
  if ((trade || e.promotion) && !book.coin) return false;
  if (!e.coin_amount !== !e.held_after || (trade && (e.promotion || e.currency === book.coin))) return false;
  return e.promotion ? e.in_or_out === 'out' : !e.post_says_paid && !e.link;
}

// ── The one encoding ─────────────────────────────────────────────────────────────────────────────

const TRUE = new Uint8Array([0xf5]);
const value = (v) => (v === true ? TRUE : isMap(v) ? cborMap(Object.keys(v).map((k) => [cborText(k), cborText(v[k])])) : cborText(v));

/** The payload bytes of the books. */
export function encode(b) {
  const rows = written(b);
  return cborMap(LISTS.map((list) => [
    cborText(list),
    cborArray(rows[list].map((row) => cborMap(Object.keys(row).map((k) => [cborText(k), value(row[k])])))),
  ]));
}

/** The books the payload holds, published on `day`: `{books}` or `{problem}`. */
export function decode(payload, day) {
  if (payload.length > PAYLOAD_MAX) return { problem: problemOf('too_big', 'books') };
  const shape = { problem: problemOf('shape', 'books') };
  let read;
  try { read = decodeCanonicalCbor(payload); } catch (_) { return shape; }
  if (!isMap(read) || Object.keys(read).length !== LISTS.length) return shape;
  for (const list of LISTS) {
    if (!Array.isArray(read[list])) return shape;
    const fields = new Map(SHAPES[list].map((f) => [f[0], f]));
    for (const line of read[list]) {
      if (!isMap(line)) return shape;
      for (const k of Object.keys(line)) {
        const f = fields.get(k);
        if (!f) return shape;
        const v = line[k];
        if (f[1] === 'bool' ? v !== true : f[1] === 'texts' ? !isMap(v) || Object.values(v).some((x) => typeof x !== 'string') : typeof v !== 'string') return shape;
        if (WORDS[f[1]] && !WORDS[f[1]].includes(v)) return shape;
        if (f[2] && isEmpty(v)) return shape; // An empty field written out: not the one form.
      }
      for (const [name, , optional] of SHAPES[list]) if (!optional && line[name] === undefined) return shape;
    }
  }
  const books = whole(read);
  const p = problem(books, day);
  return p ? { problem: p } : { books };
}

// ── A published line stays ───────────────────────────────────────────────────────────────────────

/** Does any line of `b` belong to the book `id`? */
export const holdsLines = (b, id) => ['items', 'entries', 'holdings'].some((list) => b[list].some((l) => l.book === id));

// The list, its name in a problem, the fields that may change, and the field that marks a line.
const STAYING = [
  ['items', 'item', ['next_due', 'link'], 'ended'],
  ['entries', 'entry', [], 'corrected'],
  ['holdings', 'holding', [], 'corrected'],
];

/** Why `now` may not take the place of `was`, or null (server_books.rs `refusal_after`). */
export function refusalAfter(was, wasDay, now, nowDay) {
  const markOk = (a, b) => (a ? a === b : (b === '' || (parseDate(b) !== null && parseDate(b) >= wasDay - 1 && parseDate(b) <= nowDay + 1)));
  const books = new Map(now.books.map((b) => [b.id, b]));
  for (const b of was.books.filter((k) => holdsLines(was, k.id))) {
    if (!books.has(b.id)) return problemOf('missing', 'book', b.id);
    // What was said to be about a coin stays about that coin, and never becomes the server's money.
    if (books.get(b.id).coin !== b.coin) return problemOf('changed', 'book', b.id);
  }
  for (const [list, name, free, mark] of STAYING) {
    const there = new Map(now[list].map((l) => [l.id, l]));
    for (const a of was[list]) {
      const b = there.get(a.id);
      if (!b) return problemOf('missing', name, a.id);
      const facts = SHAPES[list].map((f) => f[0]).filter((f) => !free.includes(f) && f !== mark && f !== 'replaced_by');
      if (facts.some((f) => a[f] !== b[f])) return problemOf('changed', name, a.id);
      if (!markOk(a[mark], b[mark]) || (a[mark] && (a.replaced_by || '') !== (b.replaced_by || ''))) return problemOf('mark', name, a.id);
    }
  }
  return null;
}

/** An owner's draft brought onto what is published now (server_books.rs `onto_published`). */
export function ontoPublished(published, draft) {
  const out = { books: draft.books.map((b) => ({ ...b })) };
  for (const b of published.books.filter((k) => holdsLines(published, k.id))) {
    const at = out.books.findIndex((k) => k.id === b.id);
    if (at < 0) out.books.push({ ...b });
    else if (out.books[at].coin !== b.coin) out.books[at] = { ...b };
  }
  for (const [list, , free, mark] of STAYING) {
    const drafted = new Map(draft[list].map((l) => [l.id, l]));
    const there = new Set(published[list].map((l) => l.id));
    out[list] = published[list].map((a) => {
      const line = { ...a };
      const d = drafted.get(a.id);
      if (d) {
        for (const f of free) line[f] = d[f];
        if (!a[mark]) {
          line[mark] = d[mark];
          if ('replaced_by' in a) line.replaced_by = d.replaced_by;
        }
      }
      return line;
    }).concat(draft[list].filter((l) => !there.has(l.id)).map((l) => ({ ...l })));
  }
  return out;
}

// ── The page's arithmetic ────────────────────────────────────────────────────────────────────────

const monthCents = (twelfths) => Math.floor((twelfths + 6) / 12);
const itemTwelfths = (i) => (i.ended ? 0 : i.every === 'month' ? itemCents(i) * 12 : itemCents(i));

/** An ordinary month of the books that count for the server, in cents. */
export function ordinaryMonth(b) {
  const counting = new Set(b.books.filter((k) => k.counts_for_server).map((k) => k.id));
  const sum = { in: 0, out: 0 };
  for (const i of b.items) if (counting.has(i.book)) sum[i.in_or_out] += itemTwelfths(i);
  return { in: monthCents(sum.in), out: monthCents(sum.out) };
}

const utf8 = new TextEncoder();
function byBytes(a, b) {
  const x = utf8.encode(a);
  const y = utf8.encode(b);
  for (let i = 0; i < Math.min(x.length, y.length); i++) if (x[i] !== y[i]) return x[i] - y[i];
  return x.length - y.length;
}
const cmp = (a, b) => (a < b ? -1 : a > b ? 1 : 0);

/** The kinds of income some lines are, each once, in the order they are met: of the lines that still stand,
 * or of all of them when none does (server_books.rs `kinds`). */
function kindsOf(b, items, entries) {
  const lines = items.map((n) => [b.items[n].kind, !b.items[n].ended]).concat(entries.map((n) => [b.entries[n].kind, !b.entries[n].corrected]));
  const any = lines.some(([, stands]) => stands);
  return [...new Set(lines.filter(([kind, stands]) => (stands || !any) && kind).map(([kind]) => kind))];
}

/** The costs or the income of one book as bars, the largest first (server_books.rs `group`). */
export function group(b, id, way, today) {
  const by = new Map();
  const of = (who) => {
    if (!by.has(who)) by.set(who, { twelfths: 0, total: 0, items: [], entries: [] });
    return by.get(who);
  };
  b.items.forEach((i, n) => {
    if (i.book !== id || i.in_or_out !== way) return;
    const s = of(i.paid_to_or_by);
    s.twelfths += itemTwelfths(i);
    s.items.push(n);
  });
  b.entries.forEach((e, n) => {
    if (e.book !== id || e.in_or_out !== way) return;
    const s = of(e.paid_to_or_by);
    if (!e.corrected) s.total += entryCents(e);
    s.entries.push(n);
  });
  let twelfths = 0;
  let total = 0;
  for (const s of by.values()) { twelfths += s.twelfths; total += s.total; }
  const byTotal = total > 0;
  const rank = (n) => {
    const i = b.items[n];
    if (i.ended) return [2, -(parseDate(i.ended) || 0), n];
    const due = dueFrom(i, today);
    return due === null ? [1, 0, n] : [0, due, n];
  };
  const bars = [...by].map(([who, s]) => {
    const part = byTotal ? s.total : s.twelfths;
    const all = byTotal ? total : twelfths;
    s.items.sort((x, y) => { const p = rank(x); const q = rank(y); return p[0] - q[0] || p[1] - q[1] || p[2] - q[2]; });
    s.entries.sort(newest(b));
    return {
      who,
      month: monthCents(s.twelfths),
      total: s.total,
      // BigInt: a very large part times 20,000 is more than a Number holds exactly.
      share: all > 0 ? Number((BigInt(part) * 20000n + BigInt(all)) / (BigInt(all) * 2n)) : 0,
      items: s.items,
      entries: s.entries,
      kinds: kindsOf(b, s.items, s.entries),
    };
  });
  bars.sort((x, y) => y.total - x.total || y.month - x.month || byBytes(x.who, y.who));
  return { month: monthCents(twelfths), total, byTotal, bars };
}

/** A bar's payments by month, newest first: `[{month: 'YYYY-MM', total, entries}]`. */
export function byMonth(b, entries) {
  const out = [];
  for (const n of entries) {
    const e = b.entries[n];
    const month = e.date.slice(0, 7);
    if (!out.length || out[out.length - 1].month !== month) out.push({ month, total: 0, entries: [] });
    const last = out[out.length - 1];
    if (!e.corrected) last.total += entryCents(e);
    last.entries.push(n);
  }
  return out;
}

// ── What came in, month by month ─────────────────────────────────────────────────────────────────

/** The most lines a chart of income has, and the most months it goes back (server_books.rs). */
export const CHART_LINES_MAX = 8;
const CHART_MONTHS_MAX = 600;

/** What came into the book `id`, month by month, from books written on the day `written`: a chart for each
 * currency (an ordinary book has one, in dollars), `{currency, months, soFar, kinds, lines, together}`, a
 * line `{who, names, months}`. An amount is plain text: '0' in a month the owner says had nothing, and null
 * in one nobody wrote anything down for. The rules are server_books.rs's `income_by_month`. */
export function incomeByMonth(b, id, written) {
  const book = b.books.find((k) => k.id === id);
  if (!book) return [];
  const monthOf = (date) => Number(date.slice(0, 4)) * 12 + Number(date.slice(5, 7)) - 1;
  const now = monthOf(dateString(written));
  // The first month all of which is listed.
  const listed = book.complete_since ? monthOf(book.complete_since) + (book.complete_since.endsWith('-01') ? 0 : 1) : null;

  const by = new Map();
  b.entries.forEach((e, n) => {
    if (e.book !== id || e.in_or_out !== 'in' || e.corrected || e.coin_amount || e.held_after) return;
    const currency = book.coin ? e.currency : 'USD';
    if (!by.has(currency)) by.set(currency, []);
    by.get(currency).push([monthOf(e.date), n]);
  });
  const worth = (n) => (book.coin ? billionths(b.entries[n].amount) : BigInt(entryCents(b.entries[n])) * 10000000n);
  return [...by].sort((x, y) => cmp(x[0], y[0])).map(([currency, every]) => {
    const newest = Math.max(...every.map((l) => l[0]));
    const last = listed === null ? newest : Math.max(newest, now - 1);
    const lines = every.filter((l) => l[0] > last - CHART_MONTHS_MAX);
    const first = lines.length ? Math.min(...lines.map((l) => l[0])) : last;
    // By name: the day each first paid, and what each came to.
    const names = new Map();
    for (const [, n] of lines) {
      const e = b.entries[n];
      const name = names.get(e.paid_to_or_by) || { first: e.date, sum: 0n };
      if (e.date < name.first) name.first = e.date;
      name.sum += worth(n);
      names.set(e.paid_to_or_by, name);
    }
    let order = [...names.keys()];
    let rest = [];
    if (order.length > CHART_LINES_MAX) {
      order.sort((x, y) => cmp(names.get(y).sum, names.get(x).sum) || byBytes(x, y));
      rest = order.slice(CHART_LINES_MAX - 1);
      order = order.slice(0, CHART_LINES_MAX - 1);
    }
    order.sort((x, y) => cmp(names.get(x).first, names.get(y).first) || byBytes(x, y));

    const nothing = (month) => month < now && listed !== null && month >= listed;
    const sums = (mine) => {
      const out = Array.from({ length: last - first + 1 }, (_, n) => (nothing(first + n) ? 0n : null));
      for (const [month, n] of lines) if (mine(b.entries[n].paid_to_or_by)) out[month - first] = (out[month - first] || 0n) + worth(n);
      return out.map((sum) => (sum === null ? null : fromBillionths(sum)));
    };
    const drawn = order.map((who) => ({ who, names: 1, months: sums((w) => w === who) }));
    if (rest.length) drawn.push({ who: '', names: rest.length, months: sums((w) => rest.includes(w)) });
    return {
      currency,
      months: Array.from({ length: last - first + 1 }, (_, n) => `${String(Math.floor((first + n) / 12)).padStart(4, '0')}-${String((first + n) % 12 + 1).padStart(2, '0')}`),
      soFar: last >= now,
      kinds: kindsOf(b, [], lines.map((l) => l[1])),
      lines: drawn,
      together: sums(() => true),
    };
  });
}

// ── A coin's book ────────────────────────────────────────────────────────────────────────────────

/** The note as a reader of `language` sees it: in their language, or as it was first written. */
export const noteFor = (book, language) => (Object.hasOwn(book.note_in, language) ? book.note_in[language] : book.note);

const KINDS = ['in', 'bought', 'sold', 'promotions', 'out'];
/** Newest first; two on one day, the one written later first. */
const newest = (b) => (x, y) => cmp(b.entries[y].date, b.entries[x].date) || y - x;

/** A plain amount in billionths: a BigInt, since the largest books' sums pass what a Number holds. */
function billionths(text) {
  const p = splitAmount(text, 9);
  return p ? BigInt(p[0] + p[1].padEnd(9, '0')) : 0n;
}
function fromBillionths(n) {
  const rest = String(n % 1000000000n).padStart(9, '0').replace(/0+$/, '');
  return String(n / 1000000000n) + (rest ? '.' + rest : '');
}

/** What some payments come to: `[[currency, amount]]` by its code, without the corrected ones. */
export function sumsByCurrency(b, entries) {
  const by = new Map();
  for (const n of entries) {
    const e = b.entries[n];
    if (!e.corrected) by.set(e.currency, (by.get(e.currency) || 0n) + billionths(e.amount));
  }
  return [...by].sort((x, y) => cmp(x[0], y[0])).map(([c, n]) => [c, fromBillionths(n)]);
}

/** The bars of a coin's book (server_books.rs `coin_bars`): money in by name, what was bought, what was
 * sold, the paid promotions, then any other money out by name. */
export function coinBars(b, id) {
  const by = new Map();
  b.entries.forEach((e, n) => {
    if (e.book !== id) return;
    const kind = e.promotion ? 'promotions' : isTrade(e) ? (e.in_or_out === 'out' ? 'bought' : 'sold') : e.in_or_out;
    const who = kind === 'in' || kind === 'out' ? e.paid_to_or_by : '';
    const key = kind + '/' + who;
    if (!by.has(key)) by.set(key, { kind, who, entries: [] });
    by.get(key).entries.push(n);
  });
  return [...by.values()].sort((x, y) => KINDS.indexOf(x.kind) - KINDS.indexOf(y.kind) || byBytes(x.who, y.who)).map((x) => {
    x.entries.sort(newest(b));
    const stand = x.entries.map((n) => b.entries[n]).filter((e) => !e.corrected);
    const coins = stand.reduce((sum, e) => sum + billionths(e.coin_amount), 0n);
    return { kind: x.kind, who: x.who, count: stand.length, sums: sumsByCurrency(b, x.entries), coins: coins > 0n ? fromBillionths(coins) : '', entries: x.entries, kinds: kindsOf(b, [], x.entries) };
  });
}

/** What one book says is held, the newest first (server_books.rs `held`): its holdings, and what each
 * trade of its coin left. `stale`: the newest known of that thing, and more than 31 days old. */
export function held(b, id, today) {
  const coin = (b.books.find((k) => k.id === id) || { coin: '' }).coin;
  const out = b.entries.filter((e) => e.book === id && isTrade(e)).map((e) => ({ what: coin, amount: e.held_after, as_of: e.date, corrected: e.corrected, stale: false }))
    .concat(b.holdings.filter((h) => h.book === id).map((h) => ({ what: h.what, amount: h.amount, as_of: h.as_of, corrected: h.corrected, stale: false })));
  out.reverse().sort((x, y) => cmp(y.as_of, x.as_of));
  const known = new Set();
  for (const h of out) {
    if (h.corrected || known.has(h.what)) continue;
    known.add(h.what);
    h.stale = today - parseDate(h.as_of) > HOLDING_STALE_DAYS;
  }
  return out;
}

/** The holdings of one book, the newest first. */
export function holdingsOf(b, id) {
  const out = [];
  b.holdings.forEach((h, n) => { if (h.book === id) out.push(n); });
  return out.sort((x, y) => cmp(b.holdings[y].as_of, b.holdings[x].as_of) || y - x);
}

// ── What the editor does to a draft ──────────────────────────────────────────────────────────────

/** The payment offered for a regular item its owner says was paid (server_books.rs `paid_entry`). */
export function paidEntry(i, id, today) {
  const due = parseDate(i.next_due);
  return filled('entries', {
    id, book: i.book, date: dateString(due !== null && due <= today ? due : today), name: i.name, paid_to_or_by: i.paid_to_or_by,
    in_or_out: i.in_or_out, kind: i.kind, amount: i.amount, currency: i.currency, usd_then: i.usd_about, regular_item: i.id,
  });
}

/** The day an item is next due once that payment is written down, or '' when it has no day. */
export function dueAfterPaid(i) {
  const due = parseDate(i.next_due);
  return due === null ? '' : dateString(addMonths(due, i.every === 'year' ? 12 : 1));
}

/** A plain amount with a comma every three digits before the dot. */
export function grouped(amount) {
  const [w, f] = String(amount).split('.');
  return w.replace(/\B(?=(\d{3})+(?!\d))/g, ',') + (f === undefined ? '' : '.' + f);
}

/** Cents as people read them: "$1,234.50", or "$12" when there are no cents. */
export function dollars(c) {
  const rest = c % 100;
  return '$' + grouped(String(Math.floor(c / 100))) + (rest ? '.' + String(rest).padStart(2, '0') : '');
}

/** A sum as people read it: like `amountWords`, and also nothing ("$0") and more than one line may hold. */
export function sumWords(amount, currency) {
  const p = currency === 'USD' ? splitAmount(amount, 2) : null;
  return p ? dollars(Number(p[0] + p[1].padEnd(2, '0'))) : `${grouped(amount)} ${currency}`;
}

/** A line's own amount as people read it: "$24.99" or "10 EUR". */
export function amountWords(amount, currency) {
  const c = cents(amount);
  return c !== null && currency === 'USD' ? dollars(c) : grouped(amount) + ' ' + currency;
}

// ── The signed object ────────────────────────────────────────────────────────────────────────────

/**
 * The books a signed submission holds (GET /api/server-books), its signature checked here:
 * `{books, day, at, author}` (the day and the moment it was published, its writer's key in hex) or
 * `{problem}`. Everything is read from the bytes that were signed, never from anything a server says
 * beside them. `deps` is `{blake3, pqVerify}` (pq-object.js verifyObjectSubmission).
 */
export async function readSubmission(submission, deps) {
  // Longer than the largest payload in base64: not read at all.
  if (submission && typeof submission.payload_b64 === 'string' && submission.payload_b64.length > PAYLOAD_MAX * 1.4) return { problem: problemOf('too_big', 'books') };
  const o = await verifyObjectSubmission(submission, deps);
  if (!o.ok) return { problem: problemOf('signature', 'books') };
  const loose = submission.space_id != null || submission.channel_id != null || o.references.length > 0; // Books belong to no space, channel or other object.
  if (loose || submission.object_type !== OBJECT_TYPE || submission.payload_schema_version !== 1 || !(o.createdAt > 0)) return { problem: problemOf('shape', 'books') };
  const day = dayOfMs(o.createdAt);
  const read = decode(o.payload, day);
  return read.problem ? read : { books: read.books, day, at: o.createdAt, author: o.authorPubHex };
}

/** The books signed by their owner, ready for POST /api/v2/objects. `deps` is
 * `{authorPublicKey, sign, blake3}` (pq-object.js buildSignedObject). */
export async function signedSubmission(books, at, deps) {
  const { submission } = await buildSignedObject({ objectType: OBJECT_TYPE, payload: encode(books), createdAt: at, ...deps });
  return submission;
}
