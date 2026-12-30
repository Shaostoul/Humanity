// The Roadmap's path as numbers (2026-12-25, docs/design/roadmap-flight.md): which world comes where on it,
// the shape it takes in the room it has, and how it moves. The website's twin of src/gui/pages/roadmap/flight.rs:
// the same sums, held to one set of answers by scripts/tests/fixtures/roadmap-path.json. Nothing here draws.
//
// A classic script in the browser (HosRoadmapFlight), a CommonJS module under Node for the tests.
(function (root) {
  'use strict';

  const PARTS = ['done', 'now', 'next', 'later'];
  /** The least room the path is drawn in, in lines of its words: less, and the page is the list. */
  const LEAST = { x: 15, y: 13 };
  const clamp = (v, a, b) => Math.min(b, Math.max(a, v));

  /** An item's stretch, by its status. What is planned for later and what is only an idea are both Later. */
  function partOf(status) {
    return status === 'done' ? 0 : status === 'building' ? 1 : status === 'next' ? 2 : 3;
  }

  /** Every item of the themes along the path: what is done, the oldest first, then the rest as the file has them. */
  function worlds(map) {
    const shipped = (item) => { const m = /v0\.(\d+)/.exec(item.version || ''); return m ? +m[1] : 0; };
    const all = [];
    (map.themes || []).forEach((t) => (t.items || []).forEach((item) => all.push({ item, theme: t.title, part: partOf(item.status) })));
    return all.sort((a, b) => a.part - b.part || (a.part === 0 ? shipped(a.item) - shipped(b.item) : 0));
  }

  const first = (all, part) => all.findIndex((w) => w.part === part);

  /** The path in a room `w` wide and `h` tall, for words of `body` pixels; null where it has no room. */
  function makePath(w, h, body) {
    if (w < LEAST.x * body || h < LEAST.y * body) return null;
    const cols = clamp(Math.floor(w / (13.5 * body)), 1, 5), cell = w / cols;
    // Alone in its row a world has its name beside it, in half the width.
    const font = clamp(cell / (cols === 1 ? 24 : 14.5), body, 1.6 * body);
    const p = cols === 1 ? down(w, h, font) : toAndFro(w, h, cols, font);
    let far = 0;
    p.far = p.line.map((at, i) => (far += i ? Math.hypot(at[0] - p.line[i - 1][0], at[1] - p.line[i - 1][1]) : 0));
    p.places = p.places.map((i) => p.far[i]);
    p.n = p.cols * p.rows;
    return p;
  }

  /** Rows that turn back at each side, as a road does up a hill. */
  function toAndFro(w, h, cols, font) {
    const rows = clamp(Math.floor(h / (9 * font)), 1, 3), cell = w / cols, pitch = h / rows;
    const radius = Math.min(cell * 0.19, pitch * 0.24), bulge = cell * 0.5 - radius * 0.6;
    const y = (r) => pitch * (r + 0.5) - font * 0.9, x = (c) => cell * (c + 0.5);
    const line = [[x(-1), y(0)]], places = [0];
    for (let r = 0; r < rows; r++) {
      const back = r % 2 === 1, out = back ? -1 : 1;
      for (let n = 0; n < cols; n++) { places.push(line.length); line.push([x(back ? cols - 1 - n : n), y(r)]); }
      const edge = line[line.length - 1];
      if (r + 1 < rows) {
        for (let s = 1; s < 24; s++) { const turn = (s / 24) * Math.PI; line.push([edge[0] + out * bulge * Math.sin(turn), edge[1] + pitch * 0.5 * (1 - Math.cos(turn))]); }
      } else { places.push(line.length); line.push([edge[0] + out * cell, edge[1]]); }
    }
    return { cols, rows, font, radius, step: [cell, pitch], line, places };
  }

  /** One world a row, on a phone: the path swings from side to side, and a world's name stands beside it. */
  function down(w, h, font) {
    const rows = clamp(Math.floor(h / (6.5 * font)), 2, 6), pitch = h / rows;
    const radius = Math.min(w * 0.14, pitch * 0.34), swing = w * 0.5 - radius * 1.7, STEPS = 12;
    const line = [], places = [];
    for (let s = -STEPS; s <= rows * STEPS; s++) {
      const row = s / STEPS;
      if (s % STEPS === 0) places.push(line.length);
      line.push([w / 2 - swing * Math.cos(row * Math.PI), pitch * (row + 0.5)]);
    }
    return { cols: 1, rows, font, radius, step: [w, pitch], line, places };
  }

  /** Where the place `at` is, a fraction between two of them on the path between them, and which way the path goes there:
   *  [x, y, along x, along y]. -1 is off the page before the first, and `n` after the last. */
  function place(p, at) {
    const v = clamp(at + 1, 0, p.places.length - 1.001), i = Math.floor(v);
    const far = p.places[i] + (p.places[i + 1] - p.places[i]) * (v - i);
    let k = p.far.findIndex((f) => f > far);
    k = clamp(k < 0 ? p.line.length : k, 1, p.line.length - 1);
    const a = p.line[k - 1], b = p.line[k], long = Math.max(p.far[k] - p.far[k - 1], 1e-3), t = (far - p.far[k - 1]) / long;
    return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, (b[0] - a[0]) / long, (b[1] - a[1]) / long];
  }

  /** Whether the row under `y` runs to the left. */
  function runsBack(p, y) {
    let best = 0;
    for (let r = 0; r < p.rows; r++) if (Math.abs(place(p, r * p.cols)[1] - y) < Math.abs(place(p, best * p.cols)[1] - y)) best = r;
    return p.cols > 1 && best % 2 === 1;
  }

  /** The last world the first place may hold. */
  const last = (p, len) => Math.max(0, len - p.n);
  /** The first world shown when `world` stands `rows` rows down. */
  const windowAt = (p, world, rows, len) => clamp(world - rows * p.cols, 0, last(p, len));
  /** The window that shows `world`, moved no further than it must be from `now`, and one world to spare on each side. */
  function show(p, now, world, len) {
    const spare = p.n > 2 ? 1 : 0;
    const to = world < now + spare ? world - spare : world + spare >= now + p.n ? world + spare + 1 - p.n : now;
    return clamp(to, 0, last(p, len));
  }

  /** The world straight above or below the place `at` of the window that begins at `from`, or -1. */
  function across(p, from, at, isDown) {
    const row = Math.floor(at / p.cols), mirror = (r) => 2 * p.cols * r - 1 - at;
    if (isDown) return from + mirror(row + 1);
    if (row > 0) return from + mirror(row);
    return Math.max(-1, from + at - (2 * (at % p.cols) + 1));
  }

  const api = { PARTS, LEAST, partOf, worlds, first, makePath, place, runsBack, last, windowAt, show, across };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else root.HosRoadmapFlight = api;
})(typeof window !== 'undefined' ? window : globalThis);
