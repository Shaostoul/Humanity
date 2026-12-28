#!/usr/bin/env node
'use strict';
/**
 * Make the pieces of moving water the game plays back: splashes, a landing jet, a jet that breaks up
 * (docs/design/water-effects.md). Each is worked out once in full by scripts/water/solver.js, which takes minutes to an hour,
 * and stored as the flight of its water in data/water/pieces/.
 *
 *   node scripts/bake-water.js                  every piece whose recipe in scripts/water/pieces.json has changed
 *   node scripts/bake-water.js crown_1 jet_2    these, whatever
 *   node scripts/bake-water.js --check          only say which stored pieces are not what their recipes say
 *   ... --pictures <folder>                     and slow, right pictures of each at a few moments, to judge it by
 *   ... --flights <folder>                      keep every flight there (hundreds of MB); where they are kept already, only the bits
 *                                               are chosen again, which takes a minute
 *
 * It runs below normal priority, on one core.
 */
const fs = require('fs');
const os = require('os');
const path = require('path');
const { Water, chance } = require('./water/solver.js');
const { Recorder } = require('./water/flight.js');
const store = require('./water/store.js');

const ROOT = path.join(__dirname, '..');
const OUT = path.join(ROOT, 'data', 'water', 'pieces');
const TENSION = 7.28e-5;

/** A lump that is not quite round: its half width at an angle and a height. */
const uneven = (seed) => {
  const r = chance(seed * 7919 + 3), a = r() * 6.283, b = r() * 6.283, p = 0.08 + 0.06 * r(), q = 0.06 + 0.06 * r();
  return (turn, y) => 1 + p * Math.sin(3 * turn + y * 90 + a) + q * Math.sin(5 * turn - y * 140 + b);
};

function crown(p) {
  const [side, high] = p.box, c = side / 2, w = new Water({ size: [side, high, side], dx: p.cell, tension: TENSION, seed: p.seed });
  const edge = uneven(p.seed), half = p.size / 2, middle = p.deep + half * p.long + p.cell;
  w.fill((x, y, z) => {
    if (y < p.deep) return true;
    const a = x - c, b = z - c, e = (y - middle) / p.long, r = half * edge(Math.atan2(b, a), y);
    return a * a + b * b + e * e < r * r;
  }, (x, y) => (y < p.deep ? [0, 0, 0] : [p.aside[0], -p.speed, p.aside[1]]));
  // The first flights are the lump's own, still on its way in.
  w.run((0.75 * p.size * p.long) / p.speed);
  const rec = new Recorder(w, { level: p.deep, every: Math.min(0.004, p.lasts / 60), broad: Math.min(0.022, p.size * 1.5), of: p.follows || 1 });
  return { water: w, rec, middle: [c, p.deep, c], shots: [0.12, 0.25, 0.45, 0.7].map((k) => k * p.lasts), go: (span) => rec.run(span) };
}

function stream(p) {
  const [side, high] = p.box, c = side / 2, w = new Water({ size: [side, high, side], dx: p.cell, tension: TENSION, seed: p.seed });
  w.fill((x, y) => y < p.deep);
  const rec = new Recorder(w, { level: p.deep, every: 0.005, of: p.follows || 1 }), rand = chance(p.seed + 100);
  const bell = () => Math.sqrt(-2 * Math.log(1 - rand())) * Math.cos(6.2832 * rand());
  let owed = 0, seed = p.seed * 1000;
  const lump = () => {
    // Most of the water comes in the larger lumps.
    const size = p.size * Math.exp(0.35 * bell()), long = p.long * (0.6 + 0.8 * rand()), edge = uneven(seed++);
    const x0 = c + Math.max(-0.12, Math.min(0.12, p.wide * bell())), z0 = c + Math.max(-0.12, Math.min(0.12, p.wide * bell()));
    const half = size / 2, y0 = high - 2 * p.cell - 1.25 * half * long, before = w.count;
    const speed = [0.3 * bell(), -p.speed * (1 + 0.02 * bell()), 0.3 * bell()];
    w.fill((x, y, z) => {
      const a = x - x0, b = z - z0, e = (y - y0) / long, r = half * edge(Math.atan2(b, a), y);
      return a * a + b * b + e * e < r * r;
    }, () => speed, [x0 - size, y0 - size * long, z0 - size], [x0 + size, high, z0 + size]);
    for (let i = before; i < w.count; i++) rec.fresh.add(w.name[i]);
    return ((w.count - before) * p.cell ** 3) / 8;
  };
  const edge = 0.04, full = w.count;
  return {
    water: w, rec, middle: [c, p.deep, c], shots: [0.4, 0.55, 0.8, 1.0].map((k) => k * (p.lasts + p.settles)),
    go(span) {
      const end = w.time + span;
      while (end - w.time > 1e-9) {
        const step = Math.min(0.005, end - w.time);
        owed += (p.litres / 1000) * step;
        while (owed > 0) owed -= lump();
        rec.run(step);
        // The pool goes on past the box's sides: what is pushed up there runs off, and its waves with it.
        const { x, y, z, vx, vy, vz } = w;
        const off = (i) => y[i] > p.deep - 0.01 && Math.min(x[i], z[i], side - x[i], side - z[i]) < edge;
        let may = 0;
        for (let i = 0; i < w.count; i++) if (off(i)) may++;
        const share = (w.count - full) / Math.max(1, may);
        if (share > 0) w.remove((i) => off(i) && rand() < share);
        for (let i = 0; i < w.count; i++) {
          const d = Math.min(x[i], z[i], side - x[i], side - z[i]);
          if (d < edge) { const k = 1 - 0.2 * (1 - d / edge); vx[i] *= k; vy[i] *= k; vz[i] *= k; }
        }
      }
    },
  };
}

function jet(p) {
  const [side, high] = p.box, c = side / 2, h = high / 2, half = p.size / 2;
  const w = new Water({ size: [side, high, side], dx: p.cell, gravity: [0, 0, 0], tension: TENSION, seed: p.seed, open: true });
  // The turning that comes out of the pipe with the water: waves in every direction that squeeze nothing (Kraichnan 1970).
  const rand = chance(p.seed * 77 + 5), waves = [];
  const any = () => {
    for (;;) {
      const a = [2 * rand() - 1, 2 * rand() - 1, 2 * rand() - 1], q = Math.hypot(...a);
      if (q < 1 && q > 0.03) return a.map((v) => v / q);
    }
  };
  let all = 0;
  for (let i = 0; i < 60; i++) {
    const long = half * (1.6 + 2.6 * rand()), k = any().map((v) => (v * 6.2832) / long), a = any();
    const x = [a[1] * k[2] - a[2] * k[1], a[2] * k[0] - a[0] * k[2], a[0] * k[1] - a[1] * k[0]], n = Math.hypot(...x) || 1;
    waves.push({ k, by: x.map((v) => (v / n) * Math.sqrt(long)), at: rand() * 6.2832 });
    all += long / 2;
  }
  const strong = p.turns * Math.sqrt(3 / all);
  w.fill((x, y, z) => Math.abs(y - h) < p.tall / 2 && Math.hypot(x - c, z - c) < half, (x, y, z) => {
    const u = [0, 0, 0];
    for (const m of waves) { const s = strong * Math.cos(m.k[0] * x + m.k[1] * y + m.k[2] * z + m.at); for (let i = 0; i < 3; i++) u[i] += s * m.by[i]; }
    return u;
  });
  const rec = new Recorder(w, { level: h, pool: false, every: 0.02 });
  rec.look();
  return { water: w, rec, middle: [c, h, c], shots: [0.05, 0.2, 0.45, 0.8].map((k) => k * p.lasts), go: (span) => rec.run(span) };
}

/** Work one piece out and store it. */
function bake(p, { pictures, flights }) {
  const began = Date.now(), made = { crown, stream, jet }[p.kind](p), { water: w, rec, middle } = made;
  const end = p.lasts + (p.settles || 0), shots = [], kept = flights && path.join(flights, p.name + '.flights');
  if (kept && fs.existsSync(kept)) rec.load(kept);
  else for (const t of [...made.shots, end]) {
    if (t > w.time) made.go(t - w.time);
    console.log(`${p.name}: ${w.time.toFixed(3)} of ${end} s, ${w.count} particles, ${rec.done.length} flights, ${process.memoryUsage().rss >> 20} MB, ${((Date.now() - began) / 1000).toFixed(0)} s`);
    if (pictures && t < end) {
      const { skin, draw } = require('./water/picture.js'), far = p.kind === 'jet' ? 1.5 : p.box[0] * 2.4;
      shots.push(draw(skin(w, { h: p.cell * 0.6 }), {
        eye: [middle[0] + far * 0.7, middle[1] + far * 0.22, middle[2] + far * 0.7], look: [middle[0], middle[1] + (p.kind === 'jet' ? 0 : p.box[0] * 0.18), middle[2]],
        wide: p.kind === 'jet' ? 24 : 34, size: p.kind === 'jet' ? [420, 640] : [640, 440], still: p.kind === 'jet' ? null : p.deep + p.cell * 0.5, rays: 1,
      }));
    }
  }
  if (kept && !fs.existsSync(kept)) rec.save(kept);
  if (shots.length) require('./water/picture.js').save(path.join(pictures, p.name + '.png'), shots);
  const bits = rec.bits({ most: p.bits, middle, within: p.within || 0.0025 });
  const parts = p.parts || 1, each = p.lasts / parts;
  for (let n = 0; n < parts; n++) {
    // A part holds what leaves the pool in its time, however long that then flies.
    const own = parts === 1 ? bits : bits.filter((b) => b.born - p.settles >= n * each && b.born - p.settles < (n + 1) * each).map((b) => ({ ...b, start: b.start - p.settles - n * each }));
    const name = parts === 1 ? p.name : `${p.name}_${n + 1}`;
    const bytes = store.write(path.join(OUT, name + '.water'), own, { recipe: store.recipe(p), size: p.size, speed: p.speed || 0, every: parts === 1 ? 0 : each });
    console.log(`${name}: ${own.length} bits, ${(bytes / 1024).toFixed(0)} KB, ${(own.reduce((s, b) => s + b.water, 0) * 1000).toFixed(2)} litres`);
  }
}

function main(args) {
  os.setPriority(os.constants.priority.PRIORITY_BELOW_NORMAL);
  const { pieces } = JSON.parse(fs.readFileSync(path.join(__dirname, 'water', 'pieces.json'), 'utf8'));
  const folder = (flag) => {
    const at = args.indexOf(flag);
    return at < 0 ? null : path.resolve(args.splice(at, 2)[1]);
  };
  const to = { pictures: folder('--pictures'), flights: folder('--flights') };
  const names = args.filter((a) => !a.startsWith('--'));
  for (const n of names) if (!pieces.some((p) => p.name === n)) { console.error(`no piece is called ${n}; there are ${pieces.map((p) => p.name).join(', ')}`); return 1; }
  const stale = pieces.filter((p) => store.files(OUT, p).some((f) => !fs.existsSync(f) || store.read(f).recipe !== store.recipe(p)));
  if (args.includes('--check')) {
    for (const p of stale) console.error(`${p.name} is not what its recipe says: run \`node scripts/bake-water.js ${p.name}\``);
    return stale.length ? 1 : 0;
  }
  fs.mkdirSync(OUT, { recursive: true });
  for (const f of Object.values(to)) if (f) fs.mkdirSync(f, { recursive: true });
  for (const p of names.length ? pieces.filter((q) => names.includes(q.name)) : stale) bake(p, to);
  return 0;
}

if (require.main === module) process.exitCode = main(process.argv.slice(2));
module.exports = { crown, stream, jet, main };
