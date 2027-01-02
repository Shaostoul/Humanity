// money-view.js: the Money part of the Donate page (docs/design/money-page.md, 2026-12-22): what running a
// server costs, what comes in, and every payment its owner chose to write down. The operator, that day: "I
// want people to be able to got to a single URL and see what's what." The address is /money, which opens
// this part of the Donate page (web/pages/money-app.js).
//
// The twin of src/gui/pages/money.rs, whose comments hold the why: the same words by key, in the same
// order. Each company or way of giving is one bar that opens in steps (closed: its name, its sums and its
// share in words; open: what is coming up; "All payments": every payment by month), and a coin's book is
// drawn apart, after every other, its note first. Change the two together.
//
// Drawn from books this browser has already checked (/shared/books-desk.js), on the Donate page and in the
// owner's preview (/pages/server-settings-books.js). Everything an owner typed goes in as text, never as
// markup. The styles are /shared/money-view.css; the page loads i18n.js first.

import { namedLines } from './named-lines.js';
import {
  amountWords, byMonth, coinBars, dollars, dueFrom, group, grouped, dateString, entryCents, held, incomeByMonth, isTrade, itemCents,
  noteFor, ordinaryMonth, parseDate, sumsByCurrency, sumWords,
} from './server-books.js';

/** How many bars a side shows before "Show more", how many payments a bar, and how many holdings. */
export const BARS_AT_A_TIME = 25;
export const PAYMENTS_AT_A_TIME = 50;
export const HELD_AT_A_TIME = 5;
/** And how many months the table under a chart. */
export const MONTHS_AT_A_TIME = 24;
/** What that table writes for a month nobody wrote anything down for; the line under the chart says so. */
const NOTHING_WRITTEN = '\u2013';

const t = (key, vars) => window.i18n.t(key, vars);

/** What the reader has opened: a bar's key to 'coming' or 'payments', and how many more of a list. */
export const newView = () => ({ open: new Map(), more: new Map() });
/** A bar's own name in the view: its book, its side and who it is (money.rs bar_key). */
export const barKey = (book, way, who) => `${book}/${way}/${who}`;

// ── The words ────────────────────────────────────────────────────────────────────────────────────

/** Today on this computer's clock and in its zone, as a day number. */
export function today() {
  const d = new Date();
  return Math.floor(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()) / 86400000);
}

/** A day as people write it, in the person's language: "9 March 2027". */
export function dayWords(date) {
  const day = parseDate(date);
  if (day === null) return String(date);
  const d = new Date(day * 86400000);
  return t('files.item_view.day', { day: d.getUTCDate(), month: t('calendar.month_' + (d.getUTCMonth() + 1)), year: d.getUTCFullYear() });
}

/** A month of the history: "March 2027", from "2027-03". */
export function monthWords(month) {
  const day = parseDate(month + '-01');
  if (day === null) return month;
  const d = new Date(day * 86400000);
  return t('calendar.month_year', { month: t('calendar.month_' + (d.getUTCMonth() + 1)), year: d.getUTCFullYear() });
}

/** A month of a chart, the last one saying when it was not over yet: "December 2026, so far". */
export function monthSoFar(c, n, short) {
  const day = parseDate(c.months[n] + '-01');
  let month = monthWords(c.months[n]);
  if (short && day !== null) {
    const d = new Date(day * 86400000);
    month = t('calendar.month_year', { month: t('calendar.month_short_' + (d.getUTCMonth() + 1)), year: d.getUTCFullYear() });
  }
  return c.soFar && n === c.months.length - 1 ? t('books.chart_so_far', { month }) : month;
}

/** What a line of a chart is called: its name, or how many smaller ones share it. */
export const lineName = (l) => l.who || t('books.chart_others', { count: l.names });

/** What a chart is of: "What came in each month, in dollars", or for a coin "Commission each month, in SOL". */
export const chartWords = (book, c) => (book.coin ? t('books.chart_coin', { kinds: kindsList(c.kinds), currency: c.currency }) : t('books.chart_dollars'));

/** A month pointed at: its name, then every line with what it was, or that nothing was written down. */
export const toldWords = (c, n) => [monthSoFar(c, n), ...c.lines.map((l) => t('common.label_value',
  { label: lineName(l), value: l.months[n] === null ? t('books.chart_nothing') : sumWords(l.months[n], c.currency) }))].join('\n');

/** The one sentence that compares what comes in with what goes out, in an ordinary month. */
export function compareWords(comesIn, goesOut) {
  const vars = { in: dollars(comesIn), out: dollars(goesOut) };
  if (!comesIn && !goesOut) return t('books.compare_none');
  if (!goesOut) return t('books.compare_only_in', vars);
  if (!comesIn) return t('books.compare_only_out', vars);
  if (comesIn >= goesOut) return t('books.compare_covered', vars);
  return t('books.compare_short', { ...vars, short: dollars(goesOut - comesIn) });
}

/** "$22.31 in an ordinary month, $39.60 so far". */
export const sumsWords = (month, total, anyPayment) => (anyPayment
  ? t('books.sums', { month: dollars(month), total: dollars(total) })
  : t('books.sums_no_history', { month: dollars(month) }));

/** A bar's share as words: "24% of all costs so far". `share` is in hundredths of a percent. */
export function shareWords(share, byTotal, way) {
  let percent = `${Math.floor((share + 50) / 100)}%`;
  if (share === 0) percent = '0%';
  else if (share < 100) percent = t('books.under_one');
  else if (share > 9900 && share < 10000) percent = t('books.over_99');
  const key = way === 'out' ? (byTotal ? 'books.share_costs' : 'books.share_costs_month') : (byTotal ? 'books.share_income' : 'books.share_income_month');
  return t(key, { percent });
}

/** "$43.21 a year", or "19.25 EUR a month (about $22.31)". */
export function itemAmount(i) {
  const line = t(i.every === 'month' ? 'books.a_month' : 'books.a_year', { amount: amountWords(i.amount, i.currency) });
  return i.currency === 'USD' ? line : t('books.about', { line, usd: dollars(itemCents(i)) });
}

/** When it is next due, that it ended, or that no day is given. */
export function itemWhen(i, day) {
  if (i.ended) return t(i.replaced_by ? 'books.ended_replaced' : 'books.ended', { day: dayWords(i.ended) });
  const due = dueFrom(i, day);
  if (due === null) return t('books.no_day');
  return t(i.in_or_out === 'out' ? 'books.next_due' : 'books.next_in', { day: dayWords(dateString(due)) });
}

/** "$61.07", or "19.25 EUR (worth $22.60 that day)". In a coin's book the worth may be left out. */
export function entryAmount(e) {
  const amount = amountWords(e.amount, e.currency);
  return e.usd_then ? t('books.worth_then', { amount, usd: dollars(entryCents(e)) }) : amount;
}

/** The words of a kind of income: its name, and the sentence that says what it means. A kind this site has
 * no words for is another kind of income, never its bare id. */
export function kindWords(kind) {
  const key = kindKey(kind);
  return [t(key), t(key + '_what')];
}
/** The key of its name; the sentence's is the same with `_what`. */
export const kindKey = (kind) => 'books.kind_' + (window.i18n.has('books.kind_' + kind) ? kind : 'unknown');

/** "Ad income and Tips": the kinds of income under one name, or nothing for a cost. */
export const kindsList = (kinds) => andList(kinds.map((k) => kindWords(k)[0]));

/** What a corrected line says about itself; empty for one that stands. */
export function entryMark(e) {
  if (!e.corrected) return '';
  return t(e.replaced_by ? 'books.corrected' : 'books.taken_back', { day: dayWords(e.corrected) });
}

/** "A, B and C". */
export function andList(all) {
  if (all.length < 2) return all.join('');
  return t('common.list_and', { rest: all.slice(0, -1).join(t('common.list_separator')), last: all[all.length - 1] });
}

/** "0.2 SOL and $30": what lines came to, in the currencies they were paid in. */
const sumsList = (sums) => andList(sums.map(([currency, amount]) => amountWords(amount, currency)));

const COIN_SUMS = { in: 'books.coin_in_sums', out: 'books.coin_out_sums', bought: 'books.coin_bought_sums', sold: 'books.coin_sold_sums', promotions: 'books.promotions_sums' };

/** A coin bar's name and what it comes to: ["Paid promotions", "0.2 SOL and $30 paid in all. Promotions: 2"]. */
export function coinBarWords(x, coin) {
  let name = x.who;
  if (x.kind === 'bought') name = t('books.coin_bought', { coin });
  if (x.kind === 'sold') name = t('books.coin_sold', { coin });
  if (x.kind === 'promotions') name = t('books.promotions');
  if (!x.count) return [name, t('books.coin_none_stand')];
  return [name, t(COIN_SUMS[x.kind], { sums: sumsList(x.sums), coins: `${grouped(x.coins)} ${coin}`, count: x.count })];
}

/** Both sides of a trade: "150,000 SMPL for 0.4 SOL". */
export const tradeWords = (e, coin) => t('books.trade_line', { coins: `${grouped(e.coin_amount)} ${coin}`, paid: entryAmount(e) });
/** What was held after a trade. */
export const heldAfterWords = (e, coin) => t('books.held_after', { amount: `${grouped(e.held_after)} ${coin}` });
/** What a promotion's owner says about the words in the post. */
export const postWords = (e) => t(e.post_says_paid ? 'books.post_says_paid' : 'books.post_not_said');

/** The books in the order they are drawn: those that count for the server, the others, then a coin's. */
export function inOrder(b) {
  const rank = (k) => (k.counts_for_server ? 0 : 2) + (k.coin ? 1 : 0);
  return b.books.map((k, n) => [k, n]).sort((x, y) => rank(x[0]) - rank(y[0]) || x[1] - y[1]).map(([k]) => k);
}

// ── The page ─────────────────────────────────────────────────────────────────────────────────────

function el(tag, cls, words, ...kids) {
  const n = document.createElement(tag);
  if (cls) n.className = cls;
  if (words) n.textContent = words;
  for (const c of kids) if (c) n.appendChild(c);
  return n;
}

/** Draws one set of books in `box`, and again whenever something in it is pressed. */
class Page {
  constructor(box, published, day, view) {
    this.box = box;
    this.p = published;
    this.b = published.books;
    this.day = day;
    this.view = view;
    // What was pressed last, so the keyboard stays where it was when the part is drawn again.
    this.pressed = null;
  }

  draw() {
    const out = [el('h2', 'money-title', t('books.title'))];
    if (this.b.books.some((k) => k.counts_for_server)) out.push(this.now());
    for (const book of inOrder(this.b)) out.push(this.book(book));
    // Whose words these are, and what this page did and did not check.
    const day = dayWords(dateString(Math.floor(this.p.at / 86400000)));
    out.push(el('p', 'money-small', t('books.whose_words', { day })), el('p', 'money-small', t('books.signed_with', { key: this.p.author.slice(0, 16) })));
    this.box.replaceChildren(...out);
    this.box.querySelectorAll('.named-lines').forEach((chart) => chart.fit());
    if (this.pressed) {
      const back = this.box.querySelector(`[data-money-key="${CSS.escape(this.pressed)}"]`);
      if (back) back.focus({ preventScroll: true });
      this.pressed = null;
    }
  }

  /** A shared button that changes what is open and draws the part again. */
  button(key, words, hint, onPress) {
    const n = el('button', 'hos-button secondary', words);
    n.type = 'button';
    n.dataset.moneyKey = key;
    window.i18n.hint(n, hint);
    n.addEventListener('click', () => { this.pressed = key; onPress(); this.draw(); });
    return n;
  }

  /** An ordinary month of the books that count for the server, and the sentence that compares it. */
  now() {
    const { in: comesIn, out: goesOut } = ordinaryMonth(this.b);
    const side = (key, cents) => el('div', '', '', el('div', 'money-small', t(key)), el('div', 'money-big', dollars(cents)));
    return el('section', 'hos-card money-card', '',
      el('h3', '', t('books.now')),
      el('div', 'money-now', '', side('books.comes_in', comesIn), side('books.goes_out', goesOut)),
      el('p', '', compareWords(comesIn, goesOut)));
  }

  /** One book: its title, its note at its full size above every figure, then its two sides and what is held. */
  book(book) {
    const card = el('section', 'hos-card money-card', '', el('h3', '', book.title));
    const note = noteFor(book, window.i18n.getLanguage());
    if (note) card.appendChild(el('p', 'money-note', note));
    if (book.coin) {
      this.coinBook(card, book);
      return card;
    }
    if (book.complete_since) card.appendChild(el('p', 'money-small', t('books.complete_since', { day: dayWords(book.complete_since) })));
    const kept = held(this.b, book.id, this.day);
    const sides = ['out', 'in'].map((way) => [way, group(this.b, book.id, way, this.day)]);
    if (!kept.length && sides.every(([, g]) => !g.bars.length)) card.appendChild(el('p', 'money-small', t('books.empty_book')));
    for (const [way, g] of sides) if (g.bars.length) this.side(card, book, way, g);
    if (kept.length) this.holdings(card, book, kept);
    return card;
  }

  /** A coin's book, under its note: that none of it is the server's money, which wallets it counts, since
   * when it is complete, the coin's own facts, what came in month by month, then one bar for each kind of
   * line and what is held. */
  coinBook(card, book) {
    card.appendChild(el('p', '', t('books.coin_apart')));
    card.appendChild(el('p', '', t('books.covers', { covers: book.covers })));
    if (book.complete_since) card.appendChild(el('p', '', t('books.complete_since', { day: dayWords(book.complete_since) })));
    this.coinFacts(card, book);
    const bars = coinBars(this.b, book.id);
    const kept = held(this.b, book.id, this.day);
    if (!bars.length && !kept.length) card.appendChild(el('p', 'money-small', t('books.empty_book')));
    this.months(card, book);
    const list = `${book.id}/coin`;
    this.list(card, list, bars, BARS_AT_A_TIME, (x) => this.coinBar(book, x));
    if (kept.length) this.holdings(card, book, kept);
  }

  /** WHERE A COIN'S FACTS GO (money-page.md, the coin checker): under the book's note and above its first
   * figure. Nothing is drawn yet: Check a coin stands apart (web/shared/coin-check.js), and a book has
   * no field for the coin's address until the two meet. */
  coinFacts() {}

  /** One bar of a coin's book: closed, what it comes to and how many lines; open, every line. */
  coinBar(book, x) {
    const key = barKey(book.id, x.kind, x.who);
    const [name, sums] = coinBarWords(x, book.coin);
    const open = this.view.open.has(key);
    const li = el('li', '', '', this.bar(key, open, name, kindsList(x.kinds), sums, null, 'books.coin_bar_hint', 'payments'));
    if (open) {
      const inside = el('div', 'money-open');
      if (x.kind === 'promotions') inside.appendChild(el('p', 'money-small', t('books.promotions_note')));
      kindsMeaning(inside, x.kinds);
      this.payments(inside, x.entries, x.kinds.length > 1, key, book.coin);
      li.appendChild(inside);
    }
    return li;
  }

  /** What came into a book, month by month (money_months.rs): a chart, or for a coin's book one for each
   * currency, and its figures in a table a button opens. A single month is no chart: the bars say it. */
  months(card, book) {
    for (const c of incomeByMonth(this.b, book.id, Math.floor(this.p.at / 86400000))) {
      if (c.months.length < 2) continue;
      const key = `${book.id}/months/${c.currency}`;
      const open = this.view.open.has(key);
      const label = chartWords(book, c);
      const part = el('div', 'money-months', '', el('p', 'money-small', label), namedLines({
        label,
        lines: c.lines.map((l) => ({ name: lineName(l), values: l.months.map((a) => (a === null ? null : Number(a))) })),
        valueWords: (v) => sumWords(String(Number(v.toFixed(9))), c.currency),
        under: (n) => monthSoFar(c, n, true),
        told: (n) => toldWords(c, n),
      }));
      if (c.lines.some((l) => l.months.includes(null))) part.appendChild(el('p', 'money-small', t('books.chart_gap')));
      const press = this.button(key, t(open ? 'books.chart_hide' : 'books.chart_numbers'), open ? 'books.chart_hide_hint' : 'books.chart_numbers_hint',
        () => (open ? this.view.open.delete(key) : this.view.open.set(key, 'coming')));
      press.setAttribute('aria-expanded', String(open));
      part.appendChild(press);
      if (open) this.monthTable(part, c, key);
      card.appendChild(part);
    }
  }

  /** A chart's figures: a row for each month, the newest first, and with more than one way what they came to
   * together. */
  monthTable(part, c, key) {
    const columns = c.lines.map((l) => [lineName(l), l.months, '']);
    // First, where a phone shows it before the table is moved sideways.
    if (columns.length > 1) columns.unshift([t('books.chart_together'), c.together, 'together']);
    const head = el('tr', '', '', ...[t('books.chart_month'), ...columns.map(([name]) => name)].map((name) => { const th = el('th', '', name); th.scope = 'col'; return th; }));
    const body = el('tbody');
    for (let n = c.months.length - 1; n >= Math.max(0, c.months.length - this.shown(key, MONTHS_AT_A_TIME)); n--) {
      body.appendChild(el('tr', '', '', el('td', '', monthSoFar(c, n)),
        ...columns.map(([, months, cls]) => (months[n] === null ? el('td', 'none', NOTHING_WRITTEN) : el('td', cls, sumWords(months[n], c.currency))))));
    }
    part.appendChild(el('div', 'data-table-wrap', '', el('table', 'data-table', '', el('thead', '', '', head), body)));
    this.more(part, key, c.months.length, MONTHS_AT_A_TIME);
  }

  /** The costs, or the income, of one book: its sums, what came in month by month, then its bars. */
  side(card, book, way, g) {
    card.appendChild(el('h4', '', t(way === 'out' ? 'books.costs' : 'books.income')));
    card.appendChild(el('p', 'money-small', sumsWords(g.month, g.total, g.bars.some((x) => x.entries.length))));
    if (way === 'in') this.months(card, book);
    this.list(card, `${book.id}/${way}`, g.bars, BARS_AT_A_TIME, (x) => this.company(book, way, g, x));
  }

  /** One company or way of giving, and what has been opened under it. */
  company(book, way, g, x) {
    const key = barKey(book.id, way, x.who);
    const step = this.view.open.get(key);
    const share = { words: shareWords(x.share, g.byTotal, way), length: x.share / 100, way };
    const li = el('li', '', '', this.bar(key, !!step, x.who, kindsList(x.kinds), sumsWords(x.month, x.total, x.entries.length), share, 'books.bar_hint', 'coming'));
    if (!step) return li;
    const inside = el('div', 'money-open');
    li.appendChild(inside);
    kindsMeaning(inside, x.kinds);
    this.coming(inside, x);
    if (!x.entries.length) {
      inside.appendChild(el('p', 'money-small', t('books.no_payments')));
      return li;
    }
    const open = step === 'payments';
    inside.appendChild(this.button(key + '#payments', open ? t('books.hide_payments') : t('books.all_payments', { count: x.entries.length }),
      open ? 'books.hide_payments_hint' : 'books.all_payments_hint', () => this.view.open.set(key, open ? 'coming' : 'payments')));
    if (open) this.payments(inside, x.entries, x.kinds.length > 1, key, '');
    return li;
  }

  /** A bar: its name, the kinds of income it is (`kinds`, empty for a cost), what it comes to, and (for a
   * side of a book) its share in words, as a filled length and in a colour. The whole of it is one button,
   * which says whether it is open. */
  bar(key, open, name, kinds, sums, share, hint, first) {
    const who = el('span', 'money-line', '', el('span', 'money-name', name), kinds ? el('span', 'money-small', kinds) : null);
    const words = el('span', 'money-words', '', who, el('span', '', sums));
    if (share) words.appendChild(el('span', 'money-small', share.words));
    const n = el('button', 'money-bar' + (share ? ' ' + share.way : ''), '', words);
    n.type = 'button';
    n.dataset.moneyKey = key;
    n.setAttribute('aria-expanded', String(open));
    if (share) n.style.setProperty('--share', `${share.length}%`);
    window.i18n.hint(n, hint);
    n.addEventListener('click', () => {
      this.pressed = key;
      if (open) this.view.open.delete(key); else this.view.open.set(key, first);
      this.draw();
    });
    return n;
  }

  /** The first piece of a list, and "Show more" when there is more. */
  list(card, list, all, piece, draw) {
    const shown = this.shown(list, piece);
    const ul = el('ul', 'money-list');
    for (const x of all.slice(0, shown)) ul.appendChild(draw(x));
    card.appendChild(ul);
    this.more(card, list, all.length, piece);
  }
  shown(list, piece) { return piece + (this.view.more.get(list) || 0); }
  more(card, list, length, piece) {
    const left = length - this.shown(list, piece);
    if (left > 0) card.appendChild(this.button(list + '#more', t('books.more', { count: left }), 'books.more_hint', () => this.view.more.set(list, (this.view.more.get(list) || 0) + piece)));
  }

  /** The first step: each regular item under the name, soonest first, then the ended ones. */
  coming(inside, x) {
    if (!x.items.length) {
      inside.appendChild(el('p', 'money-small', t('books.nothing_regular')));
      return;
    }
    inside.appendChild(el('h5', 'money-small', t('books.coming')));
    const ul = el('ul', 'money-list');
    for (const n of x.items) {
      const i = this.b.items[n];
      ul.appendChild(el('li', 'money-line' + (i.ended ? ' past' : ''), '',
        el('span', '', i.name), x.kinds.length > 1 ? el('span', 'money-small', kindWords(i.kind)[0]) : null, el('span', 'money-strong', itemAmount(i)), el('span', 'money-quiet', itemWhen(i, this.day)),
        i.link ? openLink(i.link, 'books.open_link', 'books.open_link_hint') : null));
    }
    inside.appendChild(ul);
  }

  /** The second step: every payment under the name, newest first, month by month. `kinds`: the name has more
   * than one kind of income, so each line says which it is. In a coin's book (`coin` is its name) a month
   * comes to what it did in each currency, never in dollars. */
  payments(inside, entries, kinds, key, coin) {
    let left = this.shown(key, PAYMENTS_AT_A_TIME);
    for (const m of byMonth(this.b, entries)) {
      if (left <= 0) break;
      const sums = coin ? sumsByCurrency(this.b, m.entries) : null;
      const month = monthWords(m.month);
      inside.appendChild(el('h5', '', sums && !sums.length ? month : t('books.month_total', { month, total: sums ? sumsList(sums) : dollars(m.total) })));
      const ul = el('ul', 'money-list');
      for (const n of m.entries.slice(0, left)) ul.appendChild(payment(this.b.entries[n], kinds, coin));
      inside.appendChild(ul);
      left -= m.entries.length;
    }
    this.more(inside, key, entries.length, PAYMENTS_AT_A_TIME);
  }

  /** What a book holds, each with the day it was true and how long ago that is when it is old. */
  holdings(card, book, kept) {
    card.appendChild(el('h4', '', t('books.held')));
    this.list(card, `${book.id}/held`, kept, HELD_AT_A_TIME, (h) => {
      const words = t('books.held_line', { amount: grouped(h.amount), what: h.what, day: dayWords(h.as_of) });
      const li = el('li', h.corrected ? 'past' : '', '', el(h.corrected ? 's' : 'span', '', words));
      if (h.corrected) li.appendChild(el('p', 'money-small', t('books.taken_back', { day: dayWords(h.corrected) })));
      else if (h.stale) li.appendChild(el('p', 'money-small', t('books.held_old', { days: this.day - parseDate(h.as_of) })));
      return li;
    });
  }
}

/** What each kind of income under a name means, one sentence each. */
function kindsMeaning(inside, kinds) {
  for (const k of kinds) inside.appendChild(el('p', 'money-small', kindWords(k)[1]));
}

/** One payment, trade or paid promotion (`kind`: say what kind of income it is). A corrected one is struck
 * through and says so, and why it does not count. */
function payment(e, kind, coin) {
  const mark = entryMark(e);
  const said = (cls, words) => el(mark ? 's' : 'span', cls, words);
  const line = el('div', 'money-line', '', el('span', 'money-quiet', dayWords(e.date)));
  const li = el('li', mark ? 'past' : '', '', line);
  if (isTrade(e)) {
    line.appendChild(said('money-strong', tradeWords(e, coin)));
    li.appendChild(el('p', 'money-small', heldAfterWords(e, coin)));
  } else {
    if (e.promotion) line.appendChild(said('money-strong', e.paid_to_or_by));
    line.appendChild(said('', e.name));
    if (kind) line.appendChild(el('span', 'money-small', kindWords(e.kind)[0]));
    line.appendChild(said('money-strong', entryAmount(e)));
    if (e.link) line.appendChild(openLink(e.link, 'books.open_post', 'books.open_post_hint'));
    if (e.promotion) li.appendChild(el('p', 'money-small', postWords(e)));
  }
  for (const words of [e.note, mark]) if (words) li.appendChild(el('p', 'money-small', words));
  return li;
}

/** A link its owner gave (server-books.js isLink held it to https), in a new tab that is told nothing. */
function openLink(url, words, hint) {
  const a = el('a', 'hos-button ghost', t(words));
  a.href = url;
  a.target = '_blank';
  a.rel = 'noopener noreferrer nofollow';
  window.i18n.hint(a, hint);
  return a;
}

/** Draw the whole part in `box`. `view` keeps what is open; `day` is a day number (today() above). */
export function draw(box, published, day, view) {
  const page = new Page(box, published, day, view);
  page.draw();
  return page;
}

/** Open the bar a link names (`/money#Sample%20Hosting`), whichever book it is in, and bring it into the
 * window. False when no bar has that name. */
export function openBar(page, who) {
  const name = String(who).trim().toLowerCase();
  if (!name) return false;
  for (const book of inOrder(page.b)) {
    const found = book.coin
      ? coinBars(page.b, book.id).map((x) => [coinBarWords(x, book.coin)[0], barKey(book.id, x.kind, x.who), 'payments'])
      : ['out', 'in'].flatMap((way) => group(page.b, book.id, way, page.day).bars.map((x) => [x.who, barKey(book.id, way, x.who), 'coming']));
    const at = found.findIndex(([shown]) => shown.toLowerCase() === name);
    if (at < 0) continue;
    const [, key, step] = found[at];
    page.view.open.set(key, step);
    page.pressed = key;
    page.draw();
    const bar = page.box.querySelector(`[data-money-key="${CSS.escape(key)}"]`);
    if (bar) bar.scrollIntoView({ block: 'start' });
    return true;
  }
  return false;
}
