/**
 * Your earnings: what somebody earned, sold and paid, on their own device only (docs/design/earnings.md).
 * The website's twin of crates/humanity-protocol/src/earnings.rs: the entries, what a right one needs, a year's sums, and
 * where coins that were sold had come from. Both are held to the same bytes and sums by scripts/tests/fixtures/earnings-v1.json.
 *
 * An entry is kept as the person typed it, half done too. One that is not right yet counts in no sum.
 */

import { cents, dateString, isAmount, isCurrency, parseDate } from './server-books.js';

export const VERSION = 1;
export const WHO_MAX = 120;
export const SHORT_MAX = 32;
/** The money a year is summed in. Another country comes with its own, after its own dated finding. */
export const MONEY = 'USD';
export const LONG_MAX = 500;
/** How many files one entry keeps, and how many bytes one of them may have. */
export const FILES_MAX = 20;
export const FILE_BYTES_MAX = 25 * 1024 * 1024;

/** Every field after `id` and `kind`, in the order both apps write them, with what it is while nobody filled it in. */
const FIELDS = [['day', ''], ['time', ''], ['zone', 0], ['who', ''], ['what', ''], ['amount', ''], ['unit', ''],
  ['wallet', ''], ['into', ''], ['worth', ''], ['read_at', ''], ['cut', ''], ['proof', ''], ['files', null], ['gift', false], ['why', '']];
const LONGEST = { who: WHO_MAX, read_at: WHO_MAX, proof: WHO_MAX, why: LONG_MAX };
const KINDS = ['in', 'cost', 'bought', 'sold', 'moved', 'waiting'];
/** The kinds of entry that are about coins alone. */
export const OF_COINS = ['sold', 'bought', 'moved', 'waiting'];

/** Words kept: no control characters but line breaks where `lines`, at most `max` characters. */
export function clean(text, max, lines) {
  return [...String(text == null ? '' : text)].filter((ch) => !/[\u0000-\u001f\u007f-\u009f]/.test(ch) || (lines && ch === '\n')).slice(0, max).join('');
}

/** The entry as it may be kept, or null when its id or its kind is not one. */
export function clamped(e) {
  const isId = (id) => /^[0-9a-f]{32}$/.test(id);
  if (!e || !isId(e.id) || !KINDS.includes(e.kind)) return null;
  const out = { id: e.id, kind: e.kind };
  for (const [name, empty] of FIELDS) {
    if (name === 'zone') out.zone = Math.max(-1440, Math.min(1440, Math.trunc(Number(e.zone)) || 0));
    else if (name === 'gift') out.gift = e.gift === true;
    else if (name === 'files') out.files = (Array.isArray(e.files) ? e.files : []).filter((f) => f && isId(f.id)).slice(0, FILES_MAX).map((f) => ({ id: f.id, name: clean(f.name, WHO_MAX) }));
    else out[name] = clean(e[name] === undefined ? empty : e[name], LONGEST[name] || SHORT_MAX, name === 'why');
  }
  out.created_at = Number(e.created_at) || 0;
  out.updated_at = Number(e.updated_at) || 0;
  return out;
}

/** The entry as the record holds it: the fields in order, empty ones left out (the app's bytes). */
function written(e) {
  const out = { id: e.id, kind: e.kind };
  for (const [name, empty] of FIELDS) if (name === 'files' ? e.files.length : e[name] !== empty) out[name] = e[name];
  return { ...out, created_at: e.created_at, updated_at: e.updated_at };
}

export const body = (items) => ({ v: VERSION, items: items.map(written) });

/** The entries a body holds, or null when it is not one of this version. */
export function itemsOf(b) {
  if (!b || typeof b !== 'object' || b.v !== VERSION || !Array.isArray(b.items)) return null;
  return b.items.map((e) => clamped(e)).filter(Boolean);
}

const cutCents = (e) => (e.cut === '' || (e.kind !== 'in' && e.kind !== 'sold') ? 0 : cents(e.cut));
/** A wallet's name as it is compared: capitals and the spaces around it make no other wallet. */
const purse = (name) => name.trim().toLowerCase();

/** What it comes to, `{ cents }` of the country's money (0 for coins only moved), or `{ lacks }`: day, time, amount, wallets, worth or cut. */
export function value(e, money) {
  if (parseDate(e.day) === null) return { lacks: 'day' };
  if (e.time !== '' && !/^([01]\d|2[0-3]):[0-5]\d$/.test(e.time)) return { lacks: 'time' };
  let whole;
  if (e.unit === money && !OF_COINS.includes(e.kind)) {
    whole = cents(e.amount);
    if (whole === null) return { lacks: 'amount' };
  } else {
    // Nothing was left unclaimed: worth writing down too.
    if (e.kind === 'waiting' && e.amount === '0' && isCurrency(e.unit) && e.unit !== money) return { cents: 0 };
    if (e.unit === money || !isCurrency(e.unit) || !isAmount(e.amount)) return { lacks: 'amount' };
    if (e.kind === 'moved') return purse(e.wallet) === purse(e.into) ? { lacks: 'wallets' } : { cents: 0 };
    whole = cents(e.worth);
    if (whole === null) return { lacks: 'worth' };
  }
  const cut = cutCents(e);
  return cut === null || cut > whole ? { lacks: 'cut' } : { cents: whole };
}

/** What came in less what the service kept of it, in cents; 0 while it is not right. */
export const net = (e, money) => { const v = value(e, money); return v.lacks ? 0 : v.cents - cutCents(e); };

/** What it still lacks, as the end of the key of the words that say so; '' once it counts. */
export function lacking(e, money) {
  const { lacks } = value(e, money);
  return lacks === 'amount' && OF_COINS.includes(e.kind) ? 'coins' : lacks || '';
}

/** Its year on the person's calendar; '' while it has no right day. */
export const yearOf = (e) => (parseDate(e.day) === null ? '' : e.day.slice(0, 4));

// Coins are counted in parts of a 1,000,000,000th, the 9 digits an amount may have after its dot.
const PARTS = 1000000000n;
const parts = (amount) => { const [whole, rest = ''] = amount.split('.'); return BigInt(whole) * PARTS + BigInt(rest.padEnd(9, '0')); };
const inWords = (n) => `${n / PARTS}.${String(n % PARTS).padStart(9, '0')}`.replace(/\.?0+$/, '');
/** What the first `n` of `whole` parts are worth, to the nearest cent: between two such numbers no cent is lost or made. */
const share = (c, n, whole) => Number((2n * BigInt(c) * n + whole) / (2n * whole));
export const order = (a, b) => { for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return a[i] < b[i] ? -1 : 1; return 0; };
/** Where it stands in time. Without a time of day, what came in was there first thing, then coins were moved, and what left did so last. */
export const when = (e) => [e.day, e.time || ({ in: '', bought: '', moved: '24' }[e.kind] ?? '24:00'), e.created_at];
/** Were coins that came on `from` held for more than a year when they left on `to`? The year begins on the day after. */
const moreThanAYear = (from, to) => to > String(Number(from.slice(0, 4)) + 1).padStart(4, '0') + from.slice(4);

/**
 * Where the coins of every entry that sold, spent or moved some came from: a Map from the entry's place in the list to
 * `{ pieces: [{ from, amount, brought, cost, long }], missing, gift, gain }`. In each wallet those first acquired leave
 * first, whenever they were moved into it: the US tax office's own order where nobody said which coins were sold (its
 * answer 86 on digital assets). `gain` is null for coins only moved, and while it cannot be known.
 */
export function origins(entries, money) {
  const wallets = new Map();
  const all = new Map();
  const held = (e, name) => { const key = `${e.unit} ${purse(name)}`; if (!wallets.has(key)) wallets.set(key, []); return wallets.get(key); };
  const place = (l) => [...when(entries[l.from]), l.from, l.at];
  const put = (lots, more) => {
    for (const lot of more) {
      let at = lots.length;
      while (at > 0 && order(place(lots[at - 1]), place(lot)) > 0) at -= 1;
      lots.splice(at, 0, lot);
    }
  };
  const steps = entries.map((e, i) => ({ e, i, v: value(e, money) })).filter(({ e, v }) => e.unit !== money && e.kind !== 'waiting' && !v.lacks)
    .sort((a, b) => order([...when(a.e), a.i], [...when(b.e), b.i]));
  for (const { e, i, v } of steps) {
    const whole = parts(e.amount);
    const lots = held(e, e.wallet);
    if (e.kind === 'in' || e.kind === 'bought') { put(lots, [{ from: i, at: 0n, end: whole }]); continue; }
    const brought = net(e, money);
    const origin = { pieces: [], missing: '', gift: false, gain: null };
    const moved = [];
    let gone = 0n;
    while (gone < whole && lots.length) {
      const lot = lots[0];
      const left = lot.end - lot.at;
      const took = whole - gone < left ? whole - gone : left;
      const source = entries[lot.from];
      const came = parts(source.amount), worth = value(source, money).cents;
      origin.gift ||= source.gift;
      origin.pieces.push({
        from: lot.from,
        amount: inWords(took),
        brought: share(brought, gone + took, whole) - share(brought, gone, whole),
        cost: share(worth, lot.at + took, came) - share(worth, lot.at, came),
        long: moreThanAYear(source.day, e.day),
      });
      moved.push({ from: lot.from, at: lot.at, end: lot.at + took });
      lot.at += took;
      gone += took;
      if (lot.at === lot.end) lots.shift();
    }
    if (gone < whole) origin.missing = inWords(whole - gone);
    if (e.kind === 'moved') put(held(e, e.into), moved);
    else if (gone === whole && !origin.gift) origin.gain = origin.pieces.reduce((n, p) => n + p.brought - p.cost, 0);
    all.set(i, origin);
  }
  return all;
}

/** The last 31 December and the coin that year's last commission came in, `{ day, unit }`, when nobody wrote down yet what was left unclaimed that day; else null. */
export function yearEndOpen(entries, today, money) {
  const day = dateString(today);
  const end = `${String(Number(day.slice(0, 4)) - (day.endsWith('-12-31') ? 0 : 1)).padStart(4, '0')}-12-31`;
  const earned = entries.filter((e) => e.kind === 'in' && e.what === 'commission' && e.unit !== money && yearOf(e) === end.slice(0, 4)).sort((a, b) => order(when(a), when(b)));
  return earned.length && !entries.some((e) => e.kind === 'waiting' && e.day === end) ? { day: end, unit: earned[earned.length - 1].unit } : null;
}

/** The sums of `year` ("2027") over the whole list, in cents. */
export function sums(entries, year, money) {
  const y = { came_in: 0, gifts: 0, paid: 0, sold: 0, gain: 0, gain_long: 0, gain_unknown: 0, unfinished: 0 };
  for (const [i, o] of origins(entries, money)) {
    if (yearOf(entries[i]) !== year || entries[i].kind === 'moved') continue;
    if (o.gain === null) { y.gain_unknown += 1; continue; }
    y.gain += o.gain;
    y.gain_long += o.pieces.filter((p) => p.long).reduce((n, p) => n + p.brought - p.cost, 0);
  }
  for (const e of entries) {
    if (yearOf(e) !== year && yearOf(e) !== '') continue;
    const v = value(e, money);
    if (v.lacks) { y.unfinished += 1; continue; }
    const sum = { in: e.gift ? 'gifts' : 'came_in', cost: 'paid', sold: 'sold' }[e.kind];
    if (sum) y[sum] += v.cents;
    if (e.kind === 'in') y.paid += cutCents(e);
  }
  return y;
}

/** The years that have an entry, the newest first. */
export const years = (entries) => [...new Set(entries.map(yearOf).filter(Boolean))].sort().reverse();

/** The entries of `year`, the newest first; those without a day before them all. */
export function ofYear(entries, year) {
  const key = (e) => [yearOf(e) === '' ? 1 : 0, e.day, e.time, e.created_at];
  return entries.filter((e) => yearOf(e) === year || yearOf(e) === '').sort((a, b) => order(key(b), key(a)));
}
