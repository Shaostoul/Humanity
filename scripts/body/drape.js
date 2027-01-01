// Draws our posed points onto the source's surface, smoothly, then takes the pose back out. Writes the new resting points.
'use strict';
const X = require('./pose.js'), F = require('./fit-pose.js');
const { T, NB, J, PARAM } = X;
const TR = F.TRI, NEAR = Array.from({ length: NB }, () => new Set());
for (const [a, b, c] of TR) {
  NEAR[a].add(b).add(c);
  NEAR[b].add(a).add(c);
  NEAR[c].add(a).add(b);
}
const NBR = NEAR.map((s) => [...s]);
// flat neighbour lists for speed
const OFF = new Int32Array(NB + 1);
NBR.forEach((l, i) => (OFF[i + 1] = OFF[i] + l.length));
const LIST = new Int32Array(OFF[NB]);
NBR.forEach((l, i) => LIST.set(l, OFF[i]));
const CHI = NBR.map((l) => { const n = l.length, beta = n === 3 ? 3 / 16 : 3 / (8 * n); return 1 / (3 / (8 * beta) + n); });
const limitOf = (v, out) => {
  for (let i = 0; i < NB; i++) {
    const n = OFF[i + 1] - OFF[i], x = CHI[i];
    for (let k = 0; k < 3; k++) {
      let s = 0;
      for (let o = OFF[i]; o < OFF[i + 1]; o++) s += v[LIST[o] * 3 + k];
      out[i * 3 + k] = (1 - n * x) * v[i * 3 + k] + x * s;
    }
  }
  return out;
};
const limitT = (v, out) => {
  out.fill(0);
  for (let i = 0; i < NB; i++) {
    const n = OFF[i + 1] - OFF[i], x = CHI[i];
    for (let k = 0; k < 3; k++) {
      const a = v[i * 3 + k];
      out[i * 3 + k] += (1 - n * x) * a;
      for (let o = OFF[i]; o < OFF[i + 1]; o++) out[LIST[o] * 3 + k] += x * a;
    }
  }
  return out;
};
const lap = (v, out) => {
  for (let i = 0; i < NB; i++) {
    const n = OFF[i + 1] - OFF[i];
    for (let k = 0; k < 3; k++) {
      let s = 0;
      for (let o = OFF[i]; o < OFF[i + 1]; o++) s += v[LIST[o] * 3 + k];
      out[i * 3 + k] = v[i * 3 + k] - s / n;
    }
  }
  return out;
};
const lapT = (v, out) => {
  out.fill(0);
  for (let i = 0; i < NB; i++) {
    const n = OFF[i + 1] - OFF[i];
    for (let k = 0; k < 3; k++) {
      const a = v[i * 3 + k];
      out[i * 3 + k] += a;
      for (let o = OFF[i]; o < OFF[i + 1]; o++) out[LIST[o] * 3 + k] -= a / n;
    }
  }
  return out;
};
const KEEP = new Float64Array(NB), FIT = new Float64Array(NB);
T.weights.forEach((w, i) => {
  let keep = 0, all = 0;
  for (const [j, x] of w) {
    all += x;
    const b = J[j];
    if (/finger|metacarpal|wrist|foot|toe|head|jaw|eye/.test(b)) keep += x; else if (/neck03/.test(b)) keep += x * 0.5;
  }
  KEEP[i] = keep / all;
  FIT[i] = 1 - keep / all;
});
function cg(apply, b, x, its) {
  const n = b.length, r = new Float64Array(n), p = new Float64Array(n), q = new Float64Array(n);
  apply(x, q);
  let rr = 0;
  for (let i = 0; i < n; i++) { r[i] = b[i] - q[i]; p[i] = r[i]; rr += r[i] * r[i]; }
  const r0 = rr;
  for (let it = 0; it < its && rr > r0 * 1e-10; it++) {
    apply(p, q);
    let pq = 0;
    for (let i = 0; i < n; i++) pq += p[i] * q[i];
    const a = rr / pq;
    let s = 0;
    for (let i = 0; i < n; i++) { x[i] += a * p[i]; r[i] -= a * q[i]; s += r[i] * r[i]; }
    const be = s / rr;
    rr = s;
    for (let i = 0; i < n; i++) p[i] = r[i] + be * p[i];
  }
  return x;
}
function drape(V0, src, say, free) { // V0: the posed points; free(i): 0 where the source is not followed
  const d = new Float64Array(NB * 3),
    V = Float64Array.from(V0),
    t1 = new Float64Array(NB * 3),
    t2 = new Float64Array(NB * 3),
    t3 = new Float64Array(NB * 3),
    lim = new Float64Array(NB * 3),
    lim0 = limitOf(V0, new Float64Array(NB * 3));
  const steps = [3, 2, 1.2, 0.8, 0.5, 0.3, 0.2, 0.12, 0.08, 0.05, 0.03, 0.02, 0.015, 0.01, 0.01, 0.01];
  let gap = [];
  steps.forEach((la, s) => {
    limitOf(V, lim);
    const N = F.norms(V), W = new Float64Array(NB), Q = new Float64Array(NB * 3), C = new Float64Array(NB * 3);
    const reach = s < 4 ? 0.04 : s < 9 ? 0.025 : 0.015;
    gap = [];
    for (let i = 0; i < NB; i++) {
      const f = FIT[i] * (free ? free(i) : 1);
      if (f < 0.02) continue;
      const p = [lim[i * 3], lim[i * 3 + 1], lim[i * 3 + 2]],
        m = [N[i * 3], N[i * 3 + 1], N[i * 3 + 2]],
        c = src.surface.near(p, m, reach, s < 9 ? 0.03 : 0.012);
      if (c < 0) continue;
      let r = 0;
      for (let k = 0; k < 3; k++) {
        Q[i * 3 + k] = src.N[c * 3 + k];
        C[i * 3 + k] = src.P[c * 3 + k] - lim0[i * 3 + k];
        r += src.N[c * 3 + k] * (p[k] - src.P[c * 3 + k]);
      }
      gap.push(Math.abs(r));
      W[i] = f * f;
    }
    const tang = s < 9 ? 0.03 : 0.01;
    const M = (i, e, out, w) => {
      const a = Q[i * 3], b = Q[i * 3 + 1], c = Q[i * 3 + 2], z = (a * e[i * 3] + b * e[i * 3 + 1] + c * e[i * 3 + 2]) * (1 - tang);
      out[i * 3] = w * (z * a + tang * e[i * 3]);
      out[i * 3 + 1] = w * (z * b + tang * e[i * 3 + 1]);
      out[i * 3 + 2] = w * (z * c + tang * e[i * 3 + 2]);
    };
    const mu = la * 0.02;
    const apply = (x, out) => {
      limitOf(x, t1);
      for (let i = 0; i < NB; i++) { if (W[i]) M(i, t1, t2, W[i]); else t2[i * 3] = t2[i * 3 + 1] = t2[i * 3 + 2] = 0; }
      limitT(t2, out);
      lap(x, t1);
      lapT(t1, t2);
      for (let i = 0; i < NB; i++) {
        const h = KEEP[i] * KEEP[i] * 4 + 1e-5;
        for (let k = 0; k < 3; k++) { const o = i * 3 + k; out[o] += la * t2[o] * 4 + mu * t1[o] + h * x[o]; }
      }
    };
    for (let i = 0; i < NB; i++) { if (W[i]) M(i, C, t3, W[i]); else t3[i * 3] = t3[i * 3 + 1] = t3[i * 3 + 2] = 0; }
    const rhs = limitT(t3, new Float64Array(NB * 3));
    cg(apply, rhs, d, 160);
    for (let i = 0; i < NB * 3; i++) V[i] = V0[i] + d[i];
  });
  gap.sort((a, b) => a - b);
  say(`  draped: half of the points within ${(gap[gap.length >> 1] * 1000).toFixed(2)} mm, 95% within ${(gap[Math.floor(gap.length * 0.95)] * 1000).toFixed(2)}, worst ${(gap[gap.length - 1] * 1000).toFixed(1)}`);
  return V;
}
const inv3 = (m) => {
  const [a, b, c, d, e, f, g, h, i] = m, A = e * i - f * h, B = f * g - d * i, C = d * h - e * g, D = a * A + b * B + c * C;
  return [A, c * h - b * i, b * f - c * e, B, a * i - c * g, c * d - a * f, C, b * g - a * h, a * e - b * d].map((x) => x / D);
};
function unpose(V, body, v, lengths) {
  let at = body.joints, w = v.slice();
  if (lengths === 'source') {
    const B = X.bones(at, v), s = Math.exp(v[0]);
    at = at.map((p) => p.slice());
    J.forEach((n, j) => {
      const par = T.parents[j];
      if (par == null) return;
      const rel = body.joints[j].map((x, k) => x - body.joints[par][k]);
      if (/^upperleg/.test(n)) rel[0] *= Math.exp(v[PARAM.findIndex((p) => p[0] === 'hip')]);
      at[j] = X.ap(B[par].S0, rel).map((x, k) => x / s + at[par][k]);
    });
    PARAM.forEach((p, i) => { if (p[1] === 'l' || p[0] === 'hip') w[i] = 0; });
  }
  const B = X.bones(at, w, true), out = new Float64Array(NB * 3);
  for (let i = 0; i < NB; i++) {
    const m = X.blend(B, i), q = X.ap(inv3(m.A), [0, 1, 2].map((k) => V[i * 3 + k] - m.b[k]));
    for (let k = 0; k < 3; k++) out[i * 3 + k] = q[k];
  }
  return { P: out, joints: at };
}
module.exports = { drape, unpose, NBR, OFF, LIST, KEEP, FIT, TR, lap, lapT, limitOf, cg, TWIN: null };
