/**
 * Your earnings: what somebody earned, sold and paid, on their own device only (docs/design/earnings.md).
 * The website's twin of crates/humanity-protocol/src/earnings.rs: the entries, what a right one needs, and a year's
 * sums. Both are held to the same bytes and sums by scripts/tests/fixtures/earnings-v1.json.
 *
 * An entry is kept as the person typed it, half done too. One that is not right yet counts in no sum.
 */

import { cents, isAmount, isCurrency, parseDate } from './server-books.js';

export const VERSION = 1;
export const WHO_MAX = 120;
export const SHORT_MAX = 32;
/** The money a year is summed in. Another country comes with its own, after its own dated finding. */
export const MONEY = 'USD';
export const LONG_MAX = 500;

/** Every field after `id` and `kind`, in the order both apps write them, with what it is while nobody filled it in. */
const FIELDS = [['day', ''], ['time', ''], ['zone', 0], ['who', ''], ['what', ''], ['amount', ''], ['unit', ''], ['worth', ''],
  ['read_at', ''], ['cut', ''], ['proof', ''], ['gift', false], ['why', '']];
const LONGEST = { who: WHO_MAX, read_at: WHO_MAX, proof: WHO_MAX, why: LONG_MAX };
const KINDS = ['in', 'cost', 'sold'];

/** Words kept: no control characters but line breaks where `lines`, at most `max` characters. */
export function clean(text, max, lines) {
  return [...String(text == null ? '' : text)].filter((ch) => !/[\u0000-\u001f\u007f-\u009f]/.test(ch) || (lines && ch === '\n')).slice(0, max).join('');
}

/** The entry as it may be kept, or null when its id or its kind is not one. */
export function clamped(e) {
  if (!e || !/^[0-9a-f]{32}$/.test(e.id) || !KINDS.includes(e.kind)) return null;
  const out = { id: e.id, kind: e.kind };
  for (const [name, empty] of FIELDS) {
    if (name === 'zone') out.zone = Math.max(-1440, Math.min(1440, Math.trunc(Number(e.zone)) || 0));
    else if (name === 'gift') out.gift = e.gift === true;
    else out[name] = clean(e[name] === undefined ? empty : e[name], LONGEST[name] || SHORT_MAX, name === 'why');
  }
  out.created_at = Number(e.created_at) || 0;
  out.updated_at = Number(e.updated_at) || 0;
  return out;
}

/** The entry as the record holds it: the fields in order, empty ones left out (the app's bytes). */
function written(e) {
  const out = { id: e.id, kind: e.kind };
  for (const [name, empty] of FIELDS) if (e[name] !== empty) out[name] = e[name];
  return { ...out, created_at: e.created_at, updated_at: e.updated_at };
}

export const body = (items) => ({ v: VERSION, items: items.map(written) });

/** The entries a body holds, or null when it is not one of this version. */
export function itemsOf(b) {
  if (!b || typeof b !== 'object' || b.v !== VERSION || !Array.isArray(b.items)) return null;
  return b.items.map((e) => clamped(e)).filter(Boolean);
}

const cutCents = (e) => (e.cut === '' ? 0 : cents(e.cut));

/** What it comes to, `{ cents }` of the country's money, or `{ lacks }`: day, time, amount, worth or cut. */
export function value(e, money) {
  if (parseDate(e.day) === null) return { lacks: 'day' };
  if (e.time !== '' && !/^([01]\d|2[0-3]):[0-5]\d$/.test(e.time)) return { lacks: 'time' };
  let whole;
  if (e.unit === money) {
    whole = cents(e.amount);
    if (whole === null) return { lacks: 'amount' };
  } else {
    if (!isCurrency(e.unit) || !isAmount(e.amount)) return { lacks: 'amount' };
    whole = cents(e.worth);
    if (whole === null) return { lacks: 'worth' };
  }
  const cut = cutCents(e);
  return cut === null || cut > whole ? { lacks: 'cut' } : { cents: whole };
}

/** Its year on the person's calendar; '' while it has no right day. */
export const yearOf = (e) => (parseDate(e.day) === null ? '' : e.day.slice(0, 4));

/** The sums of `year` ("2027") over the whole list, in cents. */
export function sums(entries, year, money) {
  const y = { came_in: 0, gifts: 0, paid: 0, sold: 0, unfinished: 0 };
  for (const e of entries) {
    if (yearOf(e) !== year && yearOf(e) !== '') continue;
    const v = value(e, money);
    if (v.lacks) { y.unfinished += 1; continue; }
    y[e.kind === 'in' ? (e.gift ? 'gifts' : 'came_in') : e.kind === 'cost' ? 'paid' : 'sold'] += v.cents;
    y.paid += cutCents(e);
  }
  return y;
}

/** The years that have an entry, the newest first. */
export const years = (entries) => [...new Set(entries.map(yearOf).filter(Boolean))].sort().reverse();

/** The entries of `year`, the newest first; those without a day before them all. */
export function ofYear(entries, year) {
  const key = (e) => [yearOf(e) === '' ? 1 : 0, e.day, e.time, e.created_at];
  const order = (a, b) => { const x = key(a), y = key(b); for (let i = 0; i < x.length; i++) if (x[i] !== y[i]) return x[i] < y[i] ? 1 : -1; return 0; };
  return entries.filter((e) => yearOf(e) === year || yearOf(e) === '').sort(order);
}
