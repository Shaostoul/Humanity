// Poses our body like a source: turns, lengths and thicknesses of the bones, both sides alike, by least squares on the nearest places.
'use strict';
const T = require('./template.js');
const NB = 13380, J = T.joints, ji = (n) => J.indexOf(n);
const CHILD = {
  spine05: 'spine03',
  spine03: 'spine01',
  spine01: 'neck01',
  'clavicle.L': 'upperarm01.L',
  'upperarm01.L': 'lowerarm01.L',
  'lowerarm01.L': 'wrist.L',
  neck01: 'neck03',
  neck03: 'head',
  'upperleg01.L': 'lowerleg01.L',
  'lowerleg01.L': 'foot.L' };
for (const k of Object.keys(CHILD)) if (k.endsWith('.L')) CHILD[k.replace('.L', '.R')] = CHILD[k].replace('.L', '.R');
const PARAM = [['s'], ['ty'], ['tz'], ['hip']]; // global size, place, and how wide the hips stand
for (const b of ['spine05', 'spine03', 'spine01', 'neck01', 'head']) PARAM.push([b, 'rx']);
for (const b of ['clavicle.L', 'upperarm01.L', 'lowerarm01.L', 'wrist.L', 'upperleg01.L', 'lowerleg01.L', 'foot.L'])
  for (const k of ['rx', 'ry', 'rz']) PARAM.push([b, k]);
for (const b of ['spine05', 'spine03', 'spine01', 'clavicle.L', 'upperarm01.L', 'lowerarm01.L', 'neck01', 'upperleg01.L', 'lowerleg01.L']) { PARAM.push([b, 'l']); if (!/clav/.test(b)) PARAM.push([b, 't']); }
const mul = (a, b) => {
    const r = new Array(9).fill(0);
    for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) for (let k = 0; k < 3; k++) r[i * 3 + j] += a[i * 3 + k] * b[k * 3 + j];
    return r;
  },
  ap = (m, v) => [0, 1, 2].map((i) => m[i * 3] * v[0] + m[i * 3 + 1] * v[1] + m[i * 3 + 2] * v[2]);
const rot = (x, y, z) => {
  const a = Math.hypot(x, y, z);
  if (a < 1e-12) return [1, 0, 0, 0, 1, 0, 0, 0, 1];
  const c = Math.cos(a), s = Math.sin(a), u = [x / a, y / a, z / a], t = 1 - c;
  return [
    c + u[0] * u[0] * t,
    u[0] * u[1] * t - u[2] * s,
    u[0] * u[2] * t + u[1] * s,
    u[1] * u[0] * t + u[2] * s,
    c + u[1] * u[1] * t,
    u[1] * u[2] * t - u[0] * s,
    u[2] * u[0] * t - u[1] * s,
    u[2] * u[1] * t + u[0] * s,
    c + u[2] * u[2] * t];
};
/** Each bone's turn and place for these values: y = A x + b. `plain`: no thickness of its own (for the way back). */
function bones(at, v, plain) {
  const val = {};
  PARAM.forEach((p, i) => { (val[p[0]] ||= {})[p[1] || 'v'] = v[i]; });
  const s = Math.exp(val.s.v), out = [];
  J.forEach((n, j) => {
    const L = n.endsWith('.R') ? n.replace('.R', '.L') : n, q = val[L] || {}, m = n.endsWith('.R') ? -1 : 1;
    let R = rot(q.rx || 0, (q.ry || 0) * m, (q.rz || 0) * m);
    const par = T.parents[j];
    const c = CHILD[n];
    let S = [s, 0, 0, 0, s, 0, 0, 0, s];
    if (c && (q.l || q.t)) {
      const a = at[ji(c)].map((x, k) => x - at[j][k]),
        l = Math.hypot(...a),
        u = a.map((x) => x / l),
        ls = s * Math.exp(q.l || 0),
        ts = plain ? s : s * Math.exp(q.t || 0);
      S = [0, 1, 2].flatMap((r) => [0, 1, 2].map((k) => (ls - ts) * u[r] * u[k] + (r === k ? ts : 0)));
    }
    let place;
    if (par == null)
      place = [at[j][0] * s, at[j][1] * s + val.ty.v, at[j][2] * s + val.tz.v];
    else {
      const o = out[par];
      R = mul(o.R, R);
      const rel = at[j].map((x, k) => x - at[par][k]);
      if (/^upperleg/.test(n)) rel[0] *= Math.exp(val.hip.v);
      place = ap(mul(o.R, o.S0), rel).map((x, k) => x + o.place[k]);
    }
    // what hangs on a bone moves with its length, not with its thickness
    const S0 = c && q.l
      ? (() => {
        const a = at[ji(c)].map((x, k) => x - at[j][k]), l = Math.hypot(...a), u = a.map((x) => x / l), e = s * Math.exp(q.l) - s;
        return [0, 1, 2].flatMap((r) => [0, 1, 2].map((k) => e * u[r] * u[k] + (r === k ? s : 0)));
      })()
      : [s, 0, 0, 0, s, 0, 0, 0, s];
    const A = mul(R, S), t = ap(A, at[j]);
    out.push({ R, S, S0, place, A, b: place.map((x, k) => x - t[k]) });
  });
  return out;
}
function blend(B, i) {
  const A = new Array(9).fill(0), b = [0, 0, 0];
  let w = 0;
  for (const [j, x] of T.weights[i]) {
    w += x;
    for (let k = 0; k < 9; k++) A[k] += B[j].A[k] * x;
    for (let k = 0; k < 3; k++) b[k] += B[j].b[k] * x;
  }
  return { A: A.map((x) => x / w), b: b.map((x) => x / w) };
}
function pose(P, B, ids) {
  const out = new Float64Array(ids.length * 3);
  ids.forEach((i, k) => {
    const m = blend(B, i), q = ap(m.A, P[i]);
    for (let c = 0; c < 3; c++) out[k * 3 + c] = q[c] + m.b[c];
  });
  return out;
}
function solve(A, b, n) {
  const M = A.map((r, i) => [...r, b[i]]);
  for (let i = 0; i < n; i++) {
    let p = i;
    for (let r = i + 1; r < n; r++) if (Math.abs(M[r][i]) > Math.abs(M[p][i])) p = r;
    [M[i], M[p]] = [M[p], M[i]];
    for (let r = i + 1; r < n; r++) { const f = M[r][i] / M[i][i]; if (f) for (let c = i; c <= n; c++) M[r][c] -= f * M[i][c]; }
  }
  const x = new Array(n);
  for (let i = n - 1; i >= 0; i--) {
    let s = M[i][n];
    for (let c = i + 1; c < n; c++) s -= M[i][c] * x[c];
    x[i] = s / M[i][i];
  }
  return x;
}
module.exports = { T, NB, J, ji, PARAM, bones, blend, pose, solve, ap, mul, rot, CHILD };
