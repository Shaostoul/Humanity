// What came in, month by month (docs/design/money-page.md, "Month by month"): the website's sums against the
// worked examples the desktop app reads too (crates/humanity-protocol/src/server_books_month_tests.rs).
//
// Each was seen red first, 2027-01-01: a month that is not over counted as nothing, the month a book is listed
// since counted whole, a corrected line added up, a sale of the coin taken for income, the lines in the order of
// their size, and the smallest names left out instead of sharing a line. Of the drawn page: one shape for every
// line, a line drawn over a month nobody wrote anything for, the oldest month first in the table, a chart of a
// single month, and the pointer's box past the graph's edge.
'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const H = require('./money-page-harness.js');

const FIX = require('./fixtures/income-by-month-v1.json');
const W = JSON.parse(require('node:fs').readFileSync(path.join(__dirname, '..', '..', 'data', 'i18n', 'en.json'), 'utf8')).books;
const load = () => import(pathToFileURL(path.join(__dirname, '..', '..', 'web', 'shared', 'server-books.js')).href);
test.after(H.close);

/** A chart as the worked examples write it. */
const plain = (c) => ({ currency: c.currency, months: c.months, so_far: c.soFar, kinds: c.kinds, lines: c.lines, together: c.together });

test('the made-up year: every way its own line, a month with nothing 0, a month nobody wrote down a gap, the coin in its own currency', async () => {
  const B = await load();
  const books = B.whole(FIX.books);
  const written = B.parseDate(FIX.written);
  assert.equal(B.problem(books, written), null, 'books a server would take');
  for (const [id, charts] of Object.entries(FIX.charts)) assert.deepEqual(B.incomeByMonth(books, id, written).map(plain), charts, id);
  assert.deepEqual(B.incomeByMonth(books, 'nobody', written), []);
});

test('the worked examples', async () => {
  const B = await load();
  for (const c of FIX.cases) {
    const entries = c.in.map(([date, who, amount, currency, usd, corrected], n) => ({ id: `e-${n}`, book: 'a', date, name: 'An example payment', paid_to_or_by: who, in_or_out: 'in', kind: 'tips',
      amount, currency: currency || 'USD', ...(usd ? { usd_then: usd } : {}), ...(corrected ? { corrected } : {}) }));
    const book = { id: 'a', title: 'A', ...(c.complete_since ? { complete_since: c.complete_since } : {}) };
    const books = B.whole({ books: [book], items: [], entries, holdings: [] });
    const got = B.incomeByMonth(books, 'a', B.parseDate(c.written)).map(plain);
    const lines = (c.lines || []).map(([who, names, months]) => ({ who, names, months }));
    assert.deepEqual(got, c.none ? [] : [{ currency: 'USD', months: c.months, so_far: c.so_far, kinds: ['tips'], lines, together: c.together }], c.why);
  }
});

test('the scale, the words under it, the names at the ends and the breaks', async () => {
  const L = await import(pathToFileURL(path.join(__dirname, '..', '..', 'web', 'shared', 'named-lines.js')).href);
  // The same as src/gui/widgets/named_lines.rs's own tests.
  for (const [highest, top] of [[61, 80], [80, 80], [80.01, 100], [1.1, 2], [0.42, 0.5], [2500, 3000], [1000, 1000], [0, 1], [NaN, 1]]) assert.ok(Math.abs(L.roundTop(highest) - top) < 1e-9, `${highest}: ${L.roundTop(highest)}`);
  assert.deepEqual([0.4, 1, 1.1, 5, 7, 13, 1000].map(L.stepUnder), [1, 1, 2, 6, 12, 24, 600]);
  assert.deepEqual(L.apart([50, 10, 52], 12, 0, 100), [50, 10, 62]);
  assert.deepEqual(L.apart([99, 98, 97], 12, 0, 100), [100, 88, 76], 'pushed up from the bottom');
  assert.deepEqual(L.runs([null, 1, 0, null, null, 2]), [[[1, 1], [2, 0]], [[5, 2]]]);
});

/** Each card of the Money part: its title, and its charts with what stands in them and in their tables. */
const cards = () => [...document.querySelectorAll('#money .money-card')].map((c) => ({
  title: c.querySelector('h3').textContent,
  charts: [...c.querySelectorAll('.money-months')].map((m) => ({
    label: m.querySelector('.named-lines').getAttribute('aria-label'),
    lines: m.querySelectorAll('.named-line.line').length,
    // A mark's shape: how many corners, and whether it stands on one of them.
    marks: new Set([...m.querySelectorAll('.named-line:not(.line) .mark')].map((g) => { const c = (g.getAttribute('points') || '').split(' '); return c.length + (c[1] && c[0].split(',')[1] === c[1].split(',')[1] ? 'flat' : 'point'); })).size,
    names: [...m.querySelectorAll('.name')].map((n) => n.textContent),
    note: [...m.querySelectorAll('p')].map((p) => p.textContent).slice(1),
    rows: [...m.querySelectorAll('tr')].map((r) => [...r.children].map((x) => x.textContent)),
  })),
  text: c.textContent,
}));

test('the Money part draws them on a computer and on a phone, and its table says the same figures', { skip: H.skip }, async () => {
  for (const width of [1280, 412]) {
    const p = await H.open('/donate', width, { answer: await H.signed(FIX.books) });
    await p.until('the charts', () => document.querySelectorAll('#money .named-lines svg').length === 3);
    // Pressing something draws the part again, charts and all, before anybody sees it: nothing below a chart jumps, and a link to
    // one bar lands on it. Red with the charts left to come a moment later.
    const again = await p.run(() => { document.querySelector('#money button.money-bar').click(); return document.querySelectorAll('#money .named-lines svg').length; });
    assert.equal(again, 3, 'at once');
    await p.run(() => document.querySelector('#money button.money-bar').click());
    // Nothing of a table until it is asked for.
    assert.equal(await p.run(() => document.querySelectorAll('#money table').length), 0);
    await p.run(() => { for (let n = 0; n < 3; n++) document.querySelector('.money-months > .hos-button[aria-expanded="false"]').click(); });
    await p.until('the charts again', () => document.querySelectorAll('#money .named-lines svg').length === 3);
    const [, town, talks, coin] = await p.run(cards);

    assert.deepEqual([town.charts.length, talks.charts.length, coin.charts.length], [1, 1, 1], 'a currency with one month is no chart');
    const [a, b, c] = [town, talks, coin].map((x) => x.charts[0]);
    assert.deepEqual([a.label, b.label, c.label], [W.chart_dollars, W.chart_dollars, 'Commission each month, in SOL']);
    // Every line has its own mark and its name at its end; a month nobody wrote anything for breaks it.
    assert.deepEqual([a.lines, a.marks, b.lines, c.lines], [4, 4, 2, 2]);
    assert.deepEqual([...a.names].sort(), ['Example pledges', 'Example shop', 'Example tips', 'Example videos']);
    assert.deepEqual([a.note, c.note], [[W.chart_gap], [W.chart_gap]]);
    assert.deepEqual(a.rows[0], [W.chart_month, W.chart_together, 'Example pledges', 'Example tips', 'Example videos', 'Example shop']);
    assert.deepEqual(a.rows[1], ['December 2026, so far', '$79.50', '$46', '$12', '\u2013', '$21.50'], 'the newest first');
    assert.deepEqual(a.rows[4], ['September 2026', '$106.45', '$38', '$50', '$14.05', '$4.40']);
    assert.equal(a.rows.length, 13);
    assert.deepEqual(c.rows.slice(1).map((r) => r[1]), ['0.2 SOL', '0.750000001 SOL', '\u2013', '1.1 SOL', '0.42 SOL'], 'one way needs no sum of all');
    // The coin is in no other card, and its note stands above its chart.
    for (const other of [town, talks]) assert.doesNotMatch(other.text, /SOL|SMPL|launchpad/);
    assert.ok(coin.text.indexOf('Nothing is promised about the coin.') < coin.text.indexOf(c.label) && coin.text.indexOf('Nothing is promised') > 0);

    // Pointing at the last month says every line's figure there, and nothing stands outside the window.
    const told = await p.run(() => {
      const g = document.querySelector('.named-lines');
      const r = g.getBoundingClientRect();
      const mark = [...g.querySelectorAll('circle.mark')][11].getBoundingClientRect(); // the last month of the first line
      g.dispatchEvent(new PointerEvent('pointerdown', { clientX: mark.left + mark.width / 2, clientY: r.top + 40, bubbles: true }));
      const box = g.querySelector('.named-lines-told').getBoundingClientRect();
      return { words: g.querySelector('.named-lines-told').textContent, inside: box.left >= r.left - 1 && box.right <= r.right + 1, wide: document.documentElement.scrollWidth <= innerWidth };
    });
    assert.deepEqual(told.words.split('\n'), ['December 2026, so far', 'Example pledges: $46', 'Example tips: $12', `Example videos: ${W.chart_nothing}`, 'Example shop: $21.50']);
    assert.deepEqual([told.inside, told.wide], [true, true], String(width));
  }
});
