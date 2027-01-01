// The body between the legs, plain as a shop's mannequin (the rule: no such detail in any shape; docs/design/bodies-from-bones.md). The makers'
// bodies have a fold or a small mound there, a few millimetres high, which swimwear would show too: it lies on the same points. Here the
// places inside a field round the middle are laid anew as a thin sheet would lie that is held, with its slope, by the body round it.
'use strict';

/** The field on MakeHuman's body as it was made, decimetres: this far to either side, from under the body up to here, its front and its
 * underside back to here. The sheet is held by all that lies outside. */
const FIELD = { wide: 0.40, top: 0.42, low: -0.60, back: -0.22 };
/** How many times each place is laid by its neighbours: more changes nothing any more. */
const ROUNDS = 3000;

/** `P`: the body's places ([x, y, z], any unit); `raw`: MakeHuman's own, decimetres; `faces`: the body's, each a list of points. New places. */
function plainFront(P, raw, faces) {
  const inside = (v) => Math.abs(raw[v][0]) < FIELD.wide && raw[v][1] < FIELD.top && raw[v][1] > FIELD.low && raw[v][2] > FIELD.back;
  const beside = new Map(), join = (a, b) => (beside.get(a) || beside.set(a, new Set()).get(a)).add(b);
  for (const f of faces) f.forEach((a, i) => { const b = f[(i + 1) % f.length]; join(a, b); join(b, a); });
  const free = [...beside.keys()].filter(inside), near = [...new Set(free.flatMap((v) => [v, ...beside.get(v)]))];
  const all = [...new Set(near.flatMap((v) => [v, ...beside.get(v)]))], slot = new Map(all.map((v, i) => [v, i]));
  // The places, and how far each of `near` lies off the middle of those beside it, weighed by how near they lay on MakeHuman's body.
  const at = Float64Array.from(all.flatMap((v) => P[v])), bend = new Float64Array(at.length);
  const pull = new Map(near.map((v) => { const l = [...beside.get(v)].map((w) => [w, 1 / Math.max(1e-3, Math.hypot(...raw[w].map((x, k) => x - raw[v][k])))]), sum = l.reduce((t, [, h]) => t + h, 0); return [v, l.map(([w, h]) => [slot.get(w) * 3, h / sum])]; }));
  const laid = (l) => [Int32Array.from(l, (v) => slot.get(v) * 3), l.map((v) => Int32Array.from(pull.get(v), (x) => x[0])), l.map((v) => Float64Array.from(pull.get(v), (x) => x[1]))];
  const [n, nw, nh] = laid(near), [f, fw, fh] = laid(free);
  const off = (from, i, w, h, k) => { let t = from[i + k]; for (let j = 0; j < w.length; j++) t -= from[w[j] + k] * h[j]; return t; };
  for (let round = 0; round < ROUNDS; round++) {
    for (let i = 0; i < n.length; i++) for (let k = 0; k < 3; k++) bend[n[i] + k] = off(at, n[i], nw[i], nh[i], k);
    for (let i = 0; i < f.length; i++) for (let k = 0; k < 3; k++) at[f[i] + k] -= 0.4 * off(bend, f[i], fw[i], fh[i], k);
  }
  const out = P.slice();
  free.forEach((v, i) => { out[v] = [at[f[i]], at[f[i] + 1], at[f[i] + 2]]; });
  return out;
}

module.exports = { plainFront, FIELD };
