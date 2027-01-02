// A price over time, as candles or as a line (web/shared/candles.js), against the examples the app's twin
// (crates/humanity-protocol/src/candles.rs) answers too: what is known, what is not, and the sums of drawing it.
const test = require('node:test');
const assert = require('node:assert');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const ROOT = path.resolve(__dirname, '..', '..');
const f = require('./fixtures/candles-v1.json');
const read = import(pathToFileURL(path.join(ROOT, 'web', 'shared', 'candles.js')).href);
const near = (a, b) => Math.abs(a - b) <= 1e-9 * Math.max(Math.abs(a), Math.abs(b), 1e-12);

// Red with a line drawn on over a stretch nothing is known of.
test('what is not known is never drawn over', async () => {
  const c = await read;
  assert.ok(c.sound(f.series));
  assert.deepStrictEqual(c.whole(f.series), f.whole);
  assert.deepStrictEqual(c.line(f.series), f.line);
  assert.deepStrictEqual(c.times(f.series, 10), f.times);
  assert.strictEqual(c.last(f.series), f.last);
  for (const s of f.from) assert.deepStrictEqual(c.from(f.series, s.moment), s.is, String(s.moment));
  for (const u of f.unknown) assert.deepStrictEqual(c.unknown(f.series, u.from, u.to), u.is, JSON.stringify(u));
  // Every point of the line lies in a stretch something is known of.
  for (const run of c.line(f.series)) assert.deepStrictEqual(c.unknown(f.series, run[0][0], run[run.length - 1][0]), []);
  const empty = { step: 300, candles: [], known: [], prices: [], apart: 0 };
  assert.deepStrictEqual([c.whole(empty), c.last(empty), c.line(empty)], [null, null, []]);
});

// Red with a quiet stretch and an unread one answered the same.
test('a moment says what is known of it, and when nothing is', async () => {
  const c = await read;
  for (const a of f.at) assert.deepStrictEqual(c.at(f.series, a.moment), a.is, String(a.moment));
  assert.deepStrictEqual(c.at(f.at_start_quiet.series, f.at_start_quiet.moment), f.at_start_quiet.is);
  const kinds = new Set(f.at.map((a) => (a.is ? Object.keys(a.is)[0] : 'nothing')));
  assert.deepStrictEqual([...kinds].sort(), ['candle', 'nothing', 'price', 'quiet'], 'an example of each');
});

test('a series that makes no sense is refused', async () => {
  const c = await read;
  f.unsound.forEach((s, n) => assert.ok(!c.sound(s), `example ${n}`));
  for (const s of [null, {}, { step: 300, candles: {}, known: [] }, { ...f.series, candles: [{ at: 0 }] }]) assert.ok(!c.sound(s), JSON.stringify(s));
});

test('neighbors are drawn as one candle', async () => {
  const c = await read;
  for (const g of f.together) assert.deepStrictEqual(c.together(f.series.candles, g.step), g.is, String(g.step));
  for (const d of f.drawn) assert.strictEqual(c.drawnStep(d.step, d.wide, d.least), d.is, JSON.stringify(d));
});

test('a range offers the steps that fit it', async () => {
  const c = await read;
  for (const o of f.offered) {
    assert.deepStrictEqual(c.STEPS.filter((s) => c.offered(s, o.range, o.age)), o.is, JSON.stringify(o));
    assert.strictEqual(c.fitting(o.range, o.age), o.fitting, JSON.stringify(o));
  }
  for (const r of c.RANGES) assert.ok(f.offered.some((o) => o.range === r), `no example for ${r}`);
});

test('the chart is moved within what there is', async () => {
  const c = await read;
  const all = { from: 0, to: 1000 };
  const same = (a, b) => near(a.from, b.from) && near(a.to, b.to);
  for (const z of f.views) assert.ok(same(c.zoomed(z.view, z.at, z.by, all, z.least), z.is), JSON.stringify(z));
  for (const m of f.moves) assert.ok(same(c.moved(m.view, m.by, all), m.is), JSON.stringify(m));
});

// Red with the clock's offset of the first moment used for all of them.
test('the scales have round marks', async () => {
  const c = await read;
  for (const p of f.prices) {
    const is = c.priceMarks(p.low, p.high, p.most);
    assert.ok(is.marks.length === p.marks.length && is.marks.every((m, n) => near(m, p.marks[n])) && is.places === p.places, JSON.stringify([p, is]));
    const words = is.marks.map((m) => c.writtenTo(m, is.places));
    assert.strictEqual(new Set(words).size, words.length, `two marks with the same words: ${words}`);
  }
  const offset = (at) => (at < f.clock_forward_at ? f.before : f.after);
  for (const m of f.moments) {
    const is = c.timeMarks(m.from, m.to, m.most, offset);
    assert.deepStrictEqual(is, m.is, JSON.stringify(m));
    // A mark that names a day stands where the reader's own clock begins one.
    for (const [at, kind] of is) if (kind !== 'clock') assert.strictEqual((at + offset(at)) % 86400, 0, `${at}`);
  }
});

test('a number is written as people write it', async () => {
  const c = await read;
  for (const w of f.written) assert.strictEqual(c.writtenOut(w.n), w.is);
  for (const w of f.written_to) assert.strictEqual(c.writtenTo(w.n, w.places), w.is);
});

test('the made-up price has one of everything a chart must be able to show', async () => {
  const c = await read;
  const s = c.madeUp(f.made_up.step, f.made_up.candles, f.made_up.end);
  assert.deepStrictEqual(s, f.made_up.is);
  assert.ok(c.sound(s));
  assert.strictEqual(c.unknown(s, ...c.whole(s)).length, 1, 'one stretch nothing is known of');
  assert.ok(s.prices.length > 1 && s.candles.some((x) => x.close > x.open) && s.candles.some((x) => x.close < x.open));
});
