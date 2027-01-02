// named-lines.js: a few lines of readings that each count, one for a month say (2027-01-01, the Money part's
// income month by month: docs/design/money-page.md, "Month by month").
//
// The twin of src/gui/widgets/named_lines.rs, whose comments hold the why: each line has a mark of its own shape
// and its name at its right end, a month with no reading breaks the line, and pointing at the graph (or touching
// it) marks the nearest reading and says every line's value there. Change the two together. The colours are the
// theme's eight (--chart-1 to --chart-8), the styles are in /shared/money-view.css.
//
//   namedLines({ label, lines: [{ name, values }], valueWords, under, told })
//
// `values` are numbers, 0 or more, or null where there is no reading, as many in every line and two or more;
// `valueWords(value)` says a value of the scale, `under(n)` what stands under a reading, `told(n)` all it says
// when reading `n` is pointed at. Words go in as text, never as markup.

const SVG = 'http://www.w3.org/2000/svg';

/** The top of the scale: the next round number, whose half is round too. */
export function roundTop(highest) {
  if (!Number.isFinite(highest) || highest <= 0) return 1;
  const ten = 10 ** Math.floor(Math.log10(highest));
  return ([1, 2, 3, 4, 5, 6, 8].find((n) => n * ten >= highest * (1 - 1e-9)) || 10) * ten;
}

/** How many readings from one with words under it to the next, when `apart` of them fit: parts of a year. */
export const stepUnder = (fit) => [1, 2, 3, 4, 6, 12, 24, 60, 120].find((n) => n >= fit) || 600;

/** Where each name stands so that none is closer than `gap` to another, between `top` and `bottom`, each as
 * near to the place it asks for as its neighbours let it. */
export function apart(wanted, gap, top, bottom) {
  const order = wanted.map((_, n) => n).sort((a, b) => wanted[a] - wanted[b]);
  const out = [...wanted];
  let least = top;
  for (const n of order) { out[n] = Math.max(out[n], least); least = out[n] + gap; }
  let most = bottom;
  for (const n of order.reverse()) { out[n] = Math.min(out[n], most); most = out[n] - gap; }
  return out;
}

/** The readings one after another without a gap: `[[place, value]]` for each run. */
export function runs(values) {
  const out = [[]];
  values.forEach((v, n) => {
    if (v !== null) out[out.length - 1].push([n, v]);
    else if (out[out.length - 1].length) out.push([]);
  });
  return out.filter((run) => run.length);
}

const svg = (tag, cls, at) => {
  const n = document.createElementNS(SVG, tag);
  if (cls) n.setAttribute('class', cls);
  for (const [k, v] of Object.entries(at || {})) n.setAttribute(k, typeof v === 'number' ? String(Math.round(v * 100) / 100) : v);
  return n;
};

/** The corners of a line's mark, none for a round one; the sixth to the eighth are the first ones again, hollow. */
const CORNERS = [null, 'square', 'up', 'diamond', 'down', null, 'square', 'diamond'];
const SHAPES = {
  square: [[-0.88, -0.88], [0.88, -0.88], [0.88, 0.88], [-0.88, 0.88]],
  up: [[0, -1.15], [1.1, 0.8], [-1.1, 0.8]],
  diamond: [[0, -1.25], [1.25, 0], [0, 1.25], [-1.25, 0]],
  down: [[0, 1.15], [-1.1, -0.8], [1.1, -0.8]],
};
function mark(x, y, r, line) {
  const shape = SHAPES[CORNERS[line % 8]];
  const one = (size, cls) => (shape
    ? svg('polygon', cls, { points: shape.map(([a, b]) => `${(x + a * size).toFixed(2)},${(y + b * size).toFixed(2)}`).join(' ') })
    : svg('circle', cls, { cx: x, cy: y, r: size }));
  const g = svg('g', `named-line l${line % 8 + 1}`);
  g.append(one(r + 1.5, 'rim'), one(r, 'mark'));
  if (line % 8 >= 5) g.append(one(r * 0.5, 'rim'));
  return g;
}

/** The graph, which draws itself as wide as there is room, again whenever that changes. `box.fit()` draws it
 *  at once, for a page that was just put together: what stands below it does not jump then. */
export function namedLines(g) {
  const box = document.createElement('div');
  box.className = 'named-lines';
  box.setAttribute('role', 'img');
  box.setAttribute('aria-label', g.label);
  let wide = 0;
  box.fit = () => {
    if (!box.clientWidth || box.clientWidth === wide) return;
    wide = box.clientWidth;
    draw(box, g, wide);
  };
  new ResizeObserver(box.fit).observe(box);
  return box;
}

function draw(box, g, full) {
  const readings = Math.max(...g.lines.map((l) => l.values.length));
  const style = getComputedStyle(box);
  const pen = document.createElement('canvas').getContext('2d');
  pen.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
  const width = (words) => pen.measureText(words).width;
  const size = parseFloat(style.fontSize);
  const rowH = size * 1.35;
  const space = size * 0.5;
  const r = Math.max(4, size * 0.34);

  // The values at the left, the names at the right, never more than a third of it, the plot between them.
  const top = roundTop(Math.max(0, ...g.lines.flatMap((l) => l.values.map((v) => v || 0))));
  const scale = [top, top / 2, 0].map((v) => [v, g.valueWords(v)]);
  const axisW = Math.max(...scale.map(([, words]) => width(words))) + space;
  const namesW = Math.min(Math.ceil(Math.max(...g.lines.map((l) => width(l.name)))), full * 0.3);
  const lead = space * 2 + r * 2;
  const height = Math.max(rowH * 1.1 * g.lines.length, 198);
  const plot = { x0: axisW, x1: full - namesW - lead - r - space, y0: rowH / 2, y1: rowH / 2 + height };
  const left = plot.x0 + r * 2;
  const step = (plot.x1 - r * 2 - left) / (readings - 1);
  const X = (n) => left + step * n;
  const Y = (v) => plot.y1 - (v / top) * height;
  const all = plot.y1 + space + rowH;
  const out = svg('svg', '', { width: full, height: all, viewBox: `0 0 ${full} ${all}`, 'aria-hidden': 'true' });
  const text = (words, cls, x, y) => { const n = svg('text', cls, { x, y }); n.textContent = words; out.append(n); };

  out.append(svg('rect', 'plot', { x: plot.x0, y: plot.y0, width: plot.x1 - plot.x0, height, rx: 4 }));
  for (const [v, words] of scale) {
    out.append(svg('line', 'across', { x1: plot.x0, x2: plot.x1, y1: Y(v), y2: Y(v) }));
    text(words, 'scale', plot.x0 - space / 2, Y(v));
  }
  // The words under it, from the newest back, as close as they fit.
  const unders = Array.from({ length: readings }, (_, n) => g.under(n));
  const apartX = stepUnder((Math.max(...unders.map(width)) + space * 2) / step);
  for (let n = readings - 1; n >= 0; n -= apartX) text(unders[n], 'under', Math.max(X(n), width(unders[n]) / 2), plot.y1 + space + rowH / 2);

  // The lines, broken where there is no reading, then the marks over all of them.
  const every = Math.max(1, Math.ceil(r * 2.6 / step));
  const marks = [];
  g.lines.forEach((line, l) => {
    for (const run of runs(line.values)) {
      if (run.length > 1) out.append(svg('polyline', `named-line l${l % 8 + 1} line`, { points: run.map(([n, v]) => `${X(n).toFixed(2)},${Y(v).toFixed(2)}`).join(' ') }));
      const end = run[run.length - 1][0];
      for (const [n, v] of run) if ((end - n) % every === 0) marks.push(mark(X(n), Y(v), r, l));
    }
  });
  out.append(...marks);

  // Each line's name at its end, a thin line leading to it.
  const ends = g.lines.map((line, l) => [l, line.values.findLastIndex((v) => v !== null)]).filter(([, n]) => n >= 0);
  const places = apart(ends.map(([l, n]) => Y(g.lines[l].values[n])), rowH * 1.05, plot.y0, plot.y1);
  ends.forEach(([l, n], k) => {
    const at = plot.x1 + lead;
    out.append(svg('line', 'lead', { x1: X(n) + r * 1.6, y1: Y(g.lines[l].values[n]), x2: at - r * 1.6, y2: places[k] }), mark(at, places[k], r, l));
    text(cut(g.lines[l].name, namesW + 1, width), 'name', at + r + space / 2, places[k]);
  });

  const line = svg('line', 'pointed', { y1: plot.y0, y2: plot.y1, x1: 0, x2: 0 });
  const here = svg('g');
  out.append(line, here);
  const told = document.createElement('div');
  told.className = 'named-lines-told';
  told.hidden = true;
  line.style.display = 'none';
  const hide = () => { told.hidden = true; line.style.display = 'none'; here.replaceChildren(); };
  const point = (e) => {
    const x = e.clientX - box.getBoundingClientRect().left;
    if (x > plot.x1 + r) { hide(); return; }
    const n = Math.min(readings - 1, Math.max(0, Math.round((x - left) / step)));
    line.style.display = '';
    line.setAttribute('x1', X(n));
    line.setAttribute('x2', X(n));
    here.replaceChildren(...g.lines.flatMap((l, k) => (l.values[n] === null ? [] : [mark(X(n), Y(l.values[n]), r * 1.25, k)])));
    told.textContent = g.told(n);
    told.hidden = false;
    // Beside the reading, on the side with more room, and never past the graph's own edge.
    const w = told.offsetWidth;
    const want = X(n) > full / 2 ? X(n) - w - space * 2 : X(n) + space * 2;
    told.style.left = `${Math.min(Math.max(0, want), Math.max(0, full - w))}px`;
  };
  box.onpointermove = point;
  box.onpointerdown = point;
  box.onpointerleave = (e) => { if (e.pointerType !== 'touch') hide(); };
  box.replaceChildren(out, told);
}

/** `words` cut with "…" where they would be wider than `room`. */
function cut(words, room, width) {
  if (width(words) <= room) return words;
  const letters = [...words];
  while (letters.length > 1 && width(letters.join('') + '…') > room) letters.pop();
  return letters.join('').trimEnd() + '…';
}
