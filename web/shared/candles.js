// candles.js: a price over time, as candles or as a line: what is known, what is not, and the sums of drawing it
// (docs/design/price-chart.md).
//
// The twin of crates/humanity-protocol/src/candles.rs, whose comments hold the why; both are held to
// scripts/tests/fixtures/candles-v1.json. Change the two together. Times are seconds since 1970. A series is
//
//   { step, candles: [{ at, open, high, low, close, traded }], known: [[from, to]], prices: [[at, price]], apart }
//
// `known` are the stretches every trade was read of, `prices` single ones looked up for the time before, `apart` seconds
// from each other, and `traded` is null where it is not known.

const DAY = 86400;

/** How long one candle can stand for: 5 minutes, 1 hour, 4 hours, 1 day. */
export const STEPS = [300, 3600, 14400, DAY];
/** How far back a chart can look: 1 day, 1 week, 1 month, 3 months, 1 year, and all there is (0). */
export const RANGES = [DAY, 7 * DAY, 30 * DAY, 90 * DAY, 365 * DAY, 0];
/** The most candles one answer carries, but for whole days. */
export const MOST = 1000;
const TOGETHER = [300, 900, 1800, 3600, 7200, 14400, 28800, DAY, 2 * DAY, 4 * DAY, 8 * DAY, 16 * DAY, 32 * DAY, 64 * DAY];

const mod = (a, b) => ((a % b) + b) % b;
const pairs = (list, ok) => list.every((v, n) => !n || ok(list[n - 1], v));

/** Whether it can be drawn: in order, without a price that is none. */
export function sound(s) {
  const price = (p) => Number.isFinite(p) && p >= 0;
  const lists = s && [s.candles, s.known, s.prices || []].every(Array.isArray);
  if (!lists || !(s.step > 0)) return false;
  const whole = (c) => [c.open, c.high, c.low, c.close].every(price) && c.low <= Math.min(c.open, c.close)
    && c.high >= Math.max(c.open, c.close) && (c.traded === null || c.traded === undefined || price(c.traded));
  const prices = s.prices || [];
  return s.candles.every(whole) && pairs(s.candles, (a, b) => a.at + s.step <= b.at)
    && s.known.every(([a, b]) => a < b) && pairs(s.known, (a, b) => a[1] <= b[0])
    && prices.every((p) => price(p[1])) && pairs(prices, (a, b) => a[0] < b[0]) && (!prices.length || s.apart > 0);
}

/** The stretches something is known of, those that touch as one. */
function told(s) {
  return joined([...(s.prices || []).map(([at]) => [at, at + s.apart]), ...s.known]);
}

/** Stretches in their order, those that touch as one. */
function joined(all) {
  const out = [];
  for (const [from, to] of [...all].sort((a, b) => a[0] - b[0] || a[1] - b[1])) {
    const last = out[out.length - 1];
    if (last && from <= last[1]) last[1] = Math.max(last[1], to);
    else out.push([from, to]);
  }
  return out;
}

/** From the first moment something is known of to the last, or null. */
export function whole(s) {
  const all = told(s);
  return all.length ? [all[0][0], all[all.length - 1][1]] : null;
}

/** The stretches between `from` and `to` of which nothing is known. */
export function unknown(s, from, to) {
  const out = [];
  let at = from;
  for (const [a, b] of told(s)) {
    if (a > at && at < to) out.push([at, Math.min(a, to)]);
    at = Math.max(at, b);
  }
  if (at < to) out.push([at, to]);
  return out;
}

/** The price as a line, one run for each stretch something is known of, never over one nothing is known of. */
export function line(s) {
  const out = [];
  for (const [from, to] of told(s)) {
    const run = (s.prices || []).filter(([at]) => from <= at && at < to && !s.known.some(([a, b]) => a <= at && at < b)).map(([at, p]) => [at, p]);
    let ended = null;
    for (const c of s.candles) {
      if (!(from < c.at + s.step && c.at < to)) continue;
      if (!ended) run.push([Math.max(c.at, from), c.open]);
      else if (ended[0] < c.at) run.push([c.at, ended[1]]);
      ended = [Math.min(c.at + s.step, to), c.close];
      run.push([...ended]);
    }
    if (!run.length) continue;
    const [end, price] = run[run.length - 1];
    if (end < to) run.push([to, price]);
    out.push(run);
  }
  return out;
}

/** The same with every price, and not the money traded, `by` times as much. */
export const times = (s, by) => ({
  ...s,
  candles: s.candles.map((c) => ({ ...c, open: c.open * by, high: c.high * by, low: c.low * by, close: c.close * by })),
  prices: (s.prices || []).map(([at, p]) => [at, p * by]),
});

/** What there is from a moment on. */
export const from = (s, moment) => ({
  ...s,
  candles: s.candles.filter((c) => c.at >= moment),
  known: s.known.filter(([, b]) => b > moment).map(([a, b]) => [Math.max(a, moment), b]),
  prices: (s.prices || []).filter(([at]) => at >= moment),
});

/** The same drawn with longer candles, each of whole ones. */
export function gathered(s, step) {
  const known = joined(s.known);
  const now = known.length ? known[known.length - 1][1] : 0;
  const candles = together(s.candles, step);
  let n = 0;
  for (const c of candles) {
    while (n + 1 < known.length && known[n + 1][0] <= c.at) n++;
    const [from, to] = known[n] || [Infinity, 0];
    if (from > c.at || to <= c.at || to < Math.min(c.at + step, now)) c.traded = null;
  }
  return { ...s, step, candles };
}

/** What is known of a moment: { candle }, { quiet: the price it stayed at }, { price: [at, price] } or null. */
export function at(s, moment) {
  const found = s.candles.findIndex((c) => c.at > moment);
  const after = found < 0 ? s.candles.length : found;
  const before = s.candles[after - 1];
  if (before && moment < before.at + s.step) return { candle: before };
  const k = s.known.find(([a, b]) => a <= moment && moment < b);
  if (k) {
    const next = s.candles[after];
    if (before && before.at + s.step > k[0]) return { quiet: before.close };
    return next && next.at < k[1] ? { quiet: next.open } : null;
  }
  const price = (s.prices || []).findLast((p) => p[0] <= moment);
  return price && moment < price[0] + s.apart ? { price } : null;
}

/** The last price there is, or null. */
export const last = (s) => (s.candles.length ? s.candles[s.candles.length - 1].close : (s.prices || []).length ? s.prices[s.prices.length - 1][1] : null);

/** Neighbors as one candle each, `step` seconds long. */
function together(candles, step) {
  const out = [];
  for (const c of candles) {
    const at = Math.floor(c.at / step) * step;
    const one = out[out.length - 1];
    if (!one || one.at !== at) { out.push({ ...c, at }); continue; }
    one.high = Math.max(one.high, c.high);
    one.low = Math.min(one.low, c.low);
    one.close = c.close;
    one.traded = typeof one.traded === 'number' && typeof c.traded === 'number' ? one.traded + c.traded : null;
  }
  return out;
}

/** How long one drawn candle stands for, where one of `step` seconds would be `wide` points and `least` are needed. */
export const drawnStep = (step, wide, least) => TOGETHER.find((s) => s >= step && s % step === 0 && wide * (s / step) >= least) || step;

/** Whether candles of `step` seconds are offered for a look `range` seconds back, over all there is (`age`) where that is 0. */
export function offered(step, range, age) {
  const long = range || age;
  return step * 2 <= Math.max(long, DAY) && (step === STEPS[3] || Math.floor(long / step) <= MOST);
}

/** The shortest of the steps offered for a range that leaves no more than 300 candles, or the longest offered. */
export function fitting(range, age) {
  const list = STEPS.filter((s) => offered(s, range, age));
  return list.find((s) => Math.floor((range || age) / s) <= 300) || list[list.length - 1] || STEPS[3];
}

/** `by` times as long (under 1: closer), the moment `at` staying where it is. Views are { from, to }. */
export function zoomed(view, at, by, all, least) {
  const long = view.to - view.from;
  const most = all.to - all.from;
  const now = Math.min(Math.max(long * by, Math.min(least, most)), most);
  const from = at - (at - view.from) * (now / long);
  return moved({ from, to: from + now }, 0, all);
}

/** Later by so many seconds, never past `all`, nor longer than it. */
export function moved(view, by, all) {
  const long = Math.min(view.to - view.from, all.to - all.from);
  const from = Math.max(Math.min(view.from + by, all.to - long), all.from);
  return { from, to: from + long };
}

/** Round prices between `low` and `high`, no closer than a part in `most`, and the places that tell them apart. */
export function priceMarks(low, high, most) {
  if (!(high > low) || !most) return { marks: [low], places: 0 };
  const rough = (high - low) / most;
  const ten = 10 ** Math.floor(Math.log10(rough));
  const step = [1, 2, 5, 10].map((n) => n * ten).find((s) => s >= rough * (1 - 1e-9)) || ten * 10;
  const places = Math.min(Math.max(-Math.floor(Math.log10(step * (1 + 1e-9))), 0), 20);
  const marks = [];
  for (let n = Math.ceil(low / step - 1e-9); n <= Math.floor(high / step + 1e-9); n++) marks.push(n * step);
  return { marks, places };
}

/** Round moments by the reader's own clock: `[[at, 'clock' | 'day' | 'month' | 'year']]`; `offset(at)` is how many seconds it
 * is ahead of UTC. The hour a clock skips in spring has no mark. */
export function timeMarks(from, to, most, offset) {
  if (to <= from || !most) return [];
  const here = (at) => at + offset(at);
  const moment = (local) => local - offset(local - offset(from));
  const long = to - from;
  const inside = ([at]) => from <= at && at <= to;
  for (const step of [300, 900, 1800, 3600, 10800, 21600, 43200, DAY, 2 * DAY, 7 * DAY, 14 * DAY]) {
    if (Math.floor(long / step) >= most) continue;
    const first = Math.floor(here(from) / step);
    const out = [];
    for (let n = first; n <= first + Math.floor(long / step) + 2; n++) out.push([moment(n * step), mod(n * step, DAY) === 0 ? 'day' : 'clock']);
    return out.filter(inside).filter(([at], n, all) => !n || all[n - 1][0] !== at);
  }
  const day = new Date(Math.floor(here(from) / DAY) * DAY * 1000);
  const first = day.getUTCFullYear() * 12 + day.getUTCMonth();
  const months = Math.floor(long / (28 * DAY)) + 2;
  const every = [1, 3, 6, 12, 24, 60, 120].find((n) => Math.floor(months / n) < most) || 1200;
  const out = [];
  for (let n = Math.floor(first / every); n <= Math.floor((first + months) / every); n++) {
    const m = n * every;
    out.push([moment(Date.UTC(Math.floor(m / 12), mod(m, 12), 1) / 1000), mod(m, 12) === 0 ? 'year' : 'month']);
  }
  return out.filter(inside);
}

/** A number with so many places after the point, and a comma after every three digits before it. */
export function writtenTo(n, places) {
  const [front, rest] = n.toFixed(places).split('.');
  const said = front.replace(/\B(?=(\d{3})+$)/g, ',');
  return rest ? `${said}.${rest}` : said;
}

/** A price as people write one: four digits that count, never an exponent. */
export function writtenOut(n) {
  if (n === 0) return '0';
  const text = writtenTo(n, Math.min(Math.max(3 - Math.floor(Math.log10(Math.abs(n))), 0), 20));
  return text.includes('.') ? text.replace(/0+$/, '').replace(/\.$/, '') : text;
}

/** A made-up price that wanders, for samples and tests, the same every time; it ends at `end`. */
export function madeUp(step, candles, end) {
  const till = Math.floor(end / step) * step;
  const from = till - candles * step;
  let seed = 20270101;
  const next = () => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return (seed >>> 8) / 16777216;
  };
  const part = (a, b) => Math.floor((candles * a) / b);
  const [gap, quiet] = [[part(2, 5), part(1, 2)], [part(7, 10), part(3, 4)]];
  const out = { step, candles: [], known: [], prices: [], apart: step * 4 };
  let price = 2;
  for (let n = Math.floor(candles / 20) + 2; n >= 1; n--) {
    out.prices.push([from - n * step * 4, price]);
    price *= 0.97 + 0.07 * next();
  }
  for (let n = 0; n < candles; n++) {
    const [a, b, c, d] = [next(), next(), next(), next()];
    const close = price * (0.975 + 0.053 * a);
    const still = quiet[0] <= n && n < quiet[1];
    if (!(gap[0] <= n && n < gap[1]) && !still) {
      out.candles.push({
        at: from + n * step, open: price, high: Math.max(price, close) * (1 + 0.012 * b), low: Math.min(price, close) * (1 - 0.012 * c), close,
        traded: Math.round(200 + 4000 * d * d * d),
      });
    }
    if (!still) price = close;
  }
  out.known = [[from, from + gap[0] * step], [from + gap[1] * step, till]];
  return out;
}
