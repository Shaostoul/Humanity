'use strict';
/**
 * The flight of a splash: from a box of simulated water (solver.js) to the few numbers the game plays back
 * (docs/design/water-effects.md, section 1). Of each bit of water that leaves the pool it keeps when, where, how fast and how
 * much, when it is back, and a push that stands for what its neighbours did to it on the way. Then
 *   place(t) = from + speed * t + (pull + push) * t * t / 2
 * is its whole life, and the game adds what the turning ring does.
 */
const fs = require('fs');
const { chance } = require('./solver.js');

/** Many short lists of numbers after each other in one long one: a stream makes millions of flights. */
class Lists {
  constructor() { this.at = [0]; this.all = new Float32Array(1 << 20); }
  get length() { return this.at.length - 1; }
  push(list) {
    const from = this.at[this.at.length - 1], to = from + list.length;
    if (to > this.all.length) { const b = new Float32Array(Math.max(to, Math.ceil(this.all.length * 1.6))); b.set(this.all.subarray(0, from)); this.all = b; }
    this.all.set(list, from);
    this.at.push(to);
  }
  get(i) { return this.all.subarray(this.at[i], this.at[i + 1]); }
}

class Recorder {
  /**
   * `level`: the still pool's height; `over`: how far above the pool's surface water counts as gone; `broad`: what is wider
   * than twice this is the pool's own swell, which the game's pool makes itself (its cells are 2 to 3 cm). With `pool` false
   * there is no pool: all the water flies, from the start. `fresh` holds the numbers of particles on their way in: water that
   * falls into the pool is the jet's and not the splash's, until it has been in. One particle in `of` is followed and stands for all.
   */
  constructor(water, { level = 0, over = 1.5 * water.dx, every = 0.004, broad = 0.022, pool = true, of = 1 }) {
    Object.assign(this, { water, level, over, every, pool, of, frames: 0, broad: Math.max(1, Math.round(broad / water.dx)) });
    this.fresh = new Set();
    this.flight = new Map();
    this.done = new Lists();
  }

  /** A flight is over. One that hardly rose is a ripple of the pool's, and the pool makes that itself. */
  land(f) {
    if (f.path.length >= 4 * 4 && (!this.pool || f.high > this.over + 2 * this.water.dx)) this.done.push(f.path);
  }

  /** Go on for `span` seconds and note what flies. */
  run(span) {
    const { water: w } = this, end = w.time + span;
    while (end - w.time > 1e-9) {
      w.run(Math.min(this.every, end - w.time));
      this.look();
    }
  }

  /** The pool's surface with everything narrow taken off it: the wall of a crown, a thread, a drop. */
  swell() {
    const { kind, nx, ny, nz, sy, sz, dx } = this.water, b = this.broad;
    let h = new Float32Array(nx * nz);
    for (let k = 0; k < nz; k++) for (let i = 0; i < nx; i++) {
      let j = 0;
      while (j < ny && kind[i + j * sy + k * sz]) j++;
      h[i + k * nx] = j * dx;
    }
    const most = (h, sign) => {
      for (const [n, m, step, line] of [[nx, nz, 1, nx], [nz, nx, nx, 1]]) {
        const out = new Float32Array(h.length);
        for (let q = 0; q < m; q++) for (let i = 0; i < n; i++) {
          let v = -1e9;
          for (let o = Math.max(0, i - b); o <= Math.min(n - 1, i + b); o++) v = Math.max(v, sign * h[o * step + q * line]);
          out[i * step + q * line] = sign * v;
        }
        h = out;
      }
      return h;
    };
    return most(most(h, -1), 1);
  }

  look() {
    const { water: w, flight, over, fresh, of } = this, h = this.pool && this.swell(), inv = 1 / w.dx;
    this.frames++;
    for (let i = 0; i < w.count; i++) {
      const name = w.name[i];
      if (name % of !== 0) continue;
      const f = flight.get(name);
      const up = h ? w.y[i] - h[((w.x[i] * inv) | 0) + ((w.z[i] * inv) | 0) * w.nx] : 1e3;
      if (up > over) {
        if (fresh.has(name)) continue;
        if (f) { f.path.push(w.time, w.x[i], w.y[i], w.z[i]); f.seen = this.frames; if (up > f.high) f.high = up; }
        else flight.set(name, { seen: this.frames, high: up, path: [w.time, w.x[i], w.y[i], w.z[i]] });
      } else {
        if (f) { this.land(f); flight.delete(name); }
        if (fresh.size) fresh.delete(name);
      }
    }
    // Gone over the box's top or side.
    for (const [name, f] of flight) if (f.seen !== this.frames) { this.land(f); flight.delete(name); }
  }

  /** Those still in the air when the box was stopped end there. */
  finish() {
    for (const f of this.flight.values()) this.land(f);
    this.flight.clear();
  }

  /** The flights as they were noted, for a file: how many there are, how many numbers each has, then the numbers. */
  save(file) {
    this.finish();
    const { at, all } = this.done, out = fs.openSync(file, 'w'), n = this.done.length;
    const head = new Uint32Array(n + 1);
    head[0] = n;
    for (let i = 0; i < n; i++) head[i + 1] = at[i + 1] - at[i];
    for (const a of [head, all.subarray(0, at[n])]) for (let i = 0; i < a.length; i += 1 << 24) {
      const part = a.subarray(i, i + (1 << 24));
      fs.writeSync(out, Buffer.from(part.buffer, part.byteOffset, part.byteLength));
    }
    fs.closeSync(out);
  }

  load(file) {
    const f = fs.openSync(file, 'r'), size = fs.fstatSync(f).size;
    const take = (from, n) => {
      const b = Buffer.alloc(n);
      for (let i = 0; i < n; i += 1 << 26) fs.readSync(f, b, i, Math.min(1 << 26, n - i), from + i);
      return b.buffer.slice(b.byteOffset, b.byteOffset + n);
    };
    const n = new Uint32Array(take(0, 4))[0], long = new Uint32Array(take(4, 4 * n)), done = new Lists();
    for (let i = 0; i < n; i++) done.at.push(done.at[i] + long[i]);
    done.all = new Float32Array(take(4 + 4 * n, size - 4 - 4 * n));
    fs.closeSync(f);
    this.flight.clear();
    this.done = done;
  }

  /**
   * At most `most` flights, each for a bit of water, seen from `middle`; a flight its neighbours turned is a few bits after
   * each other. In an order drawn by chance, so that the first tenth is the whole splash, only coarser.
   */
  bits({ most = 8000, seed = 7, gravity = this.water.gravity, within = 0.0025, middle = [0, this.level, 0] } = {}) {
    this.finish();
    const paths = Array.from({ length: this.done.length }, (_, i) => this.done.get(i));
    const drop = (this.of * this.water.dx ** 3) / 8, rand = chance(seed);
    // Neighbours that leave together stay together a while: one of them stands for a cell's worth. The cell grows until there
    // are few enough.
    for (let i = paths.length - 1; i > 0; i--) { const j = (rand() * (i + 1)) | 0; [paths[i], paths[j]] = [paths[j], paths[i]]; }
    let cell = this.water.dx * 0.5 * Math.max(1, (paths.length / most) ** 0.15), kept;
    for (;;) {
      const at = new Map();
      for (const p of paths) {
        // By where they are in the middle of their life, when a sheet has opened, and by where they left.
        const m = 4 * ((p.length / 8) | 0), k = [p[1], p[2], p[3], p[m + 1], p[m + 2], p[m + 3]];
        const key = k.map((v) => Math.round(v / cell)).join() + ',' + Math.round(p[0] / 0.012);
        const have = at.get(key);
        if (have) have.water += drop; else at.set(key, { path: p, water: drop });
      }
      kept = [...at.values()];
      if (kept.length <= most) break;
      cell *= Math.min(1.5, Math.max(1.05, (kept.length / most) ** 0.2));
    }
    this.cell = cell;
    const near = this.neighbours(kept.map((k) => k.path));
    return kept.flatMap(({ path, water }) => {
      // A stretch of a jet: how far ahead of its middle this water left the nozzle, once the jet has come apart.
      const lag = this.pool ? 0 : path[4 * ((path.length / 16) | 0) + 2] - middle[1];
      return split(path, water, gravity, within).map((b) => ({
        ...b, born: path[0], lag, near: near(b.path), from: [b.from[0] - middle[0], b.from[1] - middle[1] - lag, b.from[2] - middle[2]],
      }));
    });
  }

  /** How far a flight's fourth nearest neighbour is, half way along it: what the game must bridge to show a sheet as one. */
  neighbours(paths) {
    const G = 0.016, frames = new Map(), key = (x, y, z) => ((x / G) | 0) + ((y / G) | 0) * 512 + ((z / G) | 0) * 262144;
    for (const p of paths) for (let i = 0; i < p.length; i += 4) {
      let f = frames.get(p[i]);
      if (!f) frames.set(p[i], (f = new Map()));
      const k = key(p[i + 1], p[i + 2], p[i + 3]), have = f.get(k);
      if (have) have.push(p[i + 1], p[i + 2], p[i + 3]); else f.set(k, [p[i + 1], p[i + 2], p[i + 3]]);
    }
    return (p) => {
      const m = 4 * ((p.length / 8) | 0), f = frames.get(p[m]), best = [G, G, G, G, G];
      for (let k = -1; k <= 1; k++) for (let j = -1; j <= 1; j++) for (let i = -1; i <= 1; i++) {
        const c = f.get(key(p[m + 1] + i * G, p[m + 2] + j * G, p[m + 3] + k * G));
        if (!c) continue;
        for (let q = 0; q < c.length; q += 3) {
          const d = Math.hypot(c[q] - p[m + 1], c[q + 1] - p[m + 2], c[q + 2] - p[m + 3]);
          if (d < best[4]) { best[4] = d; best.sort((a, b) => a - b); }
        }
      }
      // The nearest is itself.
      return best[4];
    };
  }
}

/** One flight as one curve, or as a few after each other when its neighbours turned it on the way: each within `within` metres. */
function split(p, water, gravity, within) {
  const whole = fit(p, water, gravity), n = p.length / 4;
  if (whole.off <= within || n < 6) return [whole];
  const m = 4 * Math.max(2, Math.min(n - 3, whole.at));
  return [...split(p.slice(0, m + 4), water, gravity, within), ...split(p.slice(m), water, gravity, within)];
}

/** The one curve through a flight's places: least squares for the speed and the push, from where it began. */
function fit(p, water, gravity) {
  const t0 = p[0], n = p.length / 4, from = [p[1], p[2], p[3]], speed = [0, 0, 0], push = [0, 0, 0];
  let a = 0, b = 0, c = 0;
  for (let i = 1; i < n; i++) { const t = p[4 * i] - t0, h = 0.5 * t * t; a += t * t; b += t * h; c += h * h; }
  const det = a * c - b * b;
  for (let k = 0; k < 3; k++) {
    let r = 0, s = 0;
    for (let i = 1; i < n; i++) { const t = p[4 * i] - t0, h = 0.5 * t * t, d = p[4 * i + 1 + k] - from[k] - gravity[k] * h; r += d * t; s += d * h; }
    speed[k] = (r * c - s * b) / det;
    push[k] = (a * s - b * r) / det;
  }
  let off = 0, at = 1;
  for (let i = 1; i < n; i++) {
    const t = p[4 * i] - t0;
    let e = 0;
    for (let k = 0; k < 3; k++) e += (from[k] + speed[k] * t + (gravity[k] + push[k]) * 0.5 * t * t - p[4 * i + 1 + k]) ** 2;
    if (e > off) { off = e; at = i; }
  }
  return { start: t0, life: p[4 * (n - 1)] - t0, from, speed, push, water, off: Math.sqrt(off), at, path: p };
}

/** Where the bits are at time `t`, as something `skin` (picture.js) can wrap: only those in the air. */
function placed(bits, t, gravity = [0, -9.80665, 0]) {
  const on = bits.filter((b) => t >= b.start && t <= b.start + b.life);
  const out = { count: on.length, x: new Float32Array(on.length), y: new Float32Array(on.length), z: new Float32Array(on.length), of: on };
  on.forEach((b, i) => {
    const s = t - b.start, h = 0.5 * s * s;
    out.x[i] = b.from[0] + b.speed[0] * s + (gravity[0] + b.push[0]) * h;
    out.y[i] = b.from[1] + b.speed[1] * s + (gravity[1] + b.push[1]) * h;
    out.z[i] = b.from[2] + b.speed[2] * s + (gravity[2] + b.push[2]) * h;
  });
  return out;
}

module.exports = { Recorder, fit, placed };
