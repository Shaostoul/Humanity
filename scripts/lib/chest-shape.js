// A CHEST LARGER THAN MAKEHUMAN'S LARGEST (docs/design/bodies-from-bones.md, "Sizes by number"; 2026-12-31): three times their own movement
// folds the surface, so this shape is worked out as the thing itself would hang. The skin of the chest, grown, is a sack with so many litres
// more in it: it pulls where it is stretched, what is in it weighs, it lies on the ribs and the belly, its two sides touch and do not pass,
// and it folds no sharper than it must. Taken at rest, both sides alike. Plain smooth skin, as all of the chest's shapes are here.
'use strict';

const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], len = (a) => Math.hypot(...a);
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const add = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];

/** How strongly skin pulls back, how much each step evens it out, and past which angle (degrees) a fold is opened. */
const PULL = 0.05, EVEN = 0.04, FOLD = 50, STEPS = 4000, MOST_STEP_M = 0.0015;
/** How far forward the ribs and the belly are is asked on a grid of this, metres; the skin lies this much over them. */
const GRID = 0.005, LIES_M = 0.004;

/**
 * The movement from the chest slider's end on: [[base vertex, [dx, dy, dz]]], metres.
 * `body` the body's base points; `raw` the base mesh's (its two sides are mirror images); `tris` the skin of the trunk, by base vertex;
 * `most` and `least` the slider's two ends, [[vertex, delta]]; `litres` how much more is in it, `grown` how much longer its skin is, `weight` how
 * much it hangs.
 */
function larger({ body, raw, tris, most, least, litres, grown, weight }) {
  const moved = (list) => { const at = body.map((p) => [...p]); for (const [v, d] of list) at[v] = add(at[v], d); return at; };
  const full = moved(most), ribs = moved(least), far = new Map(most.map(([v, d]) => [v, len(d)])), skin = new Set(tris.flat());
  const near = new Map();
  for (const t of tris) for (let i = 0; i < 3; i++) for (const [a, b] of [[t[i], t[(i + 1) % 3]], [t[(i + 1) % 3], t[i]]]) { if (!near.has(a)) near.set(a, new Set()); near.get(a).add(b); }
  const free = new Set([...far].filter(([v, d]) => d > 0.003 && skin.has(v)).map(([v]) => v)), faces = tris.filter((t) => t.some((v) => free.has(v)));

  // How far forward the ribs and the belly are.
  const cols = 81, rows = 140, left = -0.2, low = Math.min(...[...free].map((v) => full[v][1])) - 0.25, wall = new Float64Array(cols * rows).fill(-9);
  for (const t of tris) {
    const [a, b, c] = t.map((v) => ribs[v]), d = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
    if (Math.abs(d) < 1e-12) continue;
    const span = (k, from, n) => [Math.max(Math.floor((Math.min(a[k], b[k], c[k]) - from) / GRID), 0), Math.min(Math.ceil((Math.max(a[k], b[k], c[k]) - from) / GRID), n - 1)];
    const [c1, c2] = span(0, left, cols), [r1, r2] = span(1, low, rows);
    for (let r = r1; r <= r2; r++) for (let k = c1; k <= c2; k++) {
      const x = left + k * GRID, y = low + r * GRID, u = ((x - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (y - a[1])) / d, v = ((b[0] - a[0]) * (y - a[1]) - (x - a[0]) * (b[1] - a[1])) / d;
      if (u < -1e-6 || v < -1e-6 || u + v > 1 + 1e-6) continue;
      wall[r * cols + k] = Math.max(wall[r * cols + k], a[2] + (b[2] - a[2]) * u + (c[2] - a[2]) * v);
    }
  }
  const wallAt = (x, y) => {
    const u = Math.min(Math.max((x - left) / GRID, 0), cols - 1.001), v = Math.min(Math.max((y - low) / GRID, 0), rows - 1.001), i = Math.floor(u), j = Math.floor(v), f = u - i, g = v - j, w = (a, b) => wall[b * cols + a];
    return (w(i, j) * (1 - f) + w(i + 1, j) * f) * (1 - g) + (w(i, j + 1) * (1 - f) + w(i + 1, j + 1) * f) * g;
  };

  // The sack, its points in one list: those that move first.
  const ids = [...free, ...[...new Set(faces.flat())].filter((v) => !free.has(v))], at = new Float64Array(ids.length * 3), n = free.size, place = new Map(ids.map((v, i) => [v, i]));
  ids.forEach((v, i) => full[v].forEach((x, k) => { at[i * 3 + k] = x; }));
  const F = Int32Array.from(faces.flat().map((v) => place.get(v))), hinges = new Map(), springs = [];
  faces.forEach((t, f) => { for (let i = 0; i < 3; i++) { const a = t[i], b = t[(i + 1) % 3], key = a < b ? `${a}:${b}` : `${b}:${a}`; if (!hinges.has(key)) hinges.set(key, [place.get(a), place.get(b)]); hinges.get(key).push(f, place.get(t[(i + 2) % 3])); } });
  for (const key of hinges.keys()) {
    const [a, b] = key.split(':').map(Number);
    if (free.has(a) || free.has(b)) springs.push([place.get(a), place.get(b), len(sub(full[a], full[b])) * (1 + (grown - 1) * Math.min(1, ((far.get(a) || 0) + (far.get(b) || 0)) / 0.05))]);
  }
  const folds = [...hinges.values()].filter((h) => h.length === 6), round = [...free].map((v) => [...near.get(v)].map((q) => place.get(q) ?? -1)), held = [...free].map((v) => [...near.get(v)].filter((q) => !place.has(q)).map((q) => full[q]));
  const side = [...free].map((v) => (Math.abs(raw[v][0]) > 1e-4 ? Math.sign(raw[v][0]) : 0)), lies = [...free].map((v) => LIES_M * Math.min(1, far.get(v) / 0.02)), top = Math.max(...[...free].map((v) => full[v][1]));
  const force = new Float64Array(ids.length * 3), normal = new Float64Array(faces.length * 3), sharp = new Float64Array(ids.length), sum = new Float64Array(n * 3);
  const volume = () => { let v = 0; for (let f = 0; f < F.length; f += 3) { const a = F[f] * 3, b = F[f + 1] * 3, c = F[f + 2] * 3; v += (at[a] * (at[b + 1] * at[c + 2] - at[b + 2] * at[c + 1]) - at[a + 1] * (at[b] * at[c + 2] - at[b + 2] * at[c]) + at[a + 2] * (at[b] * at[c + 1] - at[b + 1] * at[c])) / 6; } return v; };
  const was = volume(), LAST = 400;
  let press = 0;
  for (let step = 0; step < STEPS; step++) {
    const ramp = Math.min(1, step / (STEPS * 0.5));
    press = Math.max(-40, Math.min(40, press + (litres * 0.001 * ramp - (volume() - was)) * 8));
    force.fill(0);
    sharp.fill(0);
    for (const [a, b, rest] of springs) {
      const d = [at[b * 3] - at[a * 3], at[b * 3 + 1] - at[a * 3 + 1], at[b * 3 + 2] - at[a * 3 + 2]], long = len(d) || 1e-9, x = long - rest, w = (x > 0 ? PULL * (1 + 4 * x / rest) : PULL * 0.3) * x / long;
      for (let k = 0; k < 3; k++) { force[a * 3 + k] += w * d[k]; force[b * 3 + k] -= w * d[k]; }
    }
    for (let f = 0; f < F.length; f += 3) {
      const a = F[f] * 3, b = F[f + 1] * 3, c = F[f + 2] * 3, e0 = at[b] - at[a], e1 = at[b + 1] - at[a + 1], e2 = at[b + 2] - at[a + 2], h0 = at[c] - at[a], h1 = at[c + 1] - at[a + 1], h2 = at[c + 2] - at[a + 2];
      const x = e1 * h2 - e2 * h1, y = e2 * h0 - e0 * h2, z = e0 * h1 - e1 * h0, l = Math.hypot(x, y, z) || 1, p = (press + weight * ramp * (top - (at[a + 1] + at[b + 1] + at[c + 1]) / 3)) / 6;
      normal[f] = x / l; normal[f + 1] = y / l; normal[f + 2] = z / l;
      for (const i of [a, b, c]) { force[i] += x * p; force[i + 1] += y * p; force[i + 2] += z * p; }
    }
    for (const [a, b, f, c, g, d] of folds) {
      const turn = Math.acos(Math.max(-1, Math.min(1, normal[f * 3] * normal[g * 3] + normal[f * 3 + 1] * normal[g * 3 + 1] + normal[f * 3 + 2] * normal[g * 3 + 2]))) * 57.29578;
      if (turn > FOLD) for (const i of [a, b, c, d]) sharp[i] = Math.max(sharp[i], Math.min(1, (turn - FOLD) / 30));
    }
    for (let i = 0; i < n; i++) {
      const m = [0, 0, 0], many = round[i].length, even = EVEN + 0.4 * sharp[i];
      for (const q of round[i]) if (q >= 0) for (let k = 0; k < 3; k++) m[k] += at[q * 3 + k];
      for (const q of held[i]) for (let k = 0; k < 3; k++) m[k] += q[k];
      for (let k = 0; k < 3; k++) force[i * 3 + k] += (m[k] / many - at[i * 3 + k]) * even;
    }
    for (let i = 0; i < n; i++) {
      const l = Math.hypot(force[i * 3], force[i * 3 + 1], force[i * 3 + 2]), w = l > MOST_STEP_M ? MOST_STEP_M / l : 1;
      for (let k = 0; k < 3; k++) at[i * 3 + k] += force[i * 3 + k] * w;
      if (!side[i]) at[i * 3] = 0;
      else if (at[i * 3] * side[i] < 0.0015) at[i * 3] = 0.0015 * side[i];
      if (Math.abs(at[i * 3]) < 0.15) at[i * 3 + 2] = Math.max(at[i * 3 + 2], wallAt(at[i * 3], at[i * 3 + 1]) + lies[i]);
      if (step >= STEPS - LAST) for (let k = 0; k < 3; k++) sum[i * 3 + k] += at[i * 3 + k] / LAST;
    }
  }

  // Both sides alike, the whole of it.
  const key = (p, s) => p.map((x, k) => Math.round(x * (k ? 1 : s) * 2e4)).join(), twin = new Map([...free].map((v, i) => [key(raw[v], 1), i])), there = full.map((p) => [...p]);
  [...free].forEach((v, i) => { const j = twin.get(key(raw[v], -1)) ?? i; there[v] = [0, 1, 2].map((k) => (sum[i * 3 + k] + (k ? 1 : j === i ? 1 : -1) * sum[j * 3 + k]) / 2); });
  const out = new Map([...free].map((v) => [v, sub(there[v], full[v])]));
  // The mesh's helpers near it, which clothes are sewn to, go with the face each lies on.
  for (const [v, d] of far) {
    if (d <= 0.003 || skin.has(v)) continue;
    let best = null;
    for (const t of faces) {
      const [a, b, c] = t.map((i) => full[i]), e = sub(b, a), h = sub(c, a), r = sub(full[v], a), nn = cross(e, h), l = dot(nn, nn) || 1e-12, u = dot(cross(r, h), nn) / l, w = dot(cross(e, r), nn) / l;
      let s = [1 - u - w, u, w].map((x) => Math.max(0, x)); const all = s[0] + s[1] + s[2]; s = s.map((x) => x / all);
      const p = [0, 1, 2].map((k) => a[k] * s[0] + b[k] * s[1] + c[k] * s[2]), m = len(sub(full[v], p));
      if (!best || m < best.m) best = { m, t, s, high: dot(sub(full[v], p), nn) / Math.sqrt(l) };
    }
    const [a, b, c] = best.t.map((i) => there[i]), nn = cross(sub(b, a), sub(c, a)), l = len(nn) || 1;
    out.set(v, sub([0, 1, 2].map((k) => a[k] * best.s[0] + b[k] * best.s[1] + c[k] * best.s[2] + nn[k] / l * best.high), full[v]));
  }
  return [...out].sort((a, b) => a[0] - b[0]);
}

module.exports = { larger };
