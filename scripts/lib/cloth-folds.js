// HOW A GARMENT HANGS, WORKED OUT ONCE (bodies from bones, 2026-12-25; docs/design/bodies-from-bones.md, "Folds in
// cloth"). Called by scripts/gen-cloth-folds.js.
//
// MakeHuman's jeans have their folds in a relief picture; several of its shirts have none and looked like one smooth
// sheet. So the cloth is let hang here: the garment's own surface is cut into pieces of a few millimetres, its cloth made
// a little larger than that surface, the arms let down from the pose it was modelled in, and then it falls under its own
// weight between the body and how far it may stand off. Where there is too much cloth it folds, as cloth does: under the
// arms, over the waist, across the back. This is the method of Mueller and Chentanez 2010, "Wrinkle Meshes", worked out
// once for somebody standing; the folds then go with the cloth like the jeans' own.
//
// WHAT COMES OUT is a picture over the garment's texture coordinates: how the folds lean the surface (as the shader reads
// a normal map, assets/shaders/pbr/90-fragment-main.wgsl), and how much light gets into them.
//
// Only +, -, *, / and square roots after the arms' one turn, in one fixed order: the same numbers on every computer.

'use strict';

const add = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const mul = (a, k) => [a[0] * k, a[1] * k, a[2] * k];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const len = (a) => Math.sqrt(dot(a, a));
const unit = (a) => mul(a, 1 / (len(a) || 1));
const mix = (w, a, b, c) => add(add(mul(a, w[0]), mul(b, w[1])), mul(c, w[2]));

/** Each point's normal: its triangles' own, by their areas. */
function normals(P, tris) {
  const N = P.map(() => [0, 0, 0]);
  for (const [a, b, c] of tris) {
    const n = cross(sub(P[b], P[a]), sub(P[c], P[a]));
    for (const i of [a, b, c]) N[i] = add(N[i], n);
  }
  return N.map(unit);
}

/** Cut every triangle into `n` x `n`: { points: [{ tri corners, weights }], tris: [{ of, v: [3 points], w: [3 weights] }] }, one point for each place. */
function cut(tris, n) {
  const at = new Map();
  const points = [];
  const fine = [];
  tris.forEach((t, of) => {
    const point = (i, j) => {
      const w = [n - i - j, i, j];
      const used = [0, 1, 2].filter((k) => w[k]).map((k) => [t[k], w[k]]).sort((a, b) => a[0] - b[0]);
      const key = used.length === 3 ? null : used.map((u) => u.join(':')).join('|');
      if (key !== null && at.has(key)) return at.get(key);
      points.push({ t, w: w.map((x) => x / n) });
      if (key !== null) at.set(key, points.length - 1);
      return points.length - 1;
    };
    const rows = Array.from({ length: n + 1 }, (_, j) => Array.from({ length: n + 1 - j }, (__, i) => point(i, j)));
    const corner = (i, j) => ({ v: rows[j][i], w: [(n - i - j) / n, i / n, j / n] });
    const put = (...c) => fine.push({ of, v: c.map((x) => x.v), w: c.map((x) => x.w) });
    for (let j = 0; j < n; j++) {
      for (let i = 0; i < n - j; i++) {
        put(corner(i, j), corner(i + 1, j), corner(i, j + 1));
        if (i < n - j - 1) put(corner(i + 1, j), corner(i + 1, j + 1), corner(i, j + 1));
      }
    }
  });
  return { points, tris: fine };
}

/** A point on the round surface the triangle stands for (Boubekeur and Alexa 2008, "Phong Tessellation"). */
function onSurface(P, N, { t, w }) {
  const flat = mix(w, P[t[0]], P[t[1]], P[t[2]]);
  const [a, b, c] = t.map((i) => sub(flat, mul(N[i], dot(sub(flat, P[i]), N[i]))));
  return add(mul(flat, 0.25), mul(mix(w, a, b, c), 0.75));
}

/**
 * Let a piece of cloth hang. `made`: its points as it was cut (metres), `worn`: the same as the body holds it now, `tris`:
 * its triangles over them. `cloth`: { cut, round, long, weight, stiff, inside_mm, room_mm, slide_mm, steps }: how many pieces a
 * triangle's side is cut into; how much more cloth there is round the body and along it (shares); how heavily it hangs; how much it stands up to
 * being bent (0 to 1); how far in and out from the worn surface and how far along it a point may go. `neck`: a height
 * above which rims near the middle hold still (a collar). Returns { points, tris, smooth, hung, off } with `off` how far each stands off.
 */
function hang(made, worn, tris, cloth, neck = Infinity) {
  const Nm = normals(made, tris);
  const Nw = normals(worn, tris);
  const fine = cut(tris, cloth.cut);
  const m = fine.points.length;
  const rest = fine.points.map((p) => onSurface(made, Nm, p));
  const smooth = fine.points.map((p) => onSurface(worn, Nw, p));
  const N = new Float64Array(m * 3);
  const S = new Float64Array(m * 3);
  const X = new Float64Array(m * 3);
  // A hair's breadth of unevenness, or a perfectly even cloth would not know which way to fold.
  let seed = 7;
  const chance = () => (seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff) / 0x7fffffff - 0.5;
  fine.points.forEach(({ t, w }, i) => {
    const n = unit(mix(w, Nw[t[0]], Nw[t[1]], Nw[t[2]]));
    const r = chance() * 0.002;
    for (let k = 0; k < 3; k++) {
      N[i * 3 + k] = n[k];
      S[i * 3 + k] = smooth[i][k];
      X[i * 3 + k] = smooth[i][k] + n[k] * r;
    }
  });
  // What holds the cloth together: each edge keeps its length, and the two corners across an edge theirs, more weakly.
  const edges = new Map();
  for (const { v } of fine.tris) {
    for (let k = 0; k < 3; k++) {
      const [a, b, c] = [v[k], v[(k + 1) % 3], v[(k + 2) % 3]];
      const key = Math.min(a, b) * m + Math.max(a, b);
      if (edges.has(key)) edges.get(key).push(c);
      else edges.set(key, [Math.min(a, b), Math.max(a, b), c]);
    }
  }
  const size = (a, b) => {
    const d = sub(rest[a], rest[b]);
    const l = len(d) || 1e-9;
    const up = (d[1] / l) * (d[1] / l);
    return l * (1 + cloth.round * (1 - up) + cloth.long * up);
  };
  const pull = { a: [], b: [], l: [] };
  const bend = { a: [], b: [], l: [] };
  const rim = new Set();
  for (const [a, b, c, d] of edges.values()) {
    pull.a.push(a); pull.b.push(b); pull.l.push(size(a, b));
    if (d === undefined) { rim.add(a); rim.add(b); } else { bend.a.push(c); bend.b.push(d); bend.l.push(size(c, d)); }
  }
  const collar = [...rim].filter((i) => Math.abs(smooth[i][0]) < 0.13 && smooth[i][1] > neck).filter((_, k) => k % 3 === 0).map((i) => smooth[i]);
  const slide = smooth.map((p) => Math.min(cloth.slide_mm * 0.001, 0.001 + 0.25 * collar.reduce((d, q) => Math.min(d, len(sub(p, q))), 9)));

  const keep = ({ a, b, l }, stretched, pressed) => {
    for (let e = 0; e < a.length; e++) {
      const i = a[e] * 3, j = b[e] * 3;
      const x = X[j] - X[i], y = X[j + 1] - X[i + 1], z = X[j + 2] - X[i + 2];
      const d = Math.sqrt(x * x + y * y + z * z) || 1e-9;
      const f = ((d - l[e]) / d) * 0.5 * (d > l[e] ? stretched : pressed);
      X[i] += x * f; X[i + 1] += y * f; X[i + 2] += z * f;
      X[j] -= x * f; X[j + 1] -= y * f; X[j + 2] -= z * f;
    }
  };
  const [inside, room] = [cloth.inside_mm * 0.001, cloth.room_mm * 0.001];
  const go = new Float64Array(m * 3);
  const was = new Float64Array(m * 3);
  const off = new Float64Array(m);
  for (let step = 0; step < cloth.steps; step++) {
    was.set(X);
    for (let i = 0; i < m * 3; i++) X[i] += go[i] * 0.97;
    for (let i = 0; i < m; i++) X[i * 3 + 1] -= 4e-6 * cloth.weight;
    keep(pull, 1, 0.9);
    keep(bend, 1, cloth.stiff);
    for (let i = 0; i < m; i++) {
      const o = i * 3;
      const [x, y, z] = [X[o] - S[o], X[o + 1] - S[o + 1], X[o + 2] - S[o + 2]];
      const d = x * N[o] + y * N[o + 1] + z * N[o + 2];
      const [tx, ty, tz] = [x - d * N[o], y - d * N[o + 1], z - d * N[o + 2]];
      const l = Math.sqrt(tx * tx + ty * ty + tz * tz);
      const f = l > slide[i] ? slide[i] / l : 1;
      off[i] = Math.max(-inside, Math.min(room, d));
      X[o] = S[o] + tx * f + off[i] * N[o];
      X[o + 1] = S[o + 1] + ty * f + off[i] * N[o + 1];
      X[o + 2] = S[o + 2] + tz * f + off[i] * N[o + 2];
    }
    for (let i = 0; i < m * 3; i++) go[i] = X[i] - was[i];
  }
  const hung = smooth.map((_, i) => [X[i * 3], X[i * 3 + 1], X[i * 3 + 2]]);
  return { points: fine.points, tris: fine.tris, smooth, hung, off, edges: pull, Nw };
}

/** How much of the light from all round gets in at each point: less where it lies deeper than the cloth about it. */
function openness(piece) {
  let round = Float64Array.from(piece.off);
  const { a, b } = piece.edges;
  for (let pass = 0; pass < 10; pass++) {
    const sum = Float64Array.from(round);
    const n = new Float64Array(round.length).fill(1);
    for (let e = 0; e < a.length; e++) {
      sum[a[e]] += round[b[e]]; n[a[e]]++;
      sum[b[e]] += round[a[e]]; n[b[e]]++;
    }
    round = sum.map((s, i) => s / n[i]);
  }
  return piece.off.map((d, i) => 1 - 0.3 * Math.min(1, Math.max(0, (round[i] - d) / 0.006)));
}

/**
 * Lay a hung piece's folds into `out` ({ px, lean: Float32Array px*px*2, open: Float32Array px*px, on: Uint8Array }), over the
 * texture coordinates `uv` (three pairs for each of its triangles). The lean is what the shader makes a normal of with the
 * gradients of u and v on the drawn triangle: normal = lean x * grad u - lean y * grad v + the smooth normal.
 */
function lay(piece, worn, tris, uv, out) {
  const { points, tris: fine, smooth, hung, Nw } = piece;
  const flat = fine.map((f) => f.v);
  const [Ns, Nh] = [normals(smooth, flat), normals(hung, flat)];
  const open = openness(piece);
  // Each drawn triangle's own two directions over the picture.
  const frames = tris.map((t, k) => {
    const [a, b, c] = t.map((i) => worn[i]);
    const [e, f] = [sub(b, a), sub(c, a)];
    const [p, q] = [[uv[k][1][0] - uv[k][0][0], uv[k][1][1] - uv[k][0][1]], [uv[k][2][0] - uv[k][0][0], uv[k][2][1] - uv[k][0][1]]];
    const det = p[0] * q[1] - p[1] * q[0];
    if (Math.abs(det) < 1e-14) return null;
    const pu = mul(sub(mul(e, q[1]), mul(f, p[1])), 1 / det);
    const pv = mul(sub(mul(f, p[0]), mul(e, q[0])), 1 / det);
    const n = cross(pu, pv);
    const area = dot(n, n);
    const gu = mul(cross(pv, n), 1 / area);
    const gv = mul(cross(n, pu), 1 / area);
    return { pu, pv, scale: Math.max(len(gu), len(gv)) };
  });
  const { px } = out;
  for (const { of, v, w } of fine) {
    const frame = frames[of];
    if (!frame) continue;
    const at = w.map((b) => [0, 1].map((k) => (b[0] * uv[of][0][k] + b[1] * uv[of][1][k] + b[2] * uv[of][2][k]) * px - 0.5));
    const lean = v.map((i) => {
      const { t, w: b } = points[i];
      const n = unit(mix(b, Nw[t[0]], Nw[t[1]], Nw[t[2]]));
      const d = sub(mul(Nh[i], 1 / Math.max(dot(Nh[i], n), 0.2)), mul(Ns[i], 1 / Math.max(dot(Ns[i], n), 0.2)));
      const [x, y] = [dot(d, frame.pu) * frame.scale, -dot(d, frame.pv) * frame.scale];
      // (A rim folds right over; a relief picture cannot.)
      const steep = Math.max(1, Math.sqrt(x * x + y * y) / 0.9);
      return [x / steep, y / steep, open[i]];
    });
    const area = (at[1][0] - at[0][0]) * (at[2][1] - at[0][1]) - (at[1][1] - at[0][1]) * (at[2][0] - at[0][0]);
    if (Math.abs(area) < 1e-9) continue;
    const range = (k) => [Math.max(0, Math.ceil(Math.min(at[0][k], at[1][k], at[2][k]) - 0.5)), Math.min(px - 1, Math.floor(Math.max(at[0][k], at[1][k], at[2][k]) + 0.5))];
    const [x0, x1] = range(0);
    const [y0, y1] = range(1);
    // Half a texel past the triangle's edges too, so no texel between two is left out.
    const reach = 0.6 * Math.sqrt(Math.max(...[0, 1, 2].map((k) => (at[k][0] - at[(k + 1) % 3][0]) ** 2 + (at[k][1] - at[(k + 1) % 3][1]) ** 2))) / Math.abs(area);
    for (let y = y0; y <= y1; y++) {
      for (let x = x0; x <= x1; x++) {
        const b = ((x - at[0][0]) * (at[2][1] - at[0][1]) - (y - at[0][1]) * (at[2][0] - at[0][0])) / area;
        const c = ((at[1][0] - at[0][0]) * (y - at[0][1]) - (at[1][1] - at[0][1]) * (x - at[0][0])) / area;
        const a = 1 - b - c;
        if (Math.min(a, b, c) < -reach) continue;
        const [wa, wb, wc] = [a, b, c].map((q) => Math.max(q, 0) / (Math.max(a, 0) + Math.max(b, 0) + Math.max(c, 0)));
        const i = y * px + x;
        // A texel inside a triangle is that triangle's, whatever reached over to it.
        const whole = Math.min(a, b, c) >= -1e-9 ? 2 : 1;
        if (out.on[i] >= whole) continue;
        out.on[i] = whole;
        for (let k = 0; k < 2; k++) out.lean[i * 2 + k] = wa * lean[0][k] + wb * lean[1][k] + wc * lean[2][k];
        out.open[i] = wa * lean[0][2] + wb * lean[1][2] + wc * lean[2][2];
      }
    }
  }
}

/** Carry the edges of what is laid `n` texels out, so a smaller level of the picture does not mix in the blank beside it. */
function spread(out, n) {
  const { px } = out;
  for (let pass = 0; pass < n; pass++) {
    const was = Uint8Array.from(out.on);
    for (let y = 0; y < px; y++) {
      for (let x = 0; x < px; x++) {
        const i = y * px + x;
        if (was[i]) continue;
        let count = 0;
        const sum = [0, 0, 0];
        for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
          const j = (y + dy) * px + x + dx;
          if (x + dx < 0 || x + dx >= px || y + dy < 0 || y + dy >= px || !was[j]) continue;
          count++;
          sum[0] += out.lean[j * 2]; sum[1] += out.lean[j * 2 + 1]; sum[2] += out.open[j];
        }
        if (!count) continue;
        out.on[i] = 1;
        out.lean[i * 2] = sum[0] / count; out.lean[i * 2 + 1] = sum[1] / count; out.open[i] = sum[2] / count;
      }
    }
  }
}

/** An empty picture, and the finished one: RGBA, a normal map with the light that gets in as alpha. */
const blank = (px) => ({ px, lean: new Float32Array(px * px * 2), open: new Float32Array(px * px).fill(1), on: new Uint8Array(px * px) });
function picture(out) {
  const { px } = out;
  const rgba = Buffer.alloc(px * px * 4);
  const byte = (v) => Math.min(255, Math.max(0, Math.round((v * 0.5 + 0.5) * 255)));
  for (let i = 0; i < px * px; i++) {
    const [x, y] = [out.lean[i * 2], out.lean[i * 2 + 1]];
    const l = 1 / Math.sqrt(1 + x * x + y * y);
    rgba[i * 4] = byte(x * l); rgba[i * 4 + 1] = byte(y * l); rgba[i * 4 + 2] = byte(l);
    rgba[i * 4 + 3] = Math.round(out.open[i] * 255);
  }
  return rgba;
}

module.exports = { normals, cut, onSurface, hang, openness, lay, spread, blank, picture, add, sub, mul, dot, cross, len, unit };
