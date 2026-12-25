// THE MAP OF THE SHIP'S HOMES (2026-12-23): a ring of the ship laid flat, every plot on it free or taken,
// from the whole ring down to one home. The operator: "Let's make every plot assignable." and, of the map
// on the town square's floor, "we could still add an interface to the website (maybe the new floor map
// without players suns?)". The website's twin of src/gui/pages/home_map.rs (the app's Your home page):
// the same sums, held to one set of answers by scripts/tests/fixtures/home-map.json, and the same drawing.
//
// This file is the map alone: where every plot stands, its address, what is free, how it is drawn and
// moved about. What stands round it (the words, the list, the button) is pages/your-home-map.js.
//
// NOBODY IS TOLD WHO LIVES WHERE (docs/design/ship-homes-and-logistics.md, P7 and 10.4): the map knows a
// plot is taken and never by whom, and nothing here could show a name.
//
// THE PLACES. `s` is metres round the floor from Main Street, `x` metres along the ship from the ring's
// glass front. A plot is a row (along) and a column (round); its address is the street it faces and a house
// number, odd on one side of the street and even on the other, counted round from Main Street.
//
// A classic script in the browser (HosHomeMap), a CommonJS module under Node for the tests.
(function (root) {
  'use strict';

  /** What a plot is to the person looking. */
  const SHARED = 0, FREE = 1, TAKEN = 2, MINE = 3, SHUT = 4, PRIZE = 5, NEVER = 6;
  /** What the server's letter says of a home: free, lived in, not ready for anybody yet, kept for a prize, or never given (the hens'). */
  const HOMES = { h: FREE, t: TAKEN, x: SHUT, g: PRIZE, n: NEVER };
  /** The kinds a shared plot can be, by its letter. */
  const KINDS = { c: 'commons', p: 'park', s: 'stair', r: 'ramp', l: 'shaft', a: 'pasture', m: 'meadow' };
  /** The colour token each shared kind is drawn in. */
  const KIND_COLOUR = { c: 'commons', p: 'green', a: 'green', m: 'green', s: 'way', r: 'quiet', l: 'quiet' };
  /** A person's walking pace, metres a second (data/ship/space_program.toml, walk_m_per_s). */
  const WALK_M_S = 1.4;
  /** The map's three stops: the whole ring, the streets round a place, one home. */
  const WHOLE = 0, STREETS = 1, ONE = 2;

  // ── The plan ────────────────────────────────────────────────────────────────

  /**
   * A ring's plan from what the server says of it: rows along, plots round, plots in a block, their
   * metres, one letter a plot (row by row), and the row and column of each town square.
   */
  function makePlan(m) {
    const rows = m.rows, cols = m.cols, per = m.block;
    const pitchX = 2 * m.along_m + m.path_m, pairs = rows / 2, blocks = cols / per;
    const cross = m.cross_m, pitchS = per * m.around_m + cross;
    return {
      ring: m.ring || 0, rows, cols, per, pairs, blocks, along: m.along_m, around: m.around_m, path: m.path_m,
      cross, pitchX, pitchS, margin: m.margin_m || 0, kinds: m.kinds, squares: m.squares, line: m.line_every || 0, hall: m.hall_m, written: m.written || null, fixed: m.fixed === true,
      C: blocks * pitchS, L: 2 * (m.margin_m || 0) + pairs * pitchX + m.path_m, streets: pairs + 1, numbers: cols * 2,
    };
  }

  const rowX = (p, r) => p.margin + p.path + Math.floor(r / 2) * p.pitchX + (r % 2) * p.along;
  const colS = (p, c) => Math.floor(c / p.per) * p.pitchS + p.cross / 2 + (c % p.per) * p.around;
  const streetX = (p, street) => p.margin + (street - 1) * p.pitchX + p.path / 2;
  const index = (p, r, c) => r * p.cols + c;
  const middle = (p, i) => ({ s: colS(p, i % p.cols) + p.around / 2, x: rowX(p, Math.floor(i / p.cols)) + p.along / 2 });

  /** How far out from Main Street a column lies, its two sides taking turns: 0 the first past it, 1 the first before it, 2 the
   *  second past it. A home's name and its number are counted so, as the ship counts them (crates/humanity-ship/src/home_cells.rs),
   *  and stay the same on a ring of any size. */
  const outOf = (p, col) => (col < Math.ceil(p.cols / 2) ? col * 2 : (p.cols - col) * 2 - 1);
  /** The column that lies so far out. */
  const colOf = (p, out) => (out % 2 === 0 ? out / 2 : p.cols - 1 - (out - 1) / 2);

  /** A plot's id on the ship ("r0-32-0": ring, row, how far out), and the plot an id names on this ring, or -1. */
  const idOf = (p, i) => `r${p.ring}-${Math.floor(i / p.cols)}-${outOf(p, i % p.cols)}`;
  function plotOfId(p, id) {
    const m = /^r(\d+)-(\d+)-(\d+)$/.exec(typeof id === 'string' ? id : '');
    return m && +m[1] === p.ring && +m[2] < p.rows && +m[3] < p.cols ? index(p, +m[2], colOf(p, +m[3])) : -1;
  }

  /** The street a plot faces and its number on it. A pair's fore row faces the street before it, its aft row the one after. */
  function address(p, i) {
    const r = Math.floor(i / p.cols), out = outOf(p, i % p.cols);
    return r % 2 === 0 ? { street: r / 2 + 1, number: 2 * out + 1 } : { street: (r + 1) / 2 + 1, number: 2 * out + 2 };
  }

  /** The plot at an address, or -1 when the ring has none there (the first and last street have one side). */
  function plotAt(p, street, number) {
    if (!(Number.isInteger(street) && Number.isInteger(number)) || street < 1 || street > p.streets || number < 1 || number > p.numbers) return -1;
    const r = number % 2 === 1 ? (street - 1) * 2 : (street - 1) * 2 - 1;
    return r < 0 || r >= p.rows ? -1 : index(p, r, colOf(p, (number - 1) >> 1));
  }

  /** The shorter way round from a to b, metres, minus where it is against the count. */
  function round(p, d) {
    const m = ((d % p.C) + p.C) % p.C;
    return m > p.C / 2 ? m - p.C : m;
  }

  /** EVERY HOME'S NUMBER on the ring's list, plot by plot, 0 for one that is no home: the home nearest the middle of the first town
   *  hall is number 1, straight across the floor the shorter way round, to the whole square metre; of two as near, the one first in
   *  the map. All of the ring's homes count, free or not, as the ship counts them (humanity_ship::home_cells::numbered). Or as the
   *  server wrote them down, on a ship that has changed since. */
  function numbered(p) {
    if (p.nth) return p.nth;
    if (p.written) return (p.nth = p.written);
    const far = [];
    for (let i = 0; i < p.kinds.length; i++) {
      if (HOMES[p.kinds[i]] === undefined) continue;
      const m = middle(p, i), a = round(p, m.s - p.hall[0]), b = m.x - p.hall[1];
      far.push([Math.round(a * a + b * b), i]);
    }
    far.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
    p.nth = new Uint32Array(p.kinds.length);
    far.forEach(([, i], n) => { p.nth[i] = n + 1; });
    return p.nth;
  }
  const homeNumber = (p, i) => numbered(p)[i];
  /** The home of that number, or -1 when this ring has none. */
  const homeNumbered = (p, n) => (n > 0 ? numbered(p).indexOf(n) : -1);

  /** The free home whose number is nearest to `n`, the lower of two as near, or -1. */
  function nearestFreeNumber(p, st, n) {
    const nth = numbered(p);
    let best = -1;
    const off = (i) => Math.abs(nth[i] - n);
    for (let i = 0; i < st.length; i++) {
      if (st[i] === FREE && (best < 0 || off(i) < off(best) || (off(i) === off(best) && nth[i] < nth[best]))) best = i;
    }
    return best;
  }

  /** Metres on foot from a plot to the nearest town square: along its street to the cross path the square stands on, then along that. */
  function walkMetres(p, i) {
    const a = address(p, i), m = middle(p, i);
    return Math.min(...p.squares.map(([row, col]) => {
      const sq = middle(p, index(p, row, col)), way = Math.floor((col + (p.per >> 1)) / p.per) * p.pitchS;
      if (a.street === address(p, index(p, row, col)).street) return Math.abs(round(p, m.s - sq.s));
      return Math.abs(round(p, m.s - way)) + Math.abs(streetX(p, a.street) - sq.x) + Math.abs(round(p, sq.s - way));
    }));
  }
  const walkMinutes = (p, i) => Math.max(1, Math.round(walkMetres(p, i) / WALK_M_S / 60));

  // ── What is free ────────────────────────────────────────────────────────────

  /** One state a plot, from its letter; `mine` is the person's own plot or -1. */
  function states(p, mine) {
    const out = new Uint8Array(p.rows * p.cols);
    for (let i = 0; i < out.length; i++) {
      const home = HOMES[p.kinds[i]];
      out[i] = home === undefined ? SHARED : i === mine ? MINE : home;
    }
    return out;
  }
  const count = (st, what) => st.reduce((n, v) => n + (v === what ? 1 : 0), 0);

  /** The next free home on a street after house `number` (`dir` 1) or before it (-1), round and round; -1 with none. */
  function nextFree(p, st, street, number, dir) {
    for (let k = 1; k <= p.numbers; k++) {
      const n = (((number - 1 + dir * k) % p.numbers) + p.numbers) % p.numbers + 1;
      const i = plotAt(p, street, n);
      if (i >= 0 && st[i] === FREE) return i;
    }
    return -1;
  }

  /** The next `n` free homes on a street from house `number` on, itself first when it is free. */
  function freeOnStreet(p, st, street, number, n) {
    const out = [];
    for (let k = 0; k < p.numbers && out.length < n; k++) {
      const i = plotAt(p, street, ((number - 1 + k) % p.numbers) + 1);
      if (i >= 0 && st[i] === FREE) out.push(i);
    }
    return out;
  }

  /** The free home fewest metres from a place on the ring, or -1. */
  function nearestFree(p, st, s, x) {
    let best = -1, near = Infinity;
    for (let i = 0; i < st.length; i++) {
      if (st[i] !== FREE) continue;
      const m = middle(p, i), d = Math.hypot(round(p, m.s - s), m.x - x);
      if (d < near) { near = d; best = i; }
    }
    return best;
  }

  /** The home the map starts at for someone without one: the free one with the shortest walk to a town square, or the nearest of all when none is free. */
  function nearestSquare(p, st) {
    let best = -1, near = Infinity;
    const none = count(st, FREE) === 0;
    for (let i = 0; i < st.length; i++) {
      if (none ? st[i] === SHARED : st[i] !== FREE) continue;
      const d = walkMetres(p, i);
      if (d < near) { near = d; best = i; }
    }
    return best;
  }

  /** The next home from plot `i`, `ds` plots round and `dx` rows along, passing over what is no home; `i` at the ring's end. */
  function step(p, st, i, ds, dx) {
    let r = Math.floor(i / p.cols), c = i % p.cols;
    for (let k = 0; k < p.cols; k++) {
      r += dx; c = (c + ds + p.cols) % p.cols;
      if (r < 0 || r >= p.rows) return i;
      if (st[index(p, r, c)] !== SHARED) return index(p, r, c);
    }
    return i;
  }

  // ── A place for everybody ───────────────────────────────────────────────────

  /**
   * What the page says of a person's place aboard, and what it offers: a home, then a bunk in the barracks,
   * then the emergency transport list for the next mothership (the operator's order and his name for it,
   * 2026-12-23), so there is always a next step. `room` is what the server says: {bunks, bunks_free, waiting,
   * bunk (this person has one), number (theirs on the list, or 0)}, or null on a server with neither; `home`:
   * they have a home here; `free`: how many homes are free; `held`: another is held for them; `closed`: homes are not open yet. The answer is words by key: `says`, `better` (something has come free) and `note`,
   * each a key or null, and `can`, the buttons.
   */
  function offer(room, home, free, held, closed) {
    if (home) return { says: 'you_live', better: held ? 'held_for_you' : null, note: null, can: [] };
    if (held) return { says: 'held_for_you', better: null, note: null, can: [] };
    if (closed) free = 0;
    // While homes are not open that is why there is none, however many are taken.
    const none = (says) => (closed ? 'not_open' : says);
    if (!room) return { says: free > 0 ? 'no_home' : none('none_free'), better: null, note: null, can: [] };
    const bunk = room.bunks_free > 0;
    if (room.bunk) return { says: 'bunk_mine', better: free > 0 ? 'home_free_now' : null, note: free > 0 ? null : 'bunk_note', can: [] };
    const can = free > 0 ? [] : bunk ? ['take_bunk'] : ['join_list'];
    const note = free > 0 ? null : bunk ? 'bunk_note' : 'list_note';
    if (room.number > 0) {
      return { says: 'list_mine', better: free > 0 ? 'home_free_now' : bunk ? 'bunk_free_now' : null, note: note || 'list_note', can: can.filter((c) => c !== 'join_list').concat('leave_list') };
    }
    return { says: free > 0 ? 'no_home' : none(bunk ? 'bunk_offer' : room.bunks > 0 ? 'list_offer' : 'list_offer_no_bunks'), better: null, note, can };
  }

  // ── The view ────────────────────────────────────────────────────────────────

  /** A view of the plan in a box `w` by `h`: the whole ring, turned upright in a narrow box. */
  function makeView(p, w, h) {
    return { w, h, tall: w < h * 1.15, s: 0, x: p.L / 2, z: WHOLE };
  }
  const lerp = (a, b, t) => a + (b - a) * t;
  const smooth = (a, b, v) => { const t = Math.min(1, Math.max(0, (v - a) / (b - a))); return t * t * (3 - 2 * t); };

  /** Pixels a metre round (`s`) and along (`x`) at the view's zoom: the whole ring fills the box, the closer stops are true to scale. */
  function scales(p, v) {
    const round_ = v.tall ? v.h : v.w, along = v.tall ? v.w : v.h, pad = 14;
    const s0 = (round_ - 2 * pad) / p.C, x0 = (along - 2 * pad - (v.tall ? 0 : 18)) / p.L;
    const k1 = Math.min(along / (4 * p.pitchX + p.path), round_ / (1.5 * p.pitchS));
    const k2 = Math.max(k1 * 1.6, Math.min(along / (3.1 * p.along), round_ / (1.6 * p.around)));
    const z = Math.min(ONE, Math.max(WHOLE, v.z)), geo = (a, b, t) => a * Math.pow(b / a, t);
    return z <= 1 ? { s: geo(s0, k1, z), x: geo(x0, k1, z) } : { s: geo(k1, k2, z - 1), x: geo(k1, k2, z - 1) };
  }

  /** Where a place on the ring is in the box. */
  function toBox(p, v, k, s, x) {
    const a = round(p, s - v.s) * k.s, b = (x - v.x) * k.x, low = v.tall ? 0 : 9 * (1 - Math.min(1, v.z));
    return v.tall ? [v.w / 2 + b, v.h / 2 + a] : [v.w / 2 + a, v.h / 2 + b + low];
  }
  /** The place on the ring at a point of the box. */
  function toRing(p, v, px, py) {
    const k = scales(p, v), low = v.tall ? 0 : 9 * (1 - Math.min(1, v.z));
    const a = v.tall ? py - v.h / 2 : px - v.w / 2, b = v.tall ? px - v.w / 2 : py - v.h / 2 - low;
    return { s: (((v.s + a / k.s) % p.C) + p.C) % p.C, x: v.x + b / k.x };
  }
  /** The plot at a point of the box, or -1 (a street, or past the ring's ends). */
  function plotUnder(p, v, px, py) {
    const at = toRing(p, v, px, py);
    const d = at.x - p.margin - p.path, pair = Math.floor(d / p.pitchX), in_ = d - pair * p.pitchX;
    if (pair < 0 || pair >= p.pairs || in_ >= 2 * p.along) return -1;
    const b = Math.floor(at.s / p.pitchS), t = at.s - b * p.pitchS - p.cross / 2;
    if (t < 0 || t >= p.per * p.around) return -1;
    return index(p, pair * 2 + (in_ >= p.along ? 1 : 0), b * p.per + Math.floor(t / p.around));
  }
  /** Keep the view on the ring: never past its ends, and the whole ring always with Main Street in the middle. */
  function settle(p, v) {
    const k = scales(p, v), half = (v.tall ? v.w : v.h) / 2 / k.x;
    v.z = Math.min(ONE, Math.max(WHOLE, v.z));
    v.x = half * 2 >= p.L ? p.L / 2 : Math.min(p.L - half + 10, Math.max(half - 10, v.x));
    v.s = v.z <= 0.001 ? 0 : ((v.s % p.C) + p.C) % p.C;
    return v;
  }

  // ── The drawing ─────────────────────────────────────────────────────────────

  /** One number from two, 0 to 1: the clouds' grain (the app's home_map.rs `grain` is the same sum). */
  function grain(x, y) {
    let h = (Math.imul(x, 374761393) + Math.imul(y, 668265263)) | 0;
    h = Math.imul(h ^ (h >>> 13), 1274126177);
    return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
  }
  function noise(x, y) {
    const i = Math.floor(x), j = Math.floor(y), u = x - i, w = y - j, a = u * u * (3 - 2 * u), b = w * w * (3 - 2 * w);
    return lerp(lerp(grain(i, j), grain(i + 1, j), a), lerp(grain(i, j + 1), grain(i + 1, j + 1), a), b);
  }
  /** Cloud on cloud, each half the size of the last. */
  function cloud(x, y) {
    let v = 0, a = 0.5;
    for (let n = 0; n < 5; n++) { v += a * noise(x, y); x = x * 2.03 + 17.1; y = y * 2.03 + 9.2; a *= 0.5; }
    return v;
  }
  /** How much of the two cloud colours lies at a point of the box, each 0 to 1. */
  function clouds(v, k, px, py) {
    const m = Math.max(v.w, v.h), a = v.s * k.s * 0.25 / m, b = v.x * k.x * 0.25 / m;
    const x = px / m * 5.4 + (v.tall ? b : a), y = py / m * 5.4 + (v.tall ? a : b);
    const bend = cloud(x * 0.7 + 3.1, y * 0.7 + 1.7), n = cloud(x + 2.6 * bend, y + 1.9 * bend + 4.0);
    return [smooth(0.34, 0.72, n), smooth(0.42, 0.76, cloud(x * 1.3 + 8.0, y * 1.3 - 2.6 * bend))];
  }

  /** The house, its glasshouse, beds and trees on a plot, metres from the plot's own street and its first side. */
  function houseParts(r, c) {
    const h = (Math.imul(r, 7919) + Math.imul(c, 104729) + 13) >>> 0, v = h % 5;
    const wide = [13, 12, 16, 11, 14][v], deep = [10, 12, 9, 14, 11][v], back = [6, 5, 7, 5, 6][v], at = [23, 37, 20, 34, 21][v];
    const beds = [], trees = [];
    for (let i = 0; i < 5; i++) beds.push([23 + i * 1.9, 5 + (v * 3) % 9, 1.0, 20 + (h >>> 4) % 8]);
    for (let i = 0; i < 6; i++) trees.push([22 + ((h >>> (i + 2)) % 9), 34 + ((h >>> (i * 2 + 1)) % 17), 1.5 + ((h >>> i) % 3) * 0.35]);
    return { house: [back, at, deep, wide], glass: [back + 1, at > 28 ? at - 11 : at + wide + 1.5, 8, 9.5], beds, trees };
  }

  /**
   * Draw the map. `g` a 2D context of a canvas `v.w` by `v.h` in CSS pixels (scaled by the caller), `look`
   * the theme's colours, `say` the words on it: {main, square, mine, front, street(n), kind(letter)}; `mark`: {mine, chosen, under}.
   */
  function draw(g, p, st, v, look, say, mark) {
    const k = scales(p, v), cell = Math.min(p.around * k.s, p.along * k.x);
    g.save();
    g.beginPath(); g.rect(0, 0, v.w, v.h); g.clip();
    g.fillStyle = look.space; g.fillRect(0, 0, v.w, v.h);
    paintClouds(g, v, k, look);
    const plots = smooth(9, 15, cell), dots = 1 - plots;
    const ends = v.tall ? v.w : v.h, x0 = v.x - ends / k.x / 2 - 60, x1 = v.x + ends / k.x / 2 + 60;
    const span = (v.tall ? v.h : v.w) / k.s / 2 + 60;
    paintLines(g, p, v, k, look, dots);
    // Every plot in the box.
    const seen = [];
    for (let r = 0; r < p.rows; r++) {
      const x = rowX(p, r) + p.along / 2;
      if (x < x0 || x > x1) continue;
      for (let c = 0; c < p.cols; c++) {
        const s = colS(p, c) + p.around / 2, d = round(p, s - v.s);
        if (d < -span || d > span) continue;
        const [bx, by] = toBox(p, v, k, s, x);
        seen.push([index(p, r, c), r, c, bx, by]);
      }
    }
    if (dots > 0.01) paintDots(g, p, st, k, look, seen, dots);
    if (plots > 0.01) paintPlots(g, p, st, v, k, look, say, seen, plots, cell);
    paintNames(g, p, v, k, look, say, cell, dots);
    paintMarks(g, p, v, k, look, say, mark, cell);
    g.restore();
  }

  function paintClouds(g, v, k, look) {
    const doc = root.document;
    if (!doc) return;
    const w = 96, h = Math.max(8, Math.round(96 * v.h / v.w)), c = doc.createElement('canvas');
    c.width = w; c.height = h;
    const q = c.getContext('2d'), img = q.createImageData(w, h), a = look.cloudA, b = look.cloudB;
    for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) {
      const [m, n] = clouds(v, k, (i + 0.5) / w * v.w, (j + 0.5) / h * v.h), o = (j * w + i) * 4;
      const t = Math.min(0.62, 0.52 * m + 0.30 * n), f = m + n > 0 ? n / (m + n) : 0;
      img.data[o] = lerp(a[0], b[0], f); img.data[o + 1] = lerp(a[1], b[1], f); img.data[o + 2] = lerp(a[2], b[2], f); img.data[o + 3] = 255 * t;
    }
    q.putImageData(img, 0, 0);
    g.imageSmoothingEnabled = true; g.imageSmoothingQuality = 'high';
    g.drawImage(c, 0, 0, v.w, v.h);
  }

  /** Main Street and the tram's other lines, along the whole ring. */
  function paintLines(g, p, v, k, look, dots) {
    const lines = p.line ? Math.floor(p.blocks / p.line) : 1;
    for (let l = 0; l < lines; l++) {
      const s = l * p.line * p.pitchS, d = round(p, s - v.s) * k.s, main = l === 0;
      if (Math.abs(d) > (v.tall ? v.h : v.w) / 2 + 10) continue;
      const a = toBox(p, v, k, s, 0), b = toBox(p, v, k, s, p.L);
      g.strokeStyle = look.line; g.globalAlpha = main ? 0.9 : 0.4 + 0.2 * (1 - dots);
      g.lineWidth = Math.max(main ? 2 : 1, (main ? 3 : 1.4) * k.s);
      g.beginPath(); g.moveTo(a[0], a[1]); g.lineTo(b[0], b[1]); g.stroke();
    }
    g.globalAlpha = 1;
  }

  /** Far off: a point of light a plot. A taken one is larger and square, so it reads without its colour. */
  function paintDots(g, p, st, k, look, seen, dots) {
    const w = p.around * k.s, h = p.along * k.x, m = Math.min(w, h), r = Math.max(0.6, 0.24 * m), q = Math.max(1.1, 0.34 * m);
    const sets = { dim: [], free: [], bright: [], taken: [], prize: [], shut: [], green: [], commons: [], way: [], quiet: [] };
    for (const [i, row, col, x, y] of seen) {
      const s = st[i];
      // Free homes shine like stars do, not all alike.
      if (s === FREE) { const b = grain(row, col); sets[b < 0.45 ? 'dim' : b < 0.85 ? 'free' : 'bright'].push(x, y); }
      else if (s === TAKEN || s === NEVER) sets.taken.push(x, y);
      else if (s === PRIZE) sets.prize.push(x, y);
      else if (s === SHUT) sets.shut.push(x, y);
      else if (s === SHARED) sets[KIND_COLOUR[p.kinds[i]] || 'quiet'].push(x, y);
    }
    const lay = (list, colour, alpha, size, square) => {
      g.fillStyle = colour; g.globalAlpha = alpha * dots; g.beginPath();
      for (let n = 0; n < list.length; n += 2) {
        if (square || size < 1.2) g.rect(list[n] - size, list[n + 1] - size, size * 2, size * 2);
        else { g.moveTo(list[n] + size, list[n + 1]); g.arc(list[n], list[n + 1], size, 0, Math.PI * 2); }
      }
      g.fill();
    };
    lay(sets.shut, look.quiet, 0.35, r * 0.7);
    lay(sets.quiet, look.quiet, 0.55, r);
    lay(sets.green, look.green, 0.8, q);
    lay(sets.commons, look.commons, 0.85, q);
    lay(sets.way, look.way, 0.85, q);
    lay(sets.dim, look.free, 0.42, r * 0.95); lay(sets.free, look.free, 0.72, r);
    lay(sets.bright, look.free, 0.20, r * 2.2); lay(sets.bright, look.free, 1, r * 1.12);
    lay(sets.taken, look.taken, 0.22, q * 1.7); lay(sets.taken, look.taken, 1, q, true);
    // Not to be had either, and nobody there: the same colour, standing on its corner.
    const d = q * Math.SQRT2;
    g.fillStyle = look.taken; g.globalAlpha = dots; g.beginPath();
    for (let n = 0; n < sets.prize.length; n += 2) {
      const x = sets.prize[n], y = sets.prize[n + 1];
      g.moveTo(x, y - d); g.lineTo(x + d, y); g.lineTo(x, y + d); g.lineTo(x - d, y); g.closePath();
    }
    g.fill();
    g.globalAlpha = 1;
  }

  /** Near: each plot with its fence, its house and garden, and its number. */
  function paintPlots(g, p, st, v, k, look, say, seen, plots, cell) {
    const homes = smooth(20, 34, cell), numbers = smooth(24, 36, cell), names = smooth(30, 44, cell), named = [];
    const box = (s, x, ds, dx) => {
      const a = toBox(p, v, k, s, x), w = ds * k.s, h = dx * k.x;
      return v.tall ? [a[0], a[1], h, w] : [a[0], a[1], w, h];
    };
    for (const [i, r, c] of seen) {
      const s = st[i] === NEVER ? TAKEN : st[i], shared = s === SHARED, kind = p.kinds[i];
      const colour = shared ? look[KIND_COLOUR[kind] || 'quiet'] : s === FREE ? look.free : s === TAKEN || s === PRIZE ? look.taken : s === MINE ? look.mine : look.quiet;
      const s0 = colS(p, c), x1 = rowX(p, r), edge = [s0 + 0.9, x1 + 0.9, p.around - 1.8, p.along - 1.8];
      const [bx, by, bw, bh] = box(edge[0], edge[1], edge[2], edge[3]);
      if (shared && names > 0.01 && !p.squares.some(([row, col]) => i === index(p, row, col))) named.push([say.kind(kind), bx + bw / 2, by + bh / 2, colour]);
      const fill = shared ? 0.18 : s === FREE || s === PRIZE ? 0.05 : s === TAKEN ? 0.20 : s === MINE ? 0.30 : 0.02;
      const line = shared ? 0.55 : s === FREE ? 0.55 : s === TAKEN || s === PRIZE ? 0.8 : s === MINE ? 1 : 0.22;
      const round_ = Math.min(6, 0.08 * cell);
      g.beginPath(); g.roundRect(bx, by, bw, bh, round_);
      g.fillStyle = colour; g.globalAlpha = fill * plots; g.fill();
      g.strokeStyle = colour; g.globalAlpha = line * plots; g.lineWidth = s === MINE ? 2.5 : 1.2; g.stroke();
      if (homes < 0.01) continue;
      // Metres from the plot's own street: the aft row's is on its far side.
      const X = (d, deep) => (r % 2 === 1 ? x1 + p.along - d - deep : x1 + d);
      if (kind === 'p' || kind === 'a' || kind === 'm') { paintTrees(g, look, p, v, k, r, c, s0, x1, homes); continue; }
      if (shared) continue;
      const parts = houseParts(r, c), dim = s === SHUT ? 0.35 : 1, on = homes * dim;
      const rect = (q, a, f) => { const [ax, ay, aw, ah] = box(s0 + q[1], X(q[0], q[2]), q[3], q[2]); g.globalAlpha = a; if (f) g.fillRect(ax, ay, aw, ah); else g.strokeRect(ax, ay, aw, ah); };
      g.fillStyle = colour; g.strokeStyle = colour; g.lineWidth = 1.2;
      rect(parts.house, (s === FREE || s === PRIZE ? 0.22 : 0.65) * on, true); rect(parts.house, 0.9 * on, false);
      g.lineWidth = 0.8; rect(parts.glass, 0.6 * on, false);
      g.fillStyle = look.green;
      for (const b of parts.beds) rect(b, 0.45 * on, true);
      g.globalAlpha = 0.5 * on; g.beginPath();
      for (const t of parts.trees) { const a = toBox(p, v, k, s0 + t[1], X(t[0], 0)), rad = t[2] * k.s; g.moveTo(a[0] + rad, a[1]); g.arc(a[0], a[1], rad, 0, Math.PI * 2); }
      g.fill();
      if (numbers > 0.01) {
        const a = toBox(p, v, k, s0 + 8.5, X(8.5, 0)), size = Math.min(26, Math.max(9, 0.2 * cell));
        g.globalAlpha = numbers * (s === SHUT ? 0.4 : 1); g.fillStyle = s === FREE || s === SHUT ? look.label : colour;
        g.font = '600 ' + size.toFixed(1) + 'px ' + look.font; g.textAlign = 'center'; g.textBaseline = 'middle';
        g.fillText(String(address(p, i).number), a[0], a[1]);
      }
    }
    g.globalAlpha = names * plots; g.textAlign = 'center';
    for (const n of named) label(g, look, n[0], n[1], n[2], Math.min(17, Math.max(10, 0.17 * cell)), n[3], v.tall);
    g.globalAlpha = 1;
  }

  function paintTrees(g, look, p, v, k, r, c, s0, x1, on) {
    const h = (Math.imul(r, 7919) + Math.imul(c, 104729) + 13) >>> 0;
    g.fillStyle = look.green; g.globalAlpha = 0.55 * on; g.beginPath();
    for (let i = 0; i < 14; i++) {
      const a = toBox(p, v, k, s0 + 5 + ((h >>> (i % 7)) * 5 + i * 17) % 45, x1 + 4 + ((h >>> (i % 9)) * 7 + i * 11) % 26), rad = 1.9 * k.s;
      g.moveTo(a[0] + rad, a[1]); g.arc(a[0], a[1], rad, 0, Math.PI * 2);
    }
    g.fill();
  }

  /** Words over the drawing, in the dark ring that keeps them readable on anything. */
  function label(g, look, words, x, y, size, colour, turn) {
    g.save(); g.translate(x, y); if (turn) g.rotate(-Math.PI / 2);
    g.font = '600 ' + size + 'px ' + look.font; g.textBaseline = 'middle'; g.lineJoin = 'round';
    g.strokeStyle = look.halo; g.lineWidth = 4; g.strokeText(words, 0, 0);
    g.fillStyle = colour; g.fillText(words, 0, 0); g.restore();
  }

  function paintNames(g, p, v, k, look, say, cell, dots) {
    const near = 1 - dots;
    g.textAlign = 'center';
    // Main Street, at the top of the box where it crosses it; upright, over its right-hand end.
    const m = toBox(p, v, k, 0, v.x), at = v.tall ? m[1] : m[0], end = v.tall ? v.h : v.w;
    if (at > 30 && at < end - 30) {
      if (v.tall) g.textAlign = 'right';
      label(g, look, say.main, v.tall ? v.w - 10 : at, v.tall ? at - 11 : 11, 13, look.line, false);
      g.textAlign = 'center';
    }
    // Far off: which end is the ship's glass front, and every ninth street down the side.
    if (dots > 0.2) {
      g.globalAlpha = dots; g.textAlign = v.tall ? 'center' : 'left';
      // A town square that stands at the box's edge leaves no room there for its street's name.
      const squares = p.squares.map(([row, col]) => { const m = middle(p, index(p, row, col)); return toBox(p, v, k, m.s, m.x); });
      const full = (x, y) => squares.some((q) => Math.abs(q[0] - x) < 40 && Math.abs(q[1] - y) < 12);
      for (let n = 1; n <= p.streets; n += 9) {
        const q = toBox(p, v, k, 0, streetX(p, n)), words = n === 1 ? say.front : say.street(n);
        if (v.tall ? full(q[0], 8) : full(31, q[1])) continue;
        if (v.tall) label(g, look, n === 1 ? words : String(n), Math.max(4, q[0]), n === 1 ? v.h / 2 : 8, 11, look.line, n === 1);
        else label(g, look, words, 6, q[1] + (n === 1 ? -7 : 0), 11, look.line, false);
      }
      g.textAlign = 'center';
    }
    // The streets' names, along each street.
    if (near < 0.2) return;
    g.globalAlpha = near;
    for (let n = 1; n <= p.streets; n++) {
      const pos = toBox(p, v, k, v.s, streetX(p, n)), y = v.tall ? pos[0] : pos[1], size = Math.min(15, Math.max(10, 5.2 * k.x));
      if (y < 8 || y > (v.tall ? v.w : v.h) - 8) continue;
      // Once a block, in the middle of it, so the name goes with the street and not with the box.
      for (let b = 0; b < p.blocks; b++) {
        const d = round(p, (b + 0.5) * p.pitchS - v.s) * k.s;
        if (Math.abs(d) > (v.tall ? v.h : v.w) / 2) continue;
        label(g, look, say.street(n), v.tall ? y : v.w / 2 + d, v.tall ? v.h / 2 + d : y, size, look.line, v.tall);
      }
    }
    g.globalAlpha = 1;
  }

  /** Which way a place out of the box is: an arrow at the box's edge with its name, close up. */
  function pointTo(g, v, look, words, to, colour, beside) {
    const pad = 14, x = Math.min(v.w - pad, Math.max(pad, to[0]));
    let y = Math.min(v.h - pad, Math.max(pad, to[1]));
    if (Math.abs(x - to[0]) + Math.abs(y - to[1]) < pad) return null;
    // Two places the same way off: the second name goes under the first (over it, at the bottom).
    if (beside && Math.abs(beside[1] - y) < 22 && Math.abs(beside[0] - x) < 170) y = beside[1] + (beside[1] < v.h / 2 ? 22 : -22);
    const turn = Math.atan2(to[1] - v.h / 2, to[0] - v.w / 2), left = x < v.w * 0.3, right = x > v.w * 0.7;
    g.save(); g.translate(x, y); g.rotate(turn);
    g.beginPath(); g.moveTo(12, 0); g.lineTo(-7, -5.5); g.lineTo(-7, 5.5); g.closePath();
    g.lineJoin = 'round'; g.lineWidth = 4; g.strokeStyle = look.halo; g.stroke(); g.fillStyle = colour; g.fill(); g.restore();
    g.textAlign = left ? 'left' : right ? 'right' : 'center';
    label(g, look, words, x + (left ? 14 : right ? -14 : 0), left || right ? y : y + (y < v.h / 2 ? 18 : -18), 13, colour, false);
    return [x, y];
  }

  function paintMarks(g, p, v, k, look, say, mark, cell) {
    const ring = (i, colour, wide, grow) => {
      const m = middle(p, i), a = toBox(p, v, k, m.s, m.x);
      const w = (v.tall ? p.along * k.x : p.around * k.s) / 2 + grow, h = (v.tall ? p.around * k.s : p.along * k.x) / 2 + grow;
      g.strokeStyle = colour; g.lineWidth = wide; g.beginPath(); g.roundRect(a[0] - w, a[1] - h, w * 2, h * 2, Math.min(8, w)); g.stroke();
      return a;
    };
    // The one nearest the middle of the box comes first: it is always named, and the one an arrow points to.
    const squares = p.squares.map(([row, col]) => { const m = middle(p, index(p, row, col)); return { s: m.s, x: m.x, at: toBox(p, v, k, m.s, m.x) }; });
    const off = (q) => Math.hypot(q.at[0] - v.w / 2, q.at[1] - v.h / 2);
    squares.sort((a, b) => off(a) - off(b));
    const roomy = p.C * k.s / squares.length > (v.tall ? 60 : 100);
    squares.forEach((sq, n) => {
      const q = sq.at;
      if (cell >= 20) { g.textAlign = 'center'; label(g, look, say.square, q[0], q[1], Math.min(18, Math.max(11, 0.16 * cell)), look.label, v.tall); return; }
      g.fillStyle = look.line; g.save(); g.translate(q[0], q[1]); g.rotate(Math.PI / 4); g.fillRect(-4.5, -4.5, 9, 9); g.restore();
      if (n > 0 && !roomy) return;
      // Its name over it or under it, on the side away from the person's own home, and inside the box.
      const home = mark.mine < 0 ? null : middle(p, mark.mine);
      const under = !home || (v.tall ? round(p, home.s - sq.s) : home.x - sq.x) < 0;
      g.textAlign = 'center';
      label(g, look, say.square, Math.min(v.w - 46, Math.max(46, q[0])), q[1] + (under ? 17 : -17), 13, look.label, false);
    });
    if (mark.mine >= 0) {
      const m = middle(p, mark.mine), a = toBox(p, v, k, m.s, m.x), far = 1 - smooth(9, 15, cell);
      if (far > 0.01) {
        const glow = g.createRadialGradient(a[0], a[1], 0, a[0], a[1], 26);
        glow.addColorStop(0, look.mine); glow.addColorStop(1, 'transparent');
        g.globalAlpha = 0.75 * far; g.fillStyle = glow; g.fillRect(a[0] - 26, a[1] - 26, 52, 52);
        g.globalAlpha = far; g.fillStyle = look.label; g.beginPath(); g.arc(a[0], a[1], 3.2, 0, Math.PI * 2); g.fill();
        g.strokeStyle = look.mine; g.lineWidth = 2; g.beginPath(); g.arc(a[0], a[1], 9, 0, Math.PI * 2); g.stroke();
        const left = a[0] > v.w * 0.7; g.textAlign = left ? 'right' : 'left';
        label(g, look, say.mine, a[0] + (left ? -15 : 15), a[1], 13, look.mine, false);
        g.globalAlpha = 1;
      }
    }
    if (cell >= 20) {
      const first = pointTo(g, v, look, say.square, squares[0].at, look.label);
      if (mark.mine >= 0) { const m = middle(p, mark.mine); pointTo(g, v, look, say.mine, toBox(p, v, k, m.s, m.x), look.mine, first); }
    }
    if (mark.under >= 0 && mark.under !== mark.chosen && cell > 9) ring(mark.under, look.label, 1.5, 0);
    if (mark.chosen >= 0) {
      ring(mark.chosen, look.label, 2.5, cell < 9 ? 5 : 1);
    }
  }

  const api = {
    SHARED, FREE, TAKEN, MINE, SHUT, PRIZE, NEVER, WHOLE, STREETS, ONE, KINDS, WALK_M_S,
    makePlan, address, plotAt, homeNumber, homeNumbered, nearestFreeNumber, idOf, plotOfId, middle, round, walkMetres, walkMinutes, states, count, nextFree, freeOnStreet, nearestFree, nearestSquare, step, offer,
    makeView, scales, toBox, toRing, plotUnder, settle, houseParts, grain, cloud, draw,
  };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else root.HosHomeMap = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
