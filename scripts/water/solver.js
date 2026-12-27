'use strict';
/**
 * A box of water, worked out in full: what the splashes of fountains and pipes are made with, ONCE, by a script
 * (docs/design/water-effects.md). The game never runs this; it plays back what scripts/bake-water.js stored.
 *
 * THE METHOD. Particles carry the water and a grid keeps it from being squeezed together ("FLIP"):
 *   - Zhu and Bridson 2005, "Animating Sand as a Fluid": particles to grid, pressure, grid to particles.
 *   - Gibou et al. 2002 / Enright et al. 2003: the pressure is nought at the surface itself and not at the nearest cell's
 *     middle, so the surface does not show the grid's steps. The pull of the surface (what makes drops round and tears a
 *     jet into pieces) is a pressure there: tension times curvature.
 *   - Bridson, "Fluid Simulation for Computer Graphics": conjugate gradients with an incomplete Cholesky factor.
 * Written from the papers; nobody's code is in it.
 *
 * WHAT IS LEFT OUT ON PURPOSE (docs/reference/findings/2026-12-24-water-methods.md): only plain speeds go between the
 * particles and the grid, never how a speed changes or turns round a particle (the "affine" step, Disney's patent until 2037);
 * the particles fill all of the water and not a band under its surface (a patent until 2034); and they are moved by the
 * grid's speeds and by nothing else.
 *
 * Metres, seconds, y up. The box is closed below and at its sides and open above.
 */

const AIR = 0, FLUID = 1;

/** Numbers that look drawn by chance and are the same for the same seed (mulberry32, public domain). */
function chance(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** One part of every particle's speed onto the eight faces round it. */
function put(f, m, x, y, z, s, count, inv, ox, oy, oz, ma, mb, md, sy, sz) {
  const la = ma - 1e-3, lb = mb - 1e-3, ld = md - 1e-3;
  for (let p = 0; p < count; p++) {
    let a = x[p] * inv - ox, b = y[p] * inv - oy, d = z[p] * inv - oz;
    a = a < 0 ? 0 : a > la ? la : a; b = b < 0 ? 0 : b > lb ? lb : b; d = d < 0 ? 0 : d > ld ? ld : d;
    const i = a | 0, j = b | 0, k = d | 0, at = i + j * sy + k * sz, v = s[p];
    const fa = a - i, fb = b - j, fd = d - k, a0 = 1 - fa, b0 = 1 - fb, d0 = 1 - fd;
    const w00 = b0 * d0, w10 = fb * d0, w01 = b0 * fd, w11 = fb * fd;
    let q = a0 * w00; f[at] += q * v; m[at] += q;
    q = fa * w00; f[at + 1] += q * v; m[at + 1] += q;
    q = a0 * w10; f[at + sy] += q * v; m[at + sy] += q;
    q = fa * w10; f[at + sy + 1] += q * v; m[at + sy + 1] += q;
    q = a0 * w01; f[at + sz] += q * v; m[at + sz] += q;
    q = fa * w01; f[at + sz + 1] += q * v; m[at + sz + 1] += q;
    q = a0 * w11; f[at + sz + sy] += q * v; m[at + sz + sy] += q;
    q = fa * w11; f[at + sz + sy + 1] += q * v; m[at + sz + sy + 1] += q;
  }
}

function over(f, m) {
  for (let i = 0; i < f.length; i++) {
    if (m[i] > 1e-6) { f[i] /= m[i]; m[i] = 1; }
    else if (m[i] !== 0) { f[i] = 0; m[i] = 0; }
  }
}

/** One part of the speed back to the particles: mostly their own and how the grid's changed, a little the grid's. */
function take(f, old, x, y, z, s, count, inv, ox, oy, oz, ma, mb, md, sy, sz, flip) {
  const la = ma - 1e-3, lb = mb - 1e-3, ld = md - 1e-3;
  for (let p = 0; p < count; p++) {
    let a = x[p] * inv - ox, b = y[p] * inv - oy, d = z[p] * inv - oz;
    a = a < 0 ? 0 : a > la ? la : a; b = b < 0 ? 0 : b > lb ? lb : b; d = d < 0 ? 0 : d > ld ? ld : d;
    const i = a | 0, j = b | 0, k = d | 0, at = i + j * sy + k * sz;
    const fa = a - i, fb = b - j, fd = d - k, a0 = 1 - fa, b0 = 1 - fb, d0 = 1 - fd;
    const w0 = a0 * b0 * d0, w1 = fa * b0 * d0, w2 = a0 * fb * d0, w3 = fa * fb * d0;
    const w4 = a0 * b0 * fd, w5 = fa * b0 * fd, w6 = a0 * fb * fd, w7 = fa * fb * fd;
    const e = at + sz;
    const now = w0 * f[at] + w1 * f[at + 1] + w2 * f[at + sy] + w3 * f[at + sy + 1] + w4 * f[e] + w5 * f[e + 1] + w6 * f[e + sy] + w7 * f[e + sy + 1];
    const was = w0 * old[at] + w1 * old[at + 1] + w2 * old[at + sy] + w3 * old[at + sy + 1] + w4 * old[e] + w5 * old[e + 1] + w6 * old[e + sy] + w7 * old[e + sy + 1];
    s[p] = flip * (s[p] + now - was) + (1 - flip) * now;
  }
}

class Water {
  /**
   * `size`: the box in metres [x, y, z]; `dx`: a cell; `gravity`: m/s2 along each axis; `tension`: N/m over kg/m3 (water's
   * is 7.28e-5), 0 for none; `flip`: how much of a particle's own speed it keeps beyond the grid's (0 thick, 0.98 lively).
   */
  constructor({ size, dx, gravity = [0, -9.80665, 0], tension = 0, flip = 0.96, seed = 1, open = false }) {
    this.dx = dx;
    this.nx = Math.round(size[0] / dx);
    this.ny = Math.round(size[1] / dx);
    this.nz = Math.round(size[2] / dx);
    this.gravity = gravity;
    this.tension = tension;
    this.flip = flip;
    this.open = open;
    this.rand = chance(seed);
    this.time = 0;
    const n = (this.n = (this.nx + 1) * (this.ny + 1) * (this.nz + 1));
    this.sx = 1;
    this.sy = this.nx + 1;
    this.sz = (this.nx + 1) * (this.ny + 1);
    const f = () => new Float32Array(n);
    this.u = f(); this.v = f(); this.w = f();
    this.wu = f(); this.wv = f(); this.ww = f();
    this.ou = f(); this.ov = f(); this.ow = f();
    this.phi = f();
    this.kind = new Uint8Array(n);
    this.row = new Int32Array(n);
    this.count = 0;
    this.next = 1;
    this.room(1 << 16);
    this.p = f();
    this.stats = {};
  }

  room(n) {
    const grow = (a) => { const b = new Float32Array(n); if (a) b.set(a.subarray(0, this.count)); return b; };
    this.x = grow(this.x); this.y = grow(this.y); this.z = grow(this.z);
    this.vx = grow(this.vx); this.vy = grow(this.vy); this.vz = grow(this.vz);
    // Each particle's own number, so that one can be followed.
    const name = new Int32Array(n);
    if (this.name) name.set(this.name.subarray(0, this.count));
    this.name = name;
    this.most = n;
  }

  add(x, y, z, vx, vy, vz) {
    if (this.count === this.most) this.room(this.most * 2);
    const i = this.count++;
    this.x[i] = x; this.y[i] = y; this.z[i] = z;
    this.vx[i] = vx; this.vy[i] = vy; this.vz[i] = vz;
    this.name[i] = this.next++;
  }

  /** Take away the particles for which `which(place in the list)` is true. */
  remove(which) {
    let to = 0;
    for (let p = 0; p < this.count; p++) {
      if (which(p)) continue;
      if (to !== p) for (const a of ['x', 'y', 'z', 'vx', 'vy', 'vz', 'name']) this[a][to] = this[a][p];
      to++;
    }
    this.count = to;
  }

  /** Fill where `inside(x, y, z)` with water that moves as `speed(x, y, z)` says: eight particles a cell. */
  fill(inside, speed = () => [0, 0, 0], from = [0, 0, 0], to = null) {
    const { dx, rand } = this, h = dx / 2;
    const end = to || [this.nx * dx, this.ny * dx, this.nz * dx];
    for (let z = Math.floor(from[2] / h) * h; z < end[2]; z += h) {
      for (let y = Math.floor(from[1] / h) * h; y < end[1]; y += h) {
        for (let x = Math.floor(from[0] / h) * h; x < end[0]; x += h) {
          const px = x + h * (0.25 + 0.5 * rand()), py = y + h * (0.25 + 0.5 * rand()), pz = z + h * (0.25 + 0.5 * rand());
          if (!inside(px, py, pz)) continue;
          const s = speed(px, py, pz);
          this.add(px, py, pz, s[0], s[1], s[2]);
        }
      }
    }
  }

  fastest() {
    let m = 1e-6;
    for (let i = 0; i < this.count; i++) {
      const s = this.vx[i] * this.vx[i] + this.vy[i] * this.vy[i] + this.vz[i] * this.vz[i];
      if (s > m) m = s;
    }
    return Math.sqrt(m);
  }

  /** Go on for `span` seconds, in as many steps as the fastest water asks for (`cells` a step at the most). */
  run(span, cells = 2.5) {
    const end = this.time + span, pull = Math.hypot(...this.gravity);
    let steps = 0;
    while (end - this.time > 1e-9) {
      // With the speed it falls into on the way: (v + g dt) dt = cells dx.
      const v = this.fastest(), way = cells * this.dx;
      let dt = (2 * way) / (v + Math.sqrt(v * v + 4 * pull * way));
      // A ripple of the surface's pull may not cross a cell in a step (Brackbill, Kothe and Zemach 1992).
      if (this.tension > 0) dt = Math.min(dt, Math.sqrt((this.dx ** 3) / (2 * Math.PI * this.tension)));
      const left = end - this.time;
      dt = left <= dt * 1.0001 ? left : Math.min(dt, left / 2);
      this.step(dt);
      steps++;
    }
    return steps;
  }

  step(dt) {
    this.toGrid();
    this.surface();
    if (this.tension > 0) this.calmed();
    const { gravity: g, u, v, w } = this;
    // As it was, out into the air too: a particle at the surface compares it with what comes out there.
    this.ou.set(u); this.ov.set(v); this.ow.set(w);
    this.spreadOne(this.ou, this.wu, 2); this.spreadOne(this.ov, this.wv, 2); this.spreadOne(this.ow, this.ww, 2);
    // The speeds stand half a step from the places, so that a fall is right whatever the steps are ("leapfrog").
    const pulls = (dt + (this.last || 0)) / 2;
    this.last = dt;
    for (let i = 0; i < this.n; i++) { u[i] += g[0] * pulls; v[i] += g[1] * pulls; w[i] += g[2] * pulls; }
    this.walls();
    this.pressure(dt);
    this.spread(3);
    this.walls();
    this.toParticles();
    this.move(dt);
    this.time += dt;
  }

  /** The particles' speeds onto the cells' faces. */
  toGrid() {
    const { nx, ny, nz, sy, sz, dx, x, y, z, vx, vy, vz, u, v, w, wu, wv, ww, kind, count } = this;
    u.fill(0); v.fill(0); w.fill(0); wu.fill(0); wv.fill(0); ww.fill(0); kind.fill(AIR);
    const inv = 1 / dx;
    for (let p = 0; p < count; p++) kind[((x[p] * inv) | 0) + ((y[p] * inv) | 0) * sy + ((z[p] * inv) | 0) * sz] = FLUID;
    // Along x: the faces stand at whole x and at the cells' middles in y and z; the same turned for the others.
    put(u, wu, x, y, z, vx, count, inv, 0, 0.5, 0.5, nx, ny - 1, nz - 1, sy, sz);
    put(v, wv, x, y, z, vy, count, inv, 0.5, 0, 0.5, nx - 1, ny, nz - 1, sy, sz);
    put(w, ww, x, y, z, vz, count, inv, 0.5, 0.5, 0, nx - 1, ny - 1, nz, sy, sz);
    over(u, wu); over(v, wv); over(w, ww);
  }

  /** How far each cell's middle is from the water's surface (below nought: in it), near the surface. */
  surface() {
    const { nx, ny, nz, sy, sz, dx, x, y, z, phi, count, kind } = this;
    const inv = 1 / dx, r = 0.62 * dx, far = 3 * dx;
    phi.fill(far);
    for (let p = 0; p < count; p++) {
      const gx = x[p] * inv - 0.5, gy = y[p] * inv - 0.5, gz = z[p] * inv - 0.5;
      const i0 = Math.round(gx), j0 = Math.round(gy), k0 = Math.round(gz);
      for (let k = k0 - 1; k <= k0 + 1; k++) {
        if (k < 0 || k >= nz) continue;
        for (let j = j0 - 1; j <= j0 + 1; j++) {
          if (j < 0 || j >= ny) continue;
          for (let i = i0 - 1; i <= i0 + 1; i++) {
            if (i < 0 || i >= nx) continue;
            const a = i - gx, b = j - gy, d = k - gz;
            const q = Math.sqrt(a * a + b * b + d * d) * dx - r, at = i + j * sy + k * sz;
            if (q < phi[at]) phi[at] = q;
          }
        }
      }
    }
    // Deep in the water the nearest particle is near and says nothing of the surface: a cell whose six neighbours are all
    // water is in it by half a cell at the least.
    for (let k = 0; k < nz; k++) for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) {
      const at = i + j * sy + k * sz;
      if (kind[at] !== FLUID) { if (phi[at] < 0) phi[at] = 0.02 * dx; continue; }
      const deep = (i === 0 || kind[at - 1]) && (i === nx - 1 || kind[at + 1]) && (j === 0 || kind[at - sy]) &&
        (j < ny - 1 && kind[at + sy]) && (k === 0 || kind[at - sz]) && (k === nz - 1 || kind[at + sz]);
      if (deep) phi[at] = Math.min(phi[at], -0.5 * dx);
      else if (phi[at] > -0.05 * dx) phi[at] = -0.05 * dx;
    }
  }

  /** The distances without their grain, for the curvature: three looks at the six neighbours, near the surface only. */
  calmed() {
    const { nx, ny, nz, sy, sz, phi, dx } = this;
    let a = this.calm || (this.calm = new Float32Array(this.n)), b = this.calm2 || (this.calm2 = new Float32Array(this.n));
    a.set(phi); b.set(phi);
    for (let round = 0; round < 3; round++) {
      for (let k = 1; k < nz - 1; k++) for (let j = 1; j < ny - 1; j++) for (let i = 1; i < nx - 1; i++) {
        const at = i + j * sy + k * sz;
        if (phi[at] > 2.5 * dx || phi[at] < -1.5 * dx) continue;
        b[at] = 0.4 * a[at] + 0.1 * (a[at - 1] + a[at + 1] + a[at - sy] + a[at + sy] + a[at - sz] + a[at + sz]);
      }
      [a, b] = [b, a];
    }
    this.calm = a; this.calm2 = b;
  }

  walls() {
    const { nx, ny, nz, sy, sz, u, v, w, open } = this;
    for (let k = 0; k <= nz; k++) for (let j = 0; j <= ny; j++) {
      const at = j * sy + k * sz;
      if (open) continue;
      u[at] = 0; u[at + nx] = 0;
    }
    if (!open) for (let j = 0; j <= ny; j++) for (let i = 0; i <= nx; i++) { w[i + j * sy] = 0; w[i + j * sy + nz * sz] = 0; }
    for (let k = 0; k <= nz; k++) for (let i = 0; i <= nx; i++) if (!open || v[i + k * sz] < 0) v[i + k * sz] = open ? v[i + k * sz] : 0;
  }

  /** How bent the surface is at a cell, 1/m: the divergence of its normal, on distances with the grain taken out. */
  curvature(at) {
    const { calm: phi, sy, sz, dx, n } = this;
    const c = phi[at], j = at % sz;
    const xm = at > 0 ? phi[at - 1] : c, xp = phi[at + 1], ym = j >= sy ? phi[at - sy] : c, yp = phi[at + sy];
    const zm = at >= sz ? phi[at - sz] : c, zp = at + sz < n ? phi[at + sz] : c;
    const k = (xm + xp + ym + yp + zm + zp - 6 * c) / (dx * dx);
    const most = 1 / dx;
    return k > most ? most : k < -most ? -most : k;
  }

  /** The pressure that keeps the water from being squeezed together. */
  pressure(dt) {
    const { nx, ny, nz, sy, sz, dx, kind, phi, u, v, w, row, open } = this;
    let m = 0;
    if (!this.cells || this.cells.length < 1024) this.cells = new Int32Array(1 << 18);
    for (let k = 0; k < nz; k++) for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) {
      const at = i + j * sy + k * sz;
      if (kind[at] !== FLUID) { row[at] = -1; continue; }
      if (m === this.cells.length) { const b = new Int32Array(m * 2); b.set(this.cells); this.cells = b; }
      this.cells[m] = at;
      row[at] = m++;
    }
    const cells = this.cells;
    if (!this.ad || this.ad.length < m) {
      const r = Math.ceil(m * 1.3);
      for (const a of ['ad', 'ax', 'ay', 'az', 'rhs', 'pr', 'q', 'zz', 's', 'as']) this[a] = new Float32Array(r);
      for (const a of ['bx', 'by', 'bz']) this[a] = new Int32Array(r);
    }
    const { ad, ax, ay, az, bx, by, bz, rhs, pr, q, zz, s, as } = this;
    const scale = dt / (dx * dx), inv = 1 / dx, sigma = this.tension;
    // One neighbour: water, air (its pressure is the surface's pull, taken at the surface) or wall.
    const side = (at, r, to, wall) => {
      if (wall) return;
      if (kind[to] === FLUID) { ad[r] += scale; return; }
      const a = phi[at], b = phi[to];
      const theta = Math.max(0.05, Math.min(1, a / (a - b)));
      ad[r] += scale / theta;
      if (sigma > 0) rhs[r] += (scale / theta) * sigma * (theta * this.curvature(to) + (1 - theta) * this.curvature(at));
    };
    for (let r = 0; r < m; r++) {
      const at = cells[r], i = at % sy, k = (at / sz) | 0, j = ((at - k * sz) / sy) | 0;
      ad[r] = 0;
      rhs[r] = -inv * (u[at + 1] - u[at] + v[at + sy] - v[at] + w[at + sz] - w[at]);
      side(at, r, at - 1, i === 0 && !open); side(at, r, at + 1, i === nx - 1 && !open);
      side(at, r, at - sy, j === 0 && !open); side(at, r, at + sy, false);
      side(at, r, at - sz, k === 0 && !open); side(at, r, at + sz, k === nz - 1 && !open);
      const px = i < nx - 1 ? row[at + 1] : -1, py = j < ny - 1 ? row[at + sy] : -1, pz = k < nz - 1 ? row[at + sz] : -1;
      ax[r] = px >= 0 ? -scale : 0; ay[r] = py >= 0 ? -scale : 0; az[r] = pz >= 0 ? -scale : 0;
      bx[r] = px; by[r] = py; bz[r] = pz;
      pr[r] = this.p[at];
    }
    // The factor (modified incomplete Cholesky, tau 0.97).
    for (let r = 0; r < m; r++) {
      const at = cells[r], i = at % sy, k = (at / sz) | 0, j = ((at - k * sz) / sy) | 0;
      const l = i > 0 ? row[at - 1] : -1, d = j > 0 ? row[at - sy] : -1, b = k > 0 ? row[at - sz] : -1;
      let e = ad[r];
      if (l >= 0) { const a = ax[l] * q[l]; e -= a * a + 0.97 * ax[l] * (ay[l] + az[l]) * q[l] * q[l]; }
      if (d >= 0) { const a = ay[d] * q[d]; e -= a * a + 0.97 * ay[d] * (ax[d] + az[d]) * q[d] * q[d]; }
      if (b >= 0) { const a = az[b] * q[b]; e -= a * a + 0.97 * az[b] * (ax[b] + ay[b]) * q[b] * q[b]; }
      if (e < 0.25 * ad[r]) e = ad[r];
      q[r] = 1 / Math.sqrt(e + 1e-30);
    }
    const times = (a, out) => {
      for (let r = 0; r < m; r++) out[r] = ad[r] * a[r];
      for (let r = 0; r < m; r++) {
        const o = a[r];
        let t = bx[r]; if (t >= 0) { out[r] += ax[r] * a[t]; out[t] += ax[r] * o; }
        t = by[r]; if (t >= 0) { out[r] += ay[r] * a[t]; out[t] += ay[r] * o; }
        t = bz[r]; if (t >= 0) { out[r] += az[r] * a[t]; out[t] += az[r] * o; }
      }
    };
    const solve = (a, out) => {
      for (let r = 0; r < m; r++) out[r] = a[r];
      for (let r = 0; r < m; r++) {
        const t = (out[r] *= q[r]);
        let e = bx[r]; if (e >= 0) out[e] -= ax[r] * q[r] * t;
        e = by[r]; if (e >= 0) out[e] -= ay[r] * q[r] * t;
        e = bz[r]; if (e >= 0) out[e] -= az[r] * q[r] * t;
      }
      for (let r = m - 1; r >= 0; r--) {
        let t = out[r];
        let e = bx[r]; if (e >= 0) t -= ax[r] * q[r] * out[e];
        e = by[r]; if (e >= 0) t -= ay[r] * q[r] * out[e];
        e = bz[r]; if (e >= 0) t -= az[r] * q[r] * out[e];
        out[r] = t * q[r];
      }
    };
    times(pr, as);
    let most = 0, want = 0;
    for (let r = 0; r < m; r++) { want = Math.max(want, Math.abs(rhs[r])); rhs[r] -= as[r]; most = Math.max(most, Math.abs(rhs[r])); }
    want = Math.max(want * 1e-4, 1e-3);
    let n = 0;
    if (most > want) {
      solve(rhs, zz);
      s.set(zz.subarray(0, m));
      let old = 0;
      for (let r = 0; r < m; r++) old += rhs[r] * zz[r];
      for (; n < 200; n++) {
        times(s, as);
        let sas = 0;
        for (let r = 0; r < m; r++) sas += s[r] * as[r];
        const alpha = old / sas;
        most = 0;
        for (let r = 0; r < m; r++) {
          pr[r] += alpha * s[r];
          const e = (rhs[r] -= alpha * as[r]);
          if (e > most) most = e; else if (-e > most) most = -e;
        }
        if (most <= want) break;
        solve(rhs, zz);
        let now = 0;
        for (let r = 0; r < m; r++) now += rhs[r] * zz[r];
        const beta = now / old;
        old = now;
        for (let r = 0; r < m; r++) s[r] = zz[r] + beta * s[r];
      }
    }
    this.stats = { cells: m, rounds: n, left: most };
    this.p.fill(0);
    for (let r = 0; r < m; r++) this.p[cells[r]] = pr[r];
    // And its push on the faces. A face counts as known only when it borders on water.
    const p = this.p, by2 = dt * inv;
    this.wu.fill(0); this.wv.fill(0); this.ww.fill(0);
    const face = (f, known, at, a, b) => {
      // From cell a to cell b; one of them is water.
      const fa = kind[a] === FLUID, fb = kind[b] === FLUID;
      if (!fa && !fb) return;
      known[at] = 1;
      if (fa && fb) { f[at] -= by2 * (p[b] - p[a]); return; }
      const i = fa ? a : b, o = fa ? b : a;
      const theta = Math.max(0.05, Math.min(1, phi[i] / (phi[i] - phi[o])));
      const pull = sigma > 0 ? sigma * (theta * this.curvature(o) + (1 - theta) * this.curvature(i)) : 0;
      const d = (pull - p[i]) / theta;
      f[at] -= by2 * (fa ? d : -d);
    };
    for (let k = 0; k < nz; k++) for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) {
      const at = i + j * sy + k * sz;
      if (i > 0) face(u, this.wu, at, at - 1, at); else if (kind[at] === FLUID) this.wu[at] = 1;
      if (j > 0) face(v, this.wv, at, at - sy, at); else if (kind[at] === FLUID) this.wv[at] = 1;
      if (k > 0) face(w, this.ww, at, at - sz, at); else if (kind[at] === FLUID) this.ww[at] = 1;
      if (i === nx - 1 && kind[at] === FLUID) this.wu[at + 1] = 1;
      if (k === nz - 1 && kind[at] === FLUID) this.ww[at + sz] = 1;
    }
  }

  /** The speeds a few cells out into the air, so that what flies there reads something. */
  spread(layers) {
    this.spreadOne(this.u, this.wu, layers);
    this.spreadOne(this.v, this.wv, layers);
    this.spreadOne(this.w, this.ww, layers);
  }

  spreadOne(f, known, layers) {
    const { nx, ny, nz, sy, sz } = this;
    if (!this.edge) this.edge = new Int32Array(1 << 20);
    let edge = this.edge;
    for (let l = 1; l <= layers; l++) {
      let m = 0;
      for (let k = 1; k < nz; k++) for (let j = 1; j < ny; j++) for (let i = 1; i < nx; i++) {
        const at = i + j * sy + k * sz;
        if (known[at] !== 0) continue;
        let s = 0, n = 0;
        if (known[at - 1] === l) { s += f[at - 1]; n++; } if (known[at + 1] === l) { s += f[at + 1]; n++; }
        if (known[at - sy] === l) { s += f[at - sy]; n++; } if (known[at + sy] === l) { s += f[at + sy]; n++; }
        if (known[at - sz] === l) { s += f[at - sz]; n++; } if (known[at + sz] === l) { s += f[at + sz]; n++; }
        if (n === 0) continue;
        f[at] = s / n;
        if (m === edge.length) { const b = new Int32Array(m * 2); b.set(edge); edge = this.edge = b; }
        edge[m++] = at;
      }
      for (let e = 0; e < m; e++) known[edge[e]] = l + 1;
    }
  }

  /** The grid's speeds back to the particles. */
  toParticles() {
    const { nx, ny, nz, dx, x, y, z, vx, vy, vz, u, v, w, ou, ov, ow, count, sy, sz, flip } = this, inv = 1 / dx;
    take(u, ou, x, y, z, vx, count, inv, 0, 0.5, 0.5, nx, ny - 1, nz - 1, sy, sz, flip);
    take(v, ov, x, y, z, vy, count, inv, 0.5, 0, 0.5, nx - 1, ny, nz - 1, sy, sz, flip);
    take(w, ow, x, y, z, vz, count, inv, 0.5, 0.5, 0, nx - 1, ny - 1, nz, sy, sz, flip);
  }

  speedAt(px, py, pz, out) {
    const { nx, ny, nz, dx, u, v, w } = this, inv = 1 / dx;
    const gx = px * inv, gy = py * inv, gz = pz * inv;
    out[0] = this.one(u, gx, gy - 0.5, gz - 0.5, nx, ny - 1, nz - 1);
    out[1] = this.one(v, gx - 0.5, gy, gz - 0.5, nx - 1, ny, nz - 1);
    out[2] = this.one(w, gx - 0.5, gy - 0.5, gz, nx - 1, ny - 1, nz);
  }

  one(f, a, b, d, ma, mb, md) {
    const { sy, sz } = this;
    a = a < 0 ? 0 : a > ma - 1e-3 ? ma - 1e-3 : a;
    b = b < 0 ? 0 : b > mb - 1e-3 ? mb - 1e-3 : b;
    d = d < 0 ? 0 : d > md - 1e-3 ? md - 1e-3 : d;
    const i = a | 0, j = b | 0, k = d | 0, at = i + j * sy + k * sz;
    const fa = a - i, fb = b - j, a0 = 1 - fa, b0 = 1 - fb;
    return (1 - (d - k)) * (b0 * (a0 * f[at] + fa * f[at + 1]) + fb * (a0 * f[at + sy] + fa * f[at + sy + 1])) +
      (d - k) * (b0 * (a0 * f[at + sz] + fa * f[at + sz + 1]) + fb * (a0 * f[at + sz + sy] + fa * f[at + sz + sy + 1]));
  }

  /** Move the particles, by the speed half a step on. */
  move(dt) {
    const { nx, ny, nz, dx, x, y, z } = this, e = 0.02 * dx, a = [0, 0, 0];
    const lx = nx * dx - e, ly = ny * dx - e, lz = nz * dx - e;
    let to = 0;
    for (let p = 0; p < this.count; p++) {
      this.speedAt(x[p], y[p], z[p], a);
      this.speedAt(x[p] + 0.5 * dt * a[0], y[p] + 0.5 * dt * a[1], z[p] + 0.5 * dt * a[2], a);
      let px = x[p] + dt * a[0], py = y[p] + dt * a[1], pz = z[p] + dt * a[2];
      // Out at the top is gone. The walls hold.
      if (py > ly || (this.open && (px < e || px > lx || pz < e || pz > lz || py < e))) continue;
      px = px < e ? e : px > lx ? lx : px; py = py < e ? e : py; pz = pz < e ? e : pz > lz ? lz : pz;
      if (to !== p) {
        this.vx[to] = this.vx[p]; this.vy[to] = this.vy[p]; this.vz[to] = this.vz[p];
        this.name[to] = this.name[p];
      }
      x[to] = px; y[to] = py; z[to] = pz;
      to++;
    }
    this.count = to;
  }
}

module.exports = { Water, chance, FLUID, AIR };
