/**
 * A year of your earnings as tables any spreadsheet opens, for a tax adviser (docs/design/earnings.md, rung 3). The
 * website's twin of crates/humanity-protocol/src/earnings_tables.rs, held to the same bytes by
 * scripts/tests/fixtures/earnings-v1.json.
 *
 * `say(key, vars)` gives the words of an i18n key in the person's language.
 */

import { lacking, net, ofYear, origins, sums, value, when, order, yearOf } from './earnings.js';
import { dateString, dollars, parseDate } from './server-books.js';

/** The columns of the table of everything, and of the one of coins that left: words under `earnings.table`. */
const ALL = ['day', 'time', 'utc', 'kind', 'who', 'what', 'amount', 'unit', 'wallet', 'into', 'worth', 'read_at', 'cut', 'proof', 'files', 'gift', 'why', 'lacks'];
const COINS = ['unit', 'amount', 'came', 'left', 'from', 'to', 'wallet', 'brought', 'cost', 'gain', 'long', 'note'];

/** What a person typed. A spreadsheet takes a cell that begins with one of these signs for a formula to work out, so it gets an apostrophe in front. */
const typed = (text) => (/^[=+\-@]/.test(text) ? `'${text}` : text);
const two = (n) => String(n).padStart(2, '0');
/** Cents as a plain number, "1234.50". */
const plain = (c) => `${c < 0 ? '-' : ''}${Math.floor(Math.abs(c) / 100)}.${two(Math.abs(c) % 100)}`;

/** A table as spreadsheets read one: the mark that says it is UTF-8, a line for each row, and quotes around a cell that holds a comma, a quote or a line break. */
const table = (rows) => '\ufeff' + rows.map((r) => r.map((c) => (/[,"\n]/.test(c) ? `"${c.replace(/"/g, '""')}"` : c)).join(',') + '\r\n').join('');

/** The entry's moment in UTC, "2027-01-15 22:05"; '' while it has no right time. */
function utc(e) {
  const day = parseDate(e.day);
  if (day === null || !/^([01]\d|2[0-3]):[0-5]\d$/.test(e.time)) return '';
  const at = day * 1440 + Number(e.time.slice(0, 2)) * 60 + Number(e.time.slice(3)) - e.zone;
  const ofDay = ((at % 1440) + 1440) % 1440;
  return `${dateString(Math.floor(at / 1440))} ${two(Math.floor(ofDay / 60))}:${two(ofDay % 60)}`;
}

/**
 * The files kept with the entries of `year`, the oldest first, `{ entry, file, name }` each. `name` is what it is called in
 * the folder for a tax adviser: its day in front, no sign a folder cannot hold, and no two the same.
 */
export function proofs(entries, year) {
  const taken = new Set();
  return ofYear(entries, year).reverse().flatMap((entry) => entry.files.map((file) => {
    const whole = `${entry.day} ${file.name}`.replace(/[\\/:*?"<>|]/g, '_').trim().replace(/\.+$/, '');
    const at = whole.lastIndexOf('.');
    const [stem, end] = at < 0 ? [whole, ''] : [whole.slice(0, at), whole.slice(at)];
    let name = whole;
    for (let n = 2; taken.has(name.toLowerCase()); n++) name = `${stem} (${n})${end}`;
    taken.add(name.toLowerCase());
    return { entry, file, name };
  }));
}

/** Every entry of `year`, the oldest first. One that is not finished is told too, with what it lacks. */
function everything(entries, year, money, say) {
  const kept = proofs(entries, year);
  const rows = [ALL.map((c) => say(`earnings.table.${c}`))];
  for (const e of ofYear(entries, year).reverse()) {
    const v = value(e, money);
    const lack = lacking(e, money);
    rows.push([
      typed(e.day), typed(e.time), utc(e), say(`earnings.tag_${e.kind === 'in' && e.gift ? 'gift' : e.kind}`), typed(e.who),
      e.what ? say(`books.kind_${e.what}`) : '', typed(e.amount), typed(e.unit), typed(e.wallet), typed(e.into),
      v.lacks ? typed(e.worth) : e.kind === 'moved' ? '' : plain(v.cents), typed(e.read_at), typed(e.cut), typed(e.proof),
      typed(kept.filter((k) => k.entry === e).map((k) => k.name).join('; ')),
      e.gift ? say('earnings.table.yes') : '', typed(e.why), lack ? say(`earnings.lacks_${lack}`) : '',
    ]);
  }
  return table(rows);
}

/** The coins sold or spent in `year`, a row for each entry they came from; null when none left. */
function coins(entries, year, money, say) {
  const rows = [COINS.map((c) => say(`earnings.table.${c}`))];
  const left = [...origins(entries, money)].filter(([i]) => yearOf(entries[i]) === year && entries[i].kind !== 'moved')
    .sort((a, b) => order([...when(entries[a[0]]), a[0]], [...when(entries[b[0]]), b[0]]));
  for (const [i, o] of left) {
    const e = entries[i];
    const row = (amount, came, from, brought, ...rest) => rows.push([typed(e.unit), amount, came, e.day, typed(from), typed(e.who), typed(e.wallet), plain(brought), ...rest]);
    for (const p of o.pieces) {
      const from = entries[p.from];
      if (from.gift) row(p.amount, from.day, from.who, p.brought, '', '', '', say('earnings.gift_gain'));
      else row(p.amount, from.day, from.who, p.brought, plain(p.cost), plain(p.brought - p.cost), say(p.long ? 'earnings.table.yes' : 'earnings.table.no'), '');
    }
    if (o.missing) row(o.missing, '', '', net(e, money) - o.pieces.reduce((n, p) => n + p.brought, 0), '', '', '', say('earnings.table.unknown'));
  }
  return rows.length > 1 ? table(rows) : null;
}

/** The year's sums and how they were counted, to read first. */
function readFirst(entries, year, money, say) {
  const s = sums(entries, year, money);
  const amount = (c) => `${c < 0 ? '-' : ''}${dollars(Math.abs(c))}`;
  const lines = [say('earnings.save_title', { year }), say('earnings.save_about'), ''];
  for (const [key, c] of [['came_in', s.came_in], ['gifts', s.gifts], ['paid', s.paid], ['sold', s.sold], ['table.gain_all', s.gain], ['table.gain_long', s.gain_long]]) {
    lines.push(`${say(`earnings.${key}`)}: ${amount(c)}`);
  }
  for (const [key, n] of [['table.gain_unknown', s.gain_unknown], ['table.unfinished', s.unfinished]]) if (n) lines.push(`${say(`earnings.${key}`)}: ${n}`);
  lines.push('', say('earnings.sums_note'), say('earnings.first_out'));
  if (entries.some((e) => e.kind === 'waiting' && yearOf(e) === year)) lines.push(say('earnings.table.waiting_note'));
  return lines.map((l) => `${l}\r\n`).join('');
}

/** The files of `year` for a tax adviser, `[name, text]` each: what to read first, every entry, and the coins that left. */
export function files(entries, year, money, say) {
  const left = coins(entries, year, money, say);
  return [
    [`${say('earnings.save_read')}.txt`, '\ufeff' + readFirst(entries, year, money, say)],
    [`${say('earnings.save_all')}.csv`, everything(entries, year, money, say)],
    ...(left ? [[`${say('earnings.save_coins')}.csv`, left]] : []),
  ];
}
