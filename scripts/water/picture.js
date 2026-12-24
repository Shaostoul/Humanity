'use strict';
/**
 * A picture of simulated water, drawn slowly and rightly, to judge a splash by before the game draws it
 * (docs/design/water-effects.md). Every ray bends and mirrors at the surface (Snell, Fresnel), up to a few times.
 * The surface: Zhu and Bridson 2005, a smooth skin round the particles.
 */
const fs = require('fs');
const zlib = require('zlib');

/** A smooth skin round particles, as distances on a grid of `h`: below nought is water. */
function skin(water, { h = water.dx * 0.5, reach = 3, from = [0, 0, 0], to = null } = {}) {
  const end = to || [water.nx * water.dx, water.ny * water.dx, water.nz * water.dx];
  const nx = Math.ceil((end[0] - from[0]) / h) + 1, ny = Math.ceil((end[1] - from[1]) / h) + 1, nz = Math.ceil((end[2] - from[2]) / h) + 1;
  const n = nx * ny * nz, sy = nx, sz = nx * ny;
  const sum = new Float32Array(n), ax = new Float32Array(n), ay = new Float32Array(n), az = new Float32Array(n);
  const R = reach * h, r2 = R * R;
  for (let p = 0; p < water.count; p++) {
    const x = water.x[p] - from[0], y = water.y[p] - from[1], z = water.z[p] - from[2];
    const i0 = Math.max(0, Math.ceil((x - R) / h)), i1 = Math.min(nx - 1, Math.floor((x + R) / h));
    const j0 = Math.max(0, Math.ceil((y - R) / h)), j1 = Math.min(ny - 1, Math.floor((y + R) / h));
    const k0 = Math.max(0, Math.ceil((z - R) / h)), k1 = Math.min(nz - 1, Math.floor((z + R) / h));
    for (let k = k0; k <= k1; k++) for (let j = j0; j <= j1; j++) for (let i = i0; i <= i1; i++) {
      const a = i * h - x, b = j * h - y, c = k * h - z, d = a * a + b * b + c * c;
      if (d >= r2) continue;
      const t = 1 - d / r2, w = t * t * t, at = i + j * sy + k * sz;
      sum[at] += w; ax[at] += w * x; ay[at] += w * y; az[at] += w * z;
    }
  }
  const phi = new Float32Array(n), r = water.dx * 0.55;
  for (let k = 0; k < nz; k++) for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) {
    const at = i + j * sy + k * sz;
    if (sum[at] < 1e-6) { phi[at] = h; continue; }
    const a = i * h - ax[at] / sum[at], b = j * h - ay[at] / sum[at], c = k * h - az[at] / sum[at];
    phi[at] = Math.max(-h, Math.min(h, Math.sqrt(a * a + b * b + c * c) - r));
  }
  const s = { phi, nx, ny, nz, h, from, sy, sz };
  smooth(s); smooth(s);
  return s;
}

function smooth(s) {
  const { phi, nx, ny, nz } = s;
  const line = new Float32Array(Math.max(nx, ny, nz));
  const along = (step, n, a, sa, b, sb) => {
    for (let q = 0; q < b; q++) for (let p = 0; p < a; p++) {
      const at = p * sa + q * sb;
      for (let i = 0; i < n; i++) line[i] = phi[at + i * step];
      for (let i = 1; i < n - 1; i++) phi[at + i * step] = 0.25 * line[i - 1] + 0.5 * line[i] + 0.25 * line[i + 1];
    }
  };
  along(1, nx, ny, nx, nz, nx * ny); along(nx, ny, nx, 1, nz, nx * ny); along(nx * ny, nz, nx, 1, ny, nx);
}

const EDGE = 0.06;
const at = (s, x, y, z) => {
  const { phi, h, from, nx, ny, nz, sy, sz } = s;
  const a = (x - from[0]) / h, b = (y - from[1]) / h, c = (z - from[2]) / h;
  if (a < 0 || b < 0 || c < 0 || a >= nx - 1 || b >= ny - 1 || c >= nz - 1) return s.outside(x, y, z);
  const i = a | 0, j = b | 0, k = c | 0, q = i + j * sy + k * sz, fa = a - i, fb = b - j, fc = c - k;
  const l = (o) => (1 - fb) * ((1 - fa) * phi[o] + fa * phi[o + 1]) + fb * ((1 - fa) * phi[o + sy] + fa * phi[o + sy + 1]);
  const d = (1 - fc) * l(q) + fc * l(q + sz);
  // Toward the box's sides the water goes over into the still pool round it.
  const side = Math.min(a, c, nx - 1 - a, nz - 1 - c) * h, own = side > EDGE ? 1 : side < 0.3 * EDGE ? 0 : (side / EDGE - 0.3) / 0.7;
  return own >= 1 ? d : d * own + s.outside(x, y, z) * (1 - own);
};

const add = (a, b, t) => [a[0] + b[0] * t, a[1] + b[1] * t, a[2] + b[2] * t];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const unit = (a) => { const l = Math.hypot(a[0], a[1], a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };

/** The town square out of focus: a pale roof of glass, dark houses with warm windows, trees, a low sun behind the water. */
function around(d, sun) {
  const up = d[1], a = Math.atan2(d[2], d[0]);
  const mix = (p, q, k) => [p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k, p[2] + (q[2] - p[2]) * k];
  const soft = (e0, e1, x) => { const k = Math.max(0, Math.min(1, (x - e0) / (e1 - e0))); return k * k * (3 - 2 * k); };
  let c = mix([0.62, 0.72, 0.80], [0.20, 0.33, 0.55], soft(0.1, 0.9, up));
  // The roof's ribs, wide apart and soft.
  if (up > 0.15) {
    const u = Math.sin((d[0] / (up + 0.2)) * 9), v = Math.sin((d[2] / (up + 0.2)) * 9);
    c = mix(c, [0.05, 0.06, 0.07], 0.75 * Math.max(soft(0.93, 1, u), soft(0.93, 1, v)));
  }
  const tall = 0.20 + 0.06 * Math.sin(a * 3 + 1) + 0.035 * Math.sin(a * 7 + 2);
  let house = mix([0.055, 0.050, 0.050], [0.05, 0.085, 0.045], soft(-0.3, 0.5, Math.sin(a * 4 + 0.6)));
  const w = soft(0.3, 1.0, Math.sin(a * 78)) * soft(0.2, 1.0, Math.sin(up * 120 + 1)) * soft(0.1, 0.4, Math.sin(a * 3 + 2.4));
  house = mix(house, [1.5, 0.95, 0.45], w);
  c = mix(house, c, soft(tall - 0.03, tall + 0.03, up));
  // The square's floor, lit from above.
  c = mix(c, [0.16, 0.155, 0.15], soft(0.02, -0.06, up));
  const s = Math.max(0, dot(d, sun));
  const glow = 1.6 * Math.pow(s, 40) + 14 * Math.pow(s, 900) + (s > 0.9992 ? 420 : 0);
  return [c[0] + glow, c[1] + glow * 0.86, c[2] + glow * 0.66];
}

/** Draw `s` (a skin) from `eye` at `look`. Below `floor` stands a tiled bottom. */
function draw(s, { eye, look, wide = 40, size = [960, 640], floor = 0, still = null, sun = unit([-0.62, 0.42, -0.66]), rays = 2, light = 1.0 }) {
  // Outside the box the pool goes on, still.
  s.outside = (x, y) => (still === null ? s.h : Math.max(-s.h, Math.min(s.h, y - still)));
  const f = unit(add(look, eye, -1)), r = unit([-f[2], 0, f[0]]), u = [r[1] * f[2] - r[2] * f[1], r[2] * f[0] - r[0] * f[2], r[0] * f[1] - r[1] * f[0]];
  const t = Math.tan((wide * Math.PI) / 360), [w, hgt] = size, out = Buffer.alloc(w * hgt * 3);
  const lo = s.from, hi = [lo[0] + (s.nx - 1) * s.h, lo[1] + (s.ny - 1) * s.h, lo[2] + (s.nz - 1) * s.h];
  const g = (p) => { const e = s.h * 0.75; return unit([at(s, p[0] + e, p[1], p[2]) - at(s, p[0] - e, p[1], p[2]), at(s, p[0], p[1] + e, p[2]) - at(s, p[0], p[1] - e, p[2]), at(s, p[0], p[1], p[2] + e) - at(s, p[0], p[1], p[2] - e)]); };
  const hit = (o, d, wet) => {
    // Straight to the box or to the still pool.
    let q = 0;
    if (!wet) {
      let a = 0, b = 1e9;
      for (let i = 0; i < 3; i++) {
        if (Math.abs(d[i]) < 1e-9) { if (o[i] < lo[i] || o[i] > hi[i]) b = -1; continue; }
        let p = (lo[i] - o[i]) / d[i], e = (hi[i] - o[i]) / d[i];
        if (p > e) [p, e] = [e, p];
        a = Math.max(a, p); b = Math.min(b, e);
      }
      let pool = 1e9;
      if (still !== null && d[1] < 0 && o[1] > still) pool = (still - o[1]) / d[1];
      if (a > b) return pool < 1e8 ? pool : -1;
      if (pool < a) return pool;
      q = a;
      let last = q;
      const step = s.h * 0.7;
      for (; q < b; q += step) {
        const p = add(o, d, q);
        if (at(s, p[0], p[1], p[2]) < 0) return bisect(o, d, last, q, false);
        last = q;
      }
      return pool > b && pool < 1e8 ? pool : -1;
    }
    const bottom = d[1] < 0 ? (floor - o[1]) / d[1] : 1e9, end = Math.min(bottom, 1.5);
    let last = 0;
    for (q = s.h * 0.35; q < end; q += s.h * 0.7) {
      const p = add(o, d, q);
      if (at(s, p[0], p[1], p[2]) > 0) return bisect(o, d, last, q, true);
      last = q;
    }
    return bottom < 1.5 ? -bottom - 1e-9 : -9e9;
  };
  const bisect = (o, d, a, b, wet) => {
    for (let i = 0; i < 6; i++) { const m = (a + b) / 2, p = add(o, d, m); if (at(s, p[0], p[1], p[2]) < 0 !== wet) b = m; else a = m; }
    return b;
  };
  // Dark stone, in slabs with a little life in it.
  const tile = (p) => {
    const g = 0.16, fx = (((p[0] / g) % 1) + 1) % 1, fz = (((p[2] / g) % 1) + 1) % 1;
    const line = Math.min(fx, 1 - fx, fz, 1 - fz) < 0.018;
    const k = Math.sin(Math.floor(p[0] / g) * 12.9898 + Math.floor(p[2] / g) * 78.233) * 43758.5453, v = 0.75 + 0.35 * (k - Math.floor(k));
    const n = 1 + 0.12 * Math.sin(p[0] * 210 + Math.sin(p[2] * 170) * 2) * Math.sin(p[2] * 190);
    return line ? [0.02, 0.025, 0.025] : [0.050 * v * n, 0.066 * v * n, 0.066 * v * n];
  };
  const trace = (o, d, wet, deep, seed) => {
    if (deep > 9) return around([d[0], Math.abs(d[1]), d[2]], sun).map((c) => c * 0.6);
    const q = hit(o, d, wet);
    if (!wet && q < 0) {
      if (d[1] < 0) { return around(d, sun); }
      return around(d, sun);
    }
    if (wet && q < 0) {
      const l = -q > 1e8 ? 1.5 : -q, p = add(o, d, l), c = -q > 1e8 ? [0.03, 0.12, 0.16] : tile(p);
      return [c[0] * Math.exp(-1.2 * l), c[1] * Math.exp(-0.25 * l), c[2] * Math.exp(-0.15 * l)];
    }
    const p = add(o, d, q);
    let n = g(p);
    if (dot(n, d) > 0) n = [-n[0], -n[1], -n[2]];
    const e = wet ? 1.333 : 1 / 1.333, ci = -dot(n, d), k = 1 - e * e * (1 - ci * ci);
    const mirrored = unit(add(d, n, 2 * ci)), eps = s.h * 0.4;
    let turn = 1, bent = null;
    if (k > 0) {
      const ct = Math.sqrt(k);
      bent = unit([e * d[0] + (e * ci - ct) * n[0], e * d[1] + (e * ci - ct) * n[1], e * d[2] + (e * ci - ct) * n[2]]);
      const c = 1 - (wet ? ct : ci);
      turn = 0.02 + 0.98 * c ** 5;
    }
    // Both ways while it is fresh, then the stronger by chance.
    const go = (dir, inside) => trace(add(p, inside === wet ? n : [-n[0], -n[1], -n[2]], eps), dir, inside, deep + 1, seed);
    if (deep < 2 && bent) {
      const a = go(mirrored, wet), b = go(bent, !wet);
      return [a[0] * turn + b[0] * (1 - turn), a[1] * turn + b[1] * (1 - turn), a[2] * turn + b[2] * (1 - turn)];
    }
    return bent && turn < 0.5 ? go(bent, !wet) : go(mirrored, wet);
  };
  for (let y = 0; y < hgt; y++) for (let x = 0; x < w; x++) {
    const c = [0, 0, 0];
    for (let q = 0; q < rays * rays; q++) {
      const px = (((x + ((q % rays) + 0.5) / rays) / w) * 2 - 1) * t, py = (1 - ((y + (Math.floor(q / rays) + 0.5) / rays) / hgt) * 2) * t * (hgt / w);
      const d = unit([f[0] + r[0] * px + u[0] * py, f[1] + r[1] * px + u[1] * py, f[2] + r[2] * px + u[2] * py]);
      const l = trace(eye, d, false, 0, x * 7 + y * 13 + q);
      // Bright to a picture's numbers, each ray by itself, so that a glint does not eat its edge.
      for (let i = 0; i < 3; i++) { const v = l[i] * light; c[i] += (v * (2.51 * v + 0.03)) / (v * (2.43 * v + 0.59) + 0.14); }
    }
    for (let i = 0; i < 3; i++) out[(y * w + x) * 3 + i] = Math.round(255 * Math.pow(Math.min(1, c[i] / (rays * rays)), 1 / 2.2));
  }
  return { w, h: hgt, rgb: out };
}

/** Pictures beside each other, as a PNG. */
function save(file, pictures, across = pictures.length) {
  const down = Math.ceil(pictures.length / across), { w, h } = pictures[0], W = w * across, H = h * down;
  const raw = Buffer.alloc((W * 3 + 1) * H);
  pictures.forEach((p, n) => {
    const ox = (n % across) * w, oy = Math.floor(n / across) * h;
    for (let y = 0; y < h; y++) p.rgb.copy(raw, (oy + y) * (W * 3 + 1) + 1 + ox * 3, y * w * 3, (y + 1) * w * 3);
  });
  const chunk = (type, data) => {
    const b = Buffer.alloc(12 + data.length);
    b.writeUInt32BE(data.length, 0); b.write(type, 4, 'ascii'); data.copy(b, 8);
    b.writeUInt32BE(zlib.crc32(b.subarray(4, 8 + data.length)) >>> 0, 8 + data.length);
    return b;
  };
  const head = Buffer.alloc(13);
  head.writeUInt32BE(W, 0); head.writeUInt32BE(H, 4); head[8] = 8; head[9] = 2;
  fs.writeFileSync(file, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', head), chunk('IDAT', zlib.deflateSync(raw)), chunk('IEND', Buffer.alloc(0))]));
}

module.exports = { skin, draw, save, unit, add, dot };
