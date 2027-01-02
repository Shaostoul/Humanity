// candle-chart.js: a price over time that a person can look into: candles or a line, what was traded under it, closer and
// further, and every candle read out in words (docs/design/price-chart.md).
//
// The twin of src/gui/widgets/candle_chart.rs, whose comments hold the why: the same choices, the same places, the same
// words. The sums are candles.js. Change the two together. The styles are /shared/candle-chart.css.
//
//   const chart = candleChart({ label, money, coins, ask });
//   page.append(chart.box);
//
// `money(number)` puts an amount into words ("$0.0000591" from "0.0000591"), `coins` is how many there are, which offers the
// value of them all (0: no such choice), and `ask(range, step)` answers `{ series, age }` for a look so many seconds back
// (0: everything), or null when nothing came. `chart.again()` asks anew and keeps the place a person went to.

import { RANGES, STEPS, at, drawnStep, fitting, gathered, last, line, moved, offered, priceMarks, sound, timeMarks, times, unknown, whole, writtenOut, writtenTo, zoomed } from './candles.js';

const SVG = 'http://www.w3.org/2000/svg';
/** The least width that tells a hollow candle from a filled one. */
const LEAST = 6;
/** How far apart dots are told from a thick line. */
const DOTS = 8;
/** The closest look: so many candles across. */
const CLOSEST = 8;

const t = (key, vars) => window.i18n.t(key, vars);
const el = (tag, cls, words) => {
  const n = document.createElement(tag);
  if (cls) n.className = cls;
  if (words !== undefined) n.textContent = words;
  return n;
};
const svg = (tag, cls, attrs) => {
  const n = document.createElementNS(SVG, tag);
  if (cls) n.setAttribute('class', cls);
  for (const [k, v] of Object.entries(attrs || {})) n.setAttribute(k, v);
  return n;
};

/** How many seconds the reader's clock is ahead of UTC at a moment. */
const offset = (moment) => -new Date(moment * 1000).getTimezoneOffset() * 60;
const here = (moment) => new Date((moment + offset(moment)) * 1000);
const two = (n) => String(n).padStart(2, '0');
const clock = (moment) => `${two(here(moment).getUTCHours())}:${two(here(moment).getUTCMinutes())}`;
const month = (moment, kind) => t(`calendar.month_${kind}${here(moment).getUTCMonth() + 1}`);
const day = (moment) => t('files.item_view.day', { day: here(moment).getUTCDate(), month: month(moment, ''), year: here(moment).getUTCFullYear() });

/** A day and a time by the reader's clock. */
export const momentWords = (moment) => t('chart.day_time', { day: day(moment), time: clock(moment) });

/** What stands under a mark of the time. */
export function markWords(moment, kind) {
  if (kind === 'clock') return clock(moment);
  if (kind === 'day') return t('calendar.date_short', { month: month(moment, 'short_'), day: here(moment).getUTCDate() });
  return kind === 'year' ? String(here(moment).getUTCFullYear()) : month(moment, 'short_');
}

/** A stretch of time by the reader's clock: "1 January 2027, 14:00 to 15:00", or only its days where it is made of whole ones. */
export function stretchWords(from, to) {
  const starts = (m) => clock(m) === '00:00';
  if (starts(from) && starts(to)) return day(from) === day(to - 1) ? day(from) : t('chart.from_to', { from: day(from), to: day(to - 1) });
  const end = day(from) === day(to) || (starts(to) && day(from) === day(to - 1)) ? clock(to) : momentWords(to);
  return t('chart.from_to', { from: momentWords(from), to: end });
}

/** A length of time: "5 minutes", "4 hours", "2 days". */
export function longWords(seconds) {
  const [key, one] = seconds % 86400 === 0 ? ['days', 86400] : seconds % 3600 === 0 ? ['hours', 3600] : ['minutes', 60];
  return window.i18n.tn(`chart.${key}`, seconds / one);
}

/** Joined buttons, one of them chosen: `choices` are [value, words, hint]. */
function choice(label, choices, chosen, pick) {
  const row = el('div', 'view-toggle');
  row.setAttribute('role', 'group');
  row.setAttribute('aria-label', label);
  for (const [value, words, hint] of choices) {
    const n = el('button', 'view-toggle-seg', words);
    n.type = 'button';
    n.setAttribute('aria-pressed', String(value === chosen));
    window.i18n.hint(n, hint);
    n.onclick = () => value !== chosen && pick(value);
    row.append(n);
  }
  return row;
}

export function candleChart(options) {
  const box = el('div', 'candle-chart');
  box.setAttribute('role', 'group');
  box.setAttribute('aria-label', options.label);
  const choices = el('div', 'candle-choices');
  const said = el('div', 'candle-told');
  said.setAttribute('role', 'status');
  const plot = el('div', 'candle-plot');
  plot.tabIndex = 0;
  plot.setAttribute('role', 'application');
  plot.setAttribute('aria-label', options.label);
  const foot = el('div', 'candle-foot');
  box.append(choices, said, plot, foot);

  const look = { kind: 'candles', all: false, range: RANGES[1], step: 0, view: null, pointed: null };
  let told = null; // { series, age } as the answer came
  let asked = 0;

  /** The stretches as they are drawn now: in the chosen amount, with candles long enough to be told apart. */
  function drawn() {
    const s = look.all && options.coins ? times(told.series, options.coins) : told.series;
    const width = Math.max(1, plot.clientWidth - 70);
    return gathered(s, drawnStep(s.step, (width * s.step) / (look.view.to - look.view.from), LEAST));
  }
  const all = () => {
    const [from, to] = whole(told.series);
    return { from, to };
  };
  const ready = () => told && whole(told.series);

  async function ask(keep) {
    const turn = ++asked;
    box.setAttribute('aria-busy', 'true');
    if (!told) said.textContent = t('chart.waiting');
    const step = look.step || fitting(look.range, told ? told.age : 0);
    const answer = await options.ask(look.range, step);
    if (turn !== asked) return;
    box.removeAttribute('aria-busy');
    const good = answer && sound(answer.series);
    if (!good) {
      if (!told) said.textContent = t('chart.no_answer');
      return;
    }
    const before = keep && ready() ? all() : null;
    told = answer;
    look.step = told.series.step;
    if (!ready()) look.view = null;
    // Somebody who stands at the newest price goes on with it; everybody else stays where they are.
    else if (!before || !look.view) look.view = all();
    else if (look.view.from <= before.from && look.view.to >= before.to) look.view = all();
    else look.view = moved(look.view, look.view.to >= before.to ? all().to - before.to : 0, all());
    if (!keep) look.pointed = null;
    draw();
  }

  function drawChoices() {
    const ranges = RANGES.map((r) => [r, t(`chart.last_${r / 86400}d`), r ? 'chart.range_hint' : 'chart.range_all_hint']);
    const steps = STEPS.filter((s) => offered(s, look.range, told ? told.age : 0)).map((s) => [s, longWords(s), 'chart.step_hint']);
    const named = (label, row) => {
      const n = el('div', 'candle-choice');
      n.append(el('span', '', label), row);
      return n;
    };
    const again = (change) => (value) => { change(value); draw(); };
    const row = [choice(t('chart.candles'), [['candles', t('chart.candles'), 'chart.candles_hint'], ['line', t('chart.line'), 'chart.line_hint']], look.kind, again((v) => { look.kind = v; }))];
    if (options.coins) row.push(choice(t('chart.one'), [[false, t('chart.one'), 'chart.one_hint'], [true, t('chart.all'), 'chart.all_hint']], look.all, again((v) => { look.all = v; })));
    row.push(choice(t('chart.range'), ranges, look.range, (r) => { look.range = r; look.step = 0; drawChoices(); ask(false); }));
    if (steps.length > 1) row.push(named(t('chart.step'), choice(t('chart.step'), steps, look.step, (s) => { look.step = s; drawChoices(); ask(false); })));
    choices.replaceChildren(...row);
  }

  /** What is known of the moment pointed at, or of the newest one, in words. */
  function tell(s) {
    const moment = look.pointed ?? all().to - 1;
    const is = at(s, moment);
    const slot = Math.floor(moment / s.step) * s.step;
    const money = (n) => options.money(writtenOut(n));
    const parts = [];
    const say = (key, words) => {
      const n = el('span', '', `${t(`chart.${key}`)} `);
      n.append(el('b', '', words));
      parts.push(n);
    };
    parts.push(el('strong', '', is && is.price ? momentWords(is.price[0]) : stretchWords(Math.max(slot, all().from), Math.min(slot + s.step, all().to))));
    if (is && is.candle) {
      const c = is.candle;
      for (const [key, n] of [['first', c.open], ['most', c.high], ['least', c.low], ['end', c.close]]) say(key, money(n));
      say('traded', typeof c.traded === 'number' ? money(c.traded) : t('chart.not_known'));
    } else if (is && is.price) {
      say('price_then', money(is.price[1]));
      parts.push(el('span', '', t('chart.looked_up')));
    } else parts.push(el('span', '', is ? t('chart.quiet', { price: money(is.quiet) }) : t('chart.nothing')));
    said.replaceChildren(...parts);
  }

  function drawFoot(s) {
    const key = (mark, words) => {
      const n = el('span', 'candle-key');
      n.append(mark, document.createTextNode(words));
      return n;
    };
    const sample = (draws) => {
      const n = svg('svg', '', { width: 14, height: 14, viewBox: '0 0 14 14', 'aria-hidden': 'true' });
      n.append(...draws);
      return n;
    };
    const marks = el('div', 'candle-keys');
    if (look.kind === 'candles') {
      marks.append(key(sample([svg('path', 'wick', { d: 'M7 0V3M7 11V14' }), svg('path', 'up', { d: 'M3.5 3H10.5V11H3.5Z' })]), t('chart.key_up')),
        key(sample([svg('path', 'wick', { d: 'M7 0V14' }), svg('path', 'down', { d: 'M3.5 3H10.5V11H3.5Z' })]), t('chart.key_down')));
    }
    if (unknown(s, look.view.from, look.view.to).length) marks.append(key(sample([svg('path', 'hatch', { d: 'M0 7L7 0M0 14L14 0M7 14L14 7' })]), t('chart.key_unknown')));
    marks.append(key(sample([svg('path', 'last', { d: 'M0 7H14' })]), t('chart.key_last')));
    const press = (key2, act, off) => {
      const n = el('button', 'hos-button secondary', t(`chart.${key2}`));
      n.type = 'button';
      n.disabled = off;
      window.i18n.hint(n, `chart.${key2}_hint`);
      n.onclick = act;
      return n;
    };
    const long = look.view.to - look.view.from;
    const wide = all().to - all().from;
    const buttons = el('div', 'candle-zoom');
    buttons.append(press('closer', () => zoom(0.5), long <= told.series.step * CLOSEST * 1.001), press('further', () => zoom(2), long >= wide * 0.999),
      press('whole', () => { look.view = all(); draw(); }, long >= wide * 0.999));
    foot.replaceChildren(marks, buttons);
    if (look.kind === 'candles' && s.step > told.series.step) foot.append(el('p', '', t('chart.wide', { wide: longWords(s.step), step: longWords(told.series.step) })));
  }

  function zoom(by, around) {
    const v = look.view;
    look.view = zoomed(v, around ?? look.pointed ?? v.to, by, all(), told.series.step * CLOSEST);
    draw();
  }

  let place = null; // where the picture of now lies: its left edge, its width and the time it shows
  const momentAt = (x) => {
    const inside = (x - plot.getBoundingClientRect().left - place.left) / place.width;
    return look.view.from + Math.min(Math.max(inside, 0), 1) * (look.view.to - look.view.from);
  };

  function draw() {
    drawChoices();
    if (!told) return;
    if (!ready() || !plot.clientWidth) {
      if (!ready()) said.textContent = t('chart.empty');
      plot.replaceChildren();
      foot.replaceChildren();
      return;
    }
    const s = drawn();
    drawFoot(s);
    drawPlot(s);
    tell(s);
  }

  function drawPlot(s) {
    const style = getComputedStyle(plot);
    const size = parseFloat(style.fontSize);
    const pen = document.createElement('canvas').getContext('2d');
    pen.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
    const width = (words) => pen.measureText(words).width;
    const full = plot.clientWidth;
    const row = size * 1.35;
    const high = Math.round(Math.min(Math.max(full * 0.4, 210), 340));
    const low = Math.round(high * 0.24);
    const { from, to } = look.view;
    const inView = s.candles.filter((c) => c.at + s.step > from && c.at < to);
    const runs = line(s).map((run) => run.filter(([m], n) => (run[n + 1] || [m])[0] >= from && (run[n - 1] || [m])[0] <= to)).filter((run) => run.length);
    const drawLine = look.kind === 'line';

    // The range of the prices, with a little room over and under.
    const prices = runs.flat().filter(([m]) => m >= from && m <= to).map((p) => p[1]).concat(drawLine ? [] : inView.flatMap((c) => [c.high, c.low]));
    if (!prices.length) prices.push(...runs.flat().map((p) => p[1]), ...(runs.length ? [] : [last(s)]));
    let [bottom, top] = [Math.min(...prices), Math.max(...prices)];
    const room = (top - bottom) * 0.07 || top * 0.05 || 1;
    [bottom, top] = [Math.max(0, bottom - room), top + room];
    const { marks, places } = priceMarks(bottom, top, Math.floor(high / (row * 2.2)));
    const newest = last(s);
    const shown = newest >= bottom && newest <= top;
    const newestWords = options.money(writtenOut(newest));
    const most = Math.max(0, ...inView.map((c) => c.traded || 0));
    const mostWords = most ? options.money(writtenOut(most)) : '';
    const words = marks.map((m) => options.money(writtenTo(m, places)));
    const left = Math.ceil(Math.max(...[...words, newestWords, mostWords].map(width))) + size;
    const right = full - 1;
    const topY = Math.round(row / 2);
    const bottomY = topY + high;
    const barsY = bottomY + Math.round(row * 0.8);
    const endY = barsY + low;
    place = { left, width: right - left };
    const X = (m) => left + ((m - from) / (to - from)) * (right - left);
    const Y = (p) => bottomY - ((p - bottom) / (top - bottom)) * high;
    const at2 = (n) => n.toFixed(1);
    const out = svg('svg', '', { width: full, height: endY + row * 1.5, viewBox: `0 0 ${full} ${endY + row * 1.5}`, 'aria-hidden': 'true' });
    const text = (said2, cls, x, y) => {
      const n = svg('text', cls, { x: at2(x), y: at2(y) });
      n.textContent = said2;
      out.append(n);
    };

    // What is not known, first, so that nothing hides behind it.
    for (const [a, b] of unknown(s, from, to)) {
      const [x0, x1] = [X(a), X(b)];
      let d = '';
      for (let x = x0 - (endY - topY); x < x1; x += 10) {
        const [xa, xb] = [Math.max(x, x0), Math.min(x + endY - topY, x1)];
        if (xb > xa) d += `M${at2(xa)} ${at2(endY - (xa - x))}L${at2(xb)} ${at2(endY - (xb - x))}`;
      }
      out.append(svg('path', 'hatch', { d }));
      const note = t('chart.key_unknown');
      if (x1 - x0 > width(note) + size) {
        out.append(svg('rect', 'ground', { x: at2((x0 + x1 - width(note) - size) / 2), y: at2(topY + high / 2 - row / 2), width: at2(width(note) + size), height: at2(row) }));
        text(note, 'under', (x0 + x1) / 2, topY + high / 2);
      }
    }
    marks.forEach((m, n) => {
      out.append(svg('path', 'across', { d: `M${left} ${at2(Y(m))}H${right}` }));
      if (!shown || Math.abs(Y(m) - Y(newest)) > row) text(words[n], 'scale', left - size / 2, Y(m));
    });
    let clear = left - size;
    const unders = timeMarks(Math.ceil(from), Math.floor(to), Math.max(2, Math.floor((right - left) / (size * 4.5))), offset);
    for (const [m, kind] of unders) {
      const said2 = markWords(m, kind);
      const x = X(m);
      out.append(svg('path', 'across', { d: `M${at2(x)} ${topY}V${endY}` }));
      const half = width(said2) / 2;
      const stands = Math.min(x, full - half);
      if (stands - half < clear) continue;
      text(said2, kind === 'clock' ? 'under' : 'under day', stands, endY + row * 0.8);
      clear = stands + half + size * 0.6;
    }

    if (drawLine) {
      // In a picture of its own, which cuts it off at the edges of the time shown.
      const cut = svg('svg', '', { x: left, y: 0, width: right - left, height: endY });
      for (const run of runs) cut.append(svg('polyline', 'line', { points: run.map(([m, p]) => `${at2(X(m) - left)},${at2(Y(p))}`).join(' ') }));
      out.append(cut);
    } else {
      // The single prices looked up for the time before: a thin line, and a dot for each where there is room for them or where
      // it stands alone.
      const before = (s.prices || []).filter(([m]) => m >= from && m <= to && !s.known.some(([a, b]) => a <= m && m < b));
      const joined = (n) => n > 0 && n < before.length && before[n][0] - before[n - 1][0] <= s.apart;
      const room = before.length < 2 || (X(before[before.length - 1][0]) - X(before[0][0])) / (before.length - 1) >= DOTS;
      before.forEach((p, n) => { if (room || !(joined(n) || joined(n + 1))) out.append(svg('circle', 'dot', { cx: at2(X(p[0])), cy: at2(Y(p[1])), r: 2.5 })); });
      for (let n = 1; n < before.length; n++) if (joined(n)) out.append(svg('path', 'between', { d: `M${at2(X(before[n - 1][0]))} ${at2(Y(before[n - 1][1]))}L${at2(X(before[n][0]))} ${at2(Y(before[n][1]))}` }));
    }
    const wide = X(from + s.step) - left;
    const body = Math.max(1, Math.min(wide * 0.72, wide - 1.5));
    const d = { wick: '', up: '', down: '', barup: '', bardown: '' };
    for (const c of inView) {
      const mid = X(c.at + s.step / 2);
      const [x0, x1] = [mid - body / 2, mid + body / 2].map((x) => Math.min(Math.max(x, left), right));
      if (x1 <= x0) continue;
      const up = c.close >= c.open;
      const [y0, y1] = [Y(Math.max(c.open, c.close)), Y(Math.min(c.open, c.close))];
      if (!drawLine) {
        if (mid > left && mid < right) d.wick += `M${at2(mid)} ${at2(Y(c.high))}V${at2(y0)}M${at2(mid)} ${at2(y1)}V${at2(Y(c.low))}`;
        d[up ? 'up' : 'down'] += `M${at2(x0)} ${at2(y0)}H${at2(x1)}V${at2(Math.max(y1, y0 + 1))}H${at2(x0)}Z`;
      }
      if (c.traded && most) d[up && !drawLine ? 'barup' : 'bardown'] += `M${at2(x0)} ${endY}V${at2(endY - (c.traded / most) * low)}H${at2(x1)}V${endY}Z`;
    }
    for (const [cls, path] of Object.entries(d)) if (path) out.append(svg('path', cls.replace('bar', 'bar '), { d: path }));
    out.append(svg('path', 'across', { d: `M${left} ${endY}H${right}` }));
    text(t('chart.traded'), 'named', left + 4, barsY - row * 0.15);
    if (most) text(mostWords, 'scale', left - size / 2, barsY + row * 0.3);
    if (shown) {
      out.append(svg('path', 'last', { d: `M${left} ${at2(Y(newest))}H${right}` }));
      text(newestWords, 'scale newest', left - size / 2, Y(newest));
    }

    const line2 = svg('path', 'pointed');
    const dot = svg('circle', 'dot', { r: 4 });
    out.append(line2, dot);
    plot.replaceChildren(out);
    point = () => {
      const m = look.pointed;
      const on = m !== null && m >= from && m <= to;
      for (const n of [line2, dot]) n.style.display = on ? '' : 'none';
      if (!on) return;
      const is = at(s, m);
      const x = is && is.price ? X(is.price[0]) : X((Math.floor(m / s.step) + 0.5) * s.step);
      line2.setAttribute('d', `M${at2(x)} ${topY}V${endY}`);
      const price = is && (is.price ? is.price[1] : is.candle ? is.candle.close : is.quiet);
      dot.style.display = is ? '' : 'none';
      if (is) { dot.setAttribute('cx', at2(x)); dot.setAttribute('cy', at2(Y(price))); }
    };
    point();
  }
  let point = () => {};
  const pointAt = (moment) => { look.pointed = moment === null ? null : Math.min(moment, all().to - 1); point(); tell(drawn()); };

  // A mouse reads what it is over; a finger what it taps. Either drags the time along, and two fingers go closer.
  const fingers = new Map();
  let drag = null;
  const spread = () => { const [a, b] = [...fingers.values()]; return Math.abs(a - b); };
  plot.onpointerdown = (e) => {
    if (!ready() || e.button) return;
    fingers.set(e.pointerId, e.clientX);
    drag = { x: e.clientX, view: look.view, moved: false, apart: fingers.size === 2 ? spread() : 0 };
  };
  plot.onpointermove = (e) => {
    if (!ready() || !place) return;
    if (!fingers.has(e.pointerId)) { if (e.pointerType !== 'touch') pointAt(momentAt(e.clientX)); return; }
    fingers.set(e.pointerId, e.clientX);
    if (fingers.size === 2) {
      const [a, b] = [...fingers.values()];
      if (drag.apart < 10 || spread() < 10) return;
      drag.moved = true;
      look.view = zoomed(drag.view, momentAt((a + b) / 2), drag.apart / spread(), all(), told.series.step * CLOSEST);
      draw();
    } else if (drag.moved || Math.abs(e.clientX - drag.x) > 4) {
      if (!drag.moved) { drag.moved = true; try { plot.setPointerCapture(e.pointerId); } catch { /* the finger is already up */ } }
      look.view = moved(drag.view, ((drag.x - e.clientX) / place.width) * (drag.view.to - drag.view.from), all());
      draw();
    }
  };
  const up = (e) => {
    if (!fingers.delete(e.pointerId)) return;
    if (e.type === 'pointerup' && drag && !drag.moved && ready()) pointAt(momentAt(e.clientX));
    drag = fingers.size ? { x: [...fingers.values()][0], view: look.view, moved: true, apart: 0 } : null;
  };
  plot.onpointerup = up;
  plot.onpointercancel = up;
  plot.onpointerleave = (e) => { if (e.pointerType !== 'touch' && !fingers.size && ready()) pointAt(null); };
  // With the control key, as everywhere on the web, and as a laptop's two fingers send it: the page itself still scrolls.
  plot.addEventListener('wheel', (e) => {
    if (!e.ctrlKey || !ready()) return;
    e.preventDefault();
    zoom(e.deltaY < 0 ? 0.8 : 1.25, momentAt(e.clientX));
  }, { passive: false });
  plot.onkeydown = (e) => {
    if (!ready() || e.ctrlKey || e.altKey || e.metaKey) return;
    const s = drawn();
    const steps = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
    if (steps) {
      const moment = Math.min(Math.max((look.pointed ?? all().to - 1) + steps * s.step, all().from), all().to - 1);
      const { from, to } = look.view;
      if (moment < from || moment >= to) { look.view = moved(look.view, moment < from ? moment - from : moment - to + s.step, all()); draw(); }
      pointAt(moment);
    } else if (e.key === '+' || e.key === '=') zoom(0.5);
    else if (e.key === '-') zoom(2);
    else return;
    e.preventDefault();
  };
  window.i18n.hint(plot, 'chart.keys_hint');

  let wideNow = 0;
  new ResizeObserver(() => {
    if (plot.clientWidth === wideNow) return;
    wideNow = plot.clientWidth;
    draw();
  }).observe(plot);
  drawChoices();
  ask(false);
  return { box, again: () => ask(true), draw };
}
