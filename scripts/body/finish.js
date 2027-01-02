// Both sides alike, our height, the tips of the chest and the place between the legs smoothed over (the doll rule), the helpers carried
// along, and the result as one movement per base point. Then the checks, as numbers.
'use strict';
const { lend } = require('./relief.js'), { toward } = require('./toward.js'), { COVER_REGIONS } = require('../gen-makehuman-body.js');
const D = require('./drape.js'),
  F = require('./fit-pose.js'),
  { T, NB, CHILD } = require('./pose.js');
const twins = (P) => {
  const key = (x, y, z) => `${Math.round(x * 500)},${Math.round(y * 500)},${Math.round(z * 500)}`, m = new Map();
  P.forEach((p, i) => { const k = key(...p); (m.get(k) || m.set(k, []).get(k)).push(i); });
  return P.map((p, i) => {
    let best = i, bd = 1e9;
    for (let a = -1; a < 2; a++)
      for (let b = -1; b < 2; b++)
        for (let c = -1; c < 2; c++)
          for (const j of m.get(`${Math.round(-p[0] * 500) + a},${Math.round(p[1] * 500) + b},${Math.round(p[2] * 500) + c}`) || []) {
            const d = (P[j][0] + p[0]) ** 2 + (P[j][1] - p[1]) ** 2 + (P[j][2] - p[2]) ** 2;
            if (d < bd) { bd = d; best = j; }
          }
    return best;
  });
};
// Smooths a patch over: the surface goes on over it as its rim bends, and the points keep their places along it (weights by each
// point's own ring, mean values, so that a flat ring of any spacing counts as flat).
function ringWeights(P, i) {
  const N = NRM, n = [N[i * 3], N[i * 3 + 1], N[i * 3 + 2]], a = Math.abs(n[0]) < 0.9 ? [1, 0, 0] : [0, 1, 0];
  let u = [n[1] * a[2] - n[2] * a[1], n[2] * a[0] - n[0] * a[2], n[0] * a[1] - n[1] * a[0]];
  const l = Math.hypot(...u);
  u = u.map((x) => x / l);
  const v = [n[1] * u[2] - n[2] * u[1], n[2] * u[0] - n[0] * u[2], n[0] * u[1] - n[1] * u[0]];
  const ring = D.NBR[i].map((j) => {
    const d = [0, 1, 2].map((k) => P[j * 3 + k] - P[i * 3 + k]), r = Math.hypot(...d);
    return [j, Math.atan2(d[0] * v[0] + d[1] * v[1] + d[2] * v[2], d[0] * u[0] + d[1] * u[1] + d[2] * u[2]), r];
  }).sort((p, q) => p[1] - q[1]);
  const m = ring.length;
  let sum = 0;
  const w = ring.map(([j, an, r], k) => {
    const nx = (ring[(k + 1) % m][1] - an + 12.566) % 6.28319, pv = (an - ring[(k + m - 1) % m][1] + 12.566) % 6.28319;
    const x = (Math.tan(Math.min(nx, 2.8) / 2) + Math.tan(Math.min(pv, 2.8) / 2)) / r;
    sum += x;
    return [j, x];
  });
  return w.map(([j, x]) => [j, x / sum]);
}
let NRM = null;
function fair(P, inside) {
  NRM = F.norms(P);
  const before = Float64Array.from(P), ids = [...inside], at = new Map(ids.map((v, i) => [v, i]));
  const rows = new Set(ids);
  for (const v of ids) for (const j of D.NBR[v]) rows.add(j);
  const R = [...rows].map((v) => [[v, 1], ...ringWeights(P, v).map(([j, w]) => [j, -w])]);
  for (let k = 0; k < 3; k++) {
    const n = ids.length,
      apply = (x, out) => {
        out.fill(0);
        for (const r of R) {
          let s = 0;
          for (const [j, w] of r) { const q = at.get(j); if (q !== undefined) s += w * x[q]; }
          for (const [j, w] of r) { const q = at.get(j); if (q !== undefined) out[q] += w * s; }
        }
      };
    const b = new Float64Array(n), x = new Float64Array(n);
    ids.forEach((v, i) => (x[i] = P[v * 3 + k]));
    for (const r of R) {
      let s = 0;
      for (const [j, w] of r) if (!at.has(j)) s += w * P[j * 3 + k];
      for (const [j, w] of r) { const q = at.get(j); if (q !== undefined) b[q] -= w * s; }
    }
    D.cg(apply, b, x, 900);
    ids.forEach((v, i) => (P[v * 3 + k] = x[i]));
  }
  let out = 0, along = 0;
  for (const v of ids) {
    const d = [0, 1, 2].map((k) => P[v * 3 + k] - before[v * 3 + k]), up = d.reduce((s, x, k) => s + x * NRM[v * 3 + k], 0);
    if (Math.abs(up) > Math.abs(out)) out = up;
    along = Math.max(along, Math.sqrt(Math.max(0, d.reduce((s, x) => s + x * x, 0) - up * up)));
  }
  return [out, along];
}
/** Every base point's movement where the skin is at `S`: the points that carry clothes and the joints go with the skin near them. */
function carried(body, S) {
  const nb = body.P.length, out = new Float64Array(nb * 3);
  for (let i = 0; i < NB; i++) for (let k = 0; k < 3; k++) out[i * 3 + k] = S[i * 3 + k] - body.P[i][k];
  const cell = 0.05, grid = new Map(), gk = (p) => p.map((x) => Math.floor(x / cell)).join();
  for (let i = 0; i < NB; i++) { const k = gk(body.P[i]); (grid.get(k) || grid.set(k, []).get(k)).push(i); }
  const jointSet = new Set(Object.entries(T.groups).filter(([k]) => k.startsWith('joint')).flatMap(([, v]) => v));
  for (let i = NB; i < nb; i++) {
    const p = body.P[i], X = p.map((x) => Math.floor(x / cell)), l = [];
    for (let r = 1; r <= 5 && l.length < 24; r++) {
      l.length = 0;
      for (let a = -r; a <= r; a++)
        for (let b = -r; b <= r; b++)
          for (let d = -r; d <= r; d++)
            for (const j of grid.get(`${X[0] + a},${X[1] + b},${X[2] + d}`) || []) {
              const q = body.P[j];
              if (Math.abs(p[0]) > 0.004 && q[0] * p[0] < 0) continue;
              l.push([Math.hypot(q[0] - p[0], q[1] - p[1], q[2] - p[2]), j]);
            }
    }
    l.sort((a, b) => a[0] - b[0]);
    const near = jointSet.has(i) ? l.filter((e) => e[0] < l[0][0] * 1.8 + 0.01) : l.slice(0, 10);
    let w = 0;
    const m = [0, 0, 0];
    for (const [d, j] of near) {
      const x = jointSet.has(i) ? 1 / (d + 0.01) : 1 / (d * d + 1e-6);
      w += x;
      for (let k = 0; k < 3; k++) m[k] += out[j * 3 + k] * x;
    }
    for (let k = 0; k < 3; k++) out[i * 3 + k] = m[k] / w;
    if (Math.abs(p[0]) < 0.004 && !jointSet.has(i)) out[i * 3] = 0;
  }
  return out;
}
/** Where each joint is, all points having moved by `delta`. */
const jointsAt = (body, delta) => T.jointVerts.map((l) => [0, 1, 2].map((k) => l.reduce((s, v) => s + body.P[v][k] + delta[v * 3 + k], 0) / l.length));
/** `r`: the draped figure at rest (`P`) and as it lies on its source (`V`), from drape.js; `bones`: the movements of the sculpted figure whose bones
 * and muscles it shows, `part`: how far it goes towards that one (toward.js). What comes back: the figure (`S`), every base point's movement
 * (`delta`), and the height of the chest's tip (`tip`). */
function finish(which, gender, r, say, bones, part = 0) {
  const body = T.bodies[gender],
    P = Float64Array.from(r.P),
    tw = twins(body.P.slice(0, NB));
  let un = 0;
  const S = new Float64Array(P.length);
  for (let i = 0; i < NB; i++) {
    const j = tw[i];
    un = Math.max(un, Math.hypot(P[i * 3] + P[j * 3], P[i * 3 + 1] - P[j * 3 + 1], P[i * 3 + 2] - P[j * 3 + 2]));
    for (let k = 0; k < 3; k++) S[i * 3 + k] = (P[i * 3 + k] + P[j * 3 + k] * (k ? 1 : -1)) / 2;
  }
  let lo = 9, hi = -9;
  for (let i = 1; i < NB * 3; i += 3) { lo = Math.min(lo, S[i]); hi = Math.max(hi, S[i]); }
  const f = body.height / (hi - lo); // the feet stand on the floor and the root over the same place
  const hz = (Q) => {
    let s = 0, n = 0;
    for (let i = 0; i < NB; i++) if (/foot|toe/.test(F.DOM[i])) { s += Q(i); n++; }
    return s / n;
  };
  const z0 = hz((i) => body.P[i][2]), z1 = hz((i) => S[i * 3 + 2] * f);
  for (let i = 0; i < NB; i++) {
    S[i * 3] *= f;
    S[i * 3 + 1] = (S[i * 3 + 1] - lo) * f;
    S[i * 3 + 2] = S[i * 3 + 2] * f + z0 - z1;
  }
  const TIP = 8451, seed = [TIP, tw[TIP]];
  const c = [0, 1, 2].map((k) => seed.reduce((a, i) => a + (k ? S[i * 3 + k] : Math.abs(S[i * 3])), 0) / seed.length);
  const R = which === 'blender' && gender === 'male' ? 0.02 : 0, inside = new Set(); // (the other three are smooth there already, measured)
  if (R) {
    const spot = [0.121, 1.198, 0.129];
    for (let i = 0; i < NB; i++)
      if (F.DOM[i].startsWith('spine') && Math.min(...[i, tw[i]].map((j) => Math.hypot(r.V[j * 3] - spot[0], r.V[j * 3 + 1] - spot[1], r.V[j * 3 + 2] - spot[2]))) < 0.028)
        inside.add(i);
  }
  const tipMoved = R ? fair(S, inside) : [0, 0];
  /* and rounder still: a few steps towards the mean of the ring round each point, all of it in the middle and none at the edge */
  if (R) {
    const mid = [1, -1].map((side) => {
      const l = [...inside].filter((i) => S[i * 3] * side > 0);
      return [0, 1, 2].map((k) => l.reduce((a, i) => a + S[i * 3 + k], 0) / l.length);
    });
    for (let step = 0; step < 40; step++) {
      const next = [...inside].map((v) => {
        const c = mid[S[v * 3] > 0 ? 0 : 1],
          w = Math.max(0, 1 - Math.hypot(...[0, 1, 2].map((k) => S[v * 3 + k] - c[k])) / 0.03),
          m = [0, 0, 0];
        for (const [j, x] of ringWeights(S, v)) for (let k = 0; k < 3; k++) m[k] += x * S[j * 3 + k];
        return [0, 1, 2].map((k) => S[v * 3 + k] + w * 0.6 * (m[k] - S[v * 3 + k]));
      });
      [...inside].forEach((v, i) => { for (let k = 0; k < 3; k++) S[v * 3 + k] = next[i][k]; });
    }
  }
  let cr = 9, cz = 0;
  for (let i = 0; i < NB; i++)
    if (Math.abs(S[i * 3]) < 0.004 && S[i * 3 + 1] > 0.5 * body.height * 0.8 && S[i * 3 + 1] < cr) { cr = S[i * 3 + 1]; cz = S[i * 3 + 2]; }
  const groin = new Set();
  for (let i = 0; i < NB; i++) {
    const x = Math.abs(S[i * 3]), y = S[i * 3 + 1] - cr, z = S[i * 3 + 2] - cz;
    if (x < 0.045 && y < (gender === 'male' ? 0.1 : 0.06) && y > -0.03 && z > -0.045 && /spine|root|upperleg/.test(F.DOM[i])) groin.add(i);
  }
  const grMoved = R ? fair(S, groin) : [0, 0]; // (and between the legs)
  say(`${which} ${gender}: the two sides differed by at most ${(un * 1000).toFixed(1)} mm; size x${f.toFixed(3)}; the chest's tips: ${inside.size} points, moved ${tipMoved.map((x) => (x * 1000).toFixed(1)).join(" out, ")} along; between the legs at ${cr.toFixed(3)}: ${groin.size} points, moved ${grMoved.map((x) => (x * 1000).toFixed(1)).join(" out, ")} along`);
  // the bones and muscles of a sculpted figure (relief.js), and part of the way to its fullness (toward.js)
  let joints = null;
  if (bones) {
    const theirs = Float64Array.from({ length: NB * 3 }, (_, i) => body.P[Math.floor(i / 3)][i % 3] + bones[i]);
    if (part) {
      // Two places stay as they are: between the legs, where the lap is a doll's and trousers sit, and the point low on the back that the root of the
      // skeleton hangs on. From each of them on he goes more and more of the way.
      const r = T.jointVerts[0][0] * 3, places = [[0, cr, cz, 0.03, 0.08], [S[r], S[r + 1], S[r + 2], 0, 0.05]];
      const way = (x, y, z) => places.reduce((w, [a, b, c, from, over]) => Math.min(w, Math.max(0, (Math.hypot(x - a, y - b, z - c) - from) / over)), 1);
      const before = carried(body, S), at = jointsAt(body, before);
      const skeleton = { names: T.joints, parents: T.parents, weights: T.weights, child: (j) => (CHILD[T.joints[j]] ? T.joints.indexOf(CHILD[T.joints[j]]) : undefined) };
      const went = toward(S, theirs, skeleton, { ours: at, theirs: jointsAt(body, bones) }, (x, y, z) => part * way(x, y, z));
      joints = { before, went };
    }
    const most = lend(S, theirs, D.TR, { region: (i) => COVER_REGIONS[T.regions[i]], twin: (i) => tw[i], tips: [c, [-c[0], c[1], c[2]]], between: cr });
    say(`${which} ${gender}: bones and muscles lent, ${most.map((x) => (x * 1000).toFixed(1)).join(' to ')} mm`);
  }
  const delta = carried(body, S);
  // (flesh that grew does not take the joints along: they are where they were, or out with the shoulders)
  if (joints) T.jointVerts.forEach((l, j) => l.forEach((v) => { if (v >= NB) for (let k = 0; k < 3; k++) delta[v * 3 + k] = joints.before[v * 3 + k] + joints.went[j][k]; }));
  return { S, delta, tip: c[1] };
}
/** how well the triangles stand: the sharpest corner, folds over, the widest turn between neighbours, against today's */
function check(P) {
  let min = 180, thin = 0, fold = 0;
  const E = new Map(), turn = [];
  const nr = D.TR.map(([a, b, c]) => {
    const p = [a, b, c].map((i) => [P[i * 3], P[i * 3 + 1], P[i * 3 + 2]]);
    for (let k = 0; k < 3; k++) {
      const u = p[(k + 1) % 3].map((x, q) => x - p[k][q]), w = p[(k + 2) % 3].map((x, q) => x - p[k][q]);
      const an = Math.acos(Math.max(-1, Math.min(1, (u[0] * w[0] + u[1] * w[1] + u[2] * w[2]) / (Math.hypot(...u) * Math.hypot(...w) + 1e-15)))) * 57.3;
      if (an < 10) thin++;
      min = Math.min(min, an);
    }
    const u = p[1].map((x, q) => x - p[0][q]),
      w = p[2].map((x, q) => x - p[0][q]),
      n = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]],
      l = Math.hypot(...n) || 1;
    return n.map((x) => x / l);
  });
  D.TR.forEach((t, i) => {
    for (let k = 0; k < 3; k++) {
      const a = t[k], b = t[(k + 1) % 3], e = a < b ? a * 16384 + b : b * 16384 + a;
      if (E.has(e)) {
        const j = E.get(e), c = nr[i][0] * nr[j][0] + nr[i][1] * nr[j][1] + nr[i][2] * nr[j][2];
        const body = [a, b].every((v) => /spine|root|clav|arm0|leg0|neck01/.test(F.DOM[v]));
        if (body) {
          const g = Math.acos(Math.max(-1, Math.min(1, c))) * 57.3;
          turn.push(g);
          if (g > 90) fold++;
        }
      } else E.set(e, i);
    }
  });
  turn.sort((a, b) => a - b);
  return `corners under 10 degrees: ${thin}, folds: ${fold}, turns half ${turn[turn.length >> 1].toFixed(1)}, 99% ${turn[Math.floor(turn.length * 0.99)].toFixed(1)}, most ${turn[turn.length - 1].toFixed(0)}`;
}
/** A figure round the chest, waist and hips, in words. */
function sizes(S, tip, height) {
  const girth = (y, sel) => {
    const pts = [];
    for (const [a, b2, c] of D.TR)
      for (const [i, j] of [[a, b2], [b2, c], [c, a]]) {
        const u = S[i * 3 + 1] - y, w2 = S[j * 3 + 1] - y;
        if (u * w2 < 0 && sel(i)) {
          const t = u / (u - w2);
          pts.push([S[i * 3] + (S[j * 3] - S[i * 3]) * t, S[i * 3 + 2] + (S[j * 3 + 2] - S[i * 3 + 2]) * t]);
        }
      }
    pts.sort((p, q) => p[0] - q[0] || p[1] - q[1]);
    const h = [];
    for (const dir of [pts, pts.slice().reverse()]) {
      const s = [];
      for (const p of dir) {
        while (s.length > 1 && (s[s.length - 1][0] - s[s.length - 2][0]) * (p[1] - s[s.length - 2][1]) - (s[s.length - 1][1] - s[s.length - 2][1]) * (p[0] - s[s.length - 2][0]) <= 0)
          s.pop();
        s.push(p);
      }
      h.push(...s.slice(0, -1));
    }
    return h.reduce((a, p, i) => a + Math.hypot(p[0] - h[(i + 1) % h.length][0], p[1] - h[(i + 1) % h.length][1]), 0) * 100;
  };
  const trunk = (i) => /spine|root|upperleg|clav/.test(F.DOM[i]);
  const ys = [tip, ...Array.from({ length: 30 }, (_, k) => height * (0.5 + k * 0.005))];
  const all = ys.slice(1).map((y) => girth(y, trunk));
  return `chest ${girth(tip, trunk).toFixed(0)} cm, waist ${Math.min(...all.slice(8)).toFixed(0)}, hips ${Math.max(...all.slice(0, 10)).toFixed(0)}`;
}
module.exports = { finish, check, sizes };
