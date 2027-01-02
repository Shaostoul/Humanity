// CLOTH LAID OUT FLAT (docs/design/bodies-from-bones.md, "Patterns on cloth"): for a tight garment round the trunk, where each of its points lies on
// one flat piece of cloth, in metres: how far round the body from the middle of the front (the left of the body is +), and how high. A pattern drawn
// on that piece runs on over the side seams; its joints are the middle of the back, the shoulders and between the legs, where real ones are sewn.
//
// 1. Cut level by level. In each cut the cloth of a side is a line from its inner end to its outer one, in front and behind, and a point's place is
//    the way along it. Where the legs part, everything is measured from the side line, which goes on as it came down.
// 2. Evened (`even`), so that lengths stay as they are on the body: each triangle is turned, never stretched, and the points go where their
//    triangles agree best.
//
//   plane(faces, P) -> { corners: [{ i, a, h, side, hem }], faces, top, sideAt }   sideAt(h): how far round the side line is; top: how high the side line goes, to the armhole or the waist; a corner is a point of the cloth on one side of a joint;
//   side: metres from the side line (behind it +), hem: metres to the nearest edge of the cloth.

const sub = (a, b) => a.map((x, i) => x - b[i]), len = (a) => Math.hypot(...a);
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const STEP = 0.006;
/** Under this height the legs can part (metres). */
const CROTCH = 1.0;

/** One level's cloth of one side as chains of [x, z, edge], from the inmost end outward. */
function chains(segments) {
  const at = new Map();
  segments.forEach((s, i) => s.forEach((p) => { if (!at.has(p[2])) at.set(p[2], []); at.get(p[2]).push(i); }));
  const ends = [...at].filter(([, l]) => l.length === 1).map(([k, l]) => [k, segments[l[0]].find((p) => p[2] === k)[0]]).sort((x, y) => x[1] - y[1]);
  const used = new Set(), out = [];
  for (const [end] of ends) {
    let i = at.get(end).find((k) => !used.has(k));
    if (i === undefined) continue;
    let p = segments[i].find((q) => q[2] === end);
    const c = [p];
    while (i !== undefined) {
      used.add(i);
      const from = p[2];
      p = segments[i].find((q) => q[2] !== from) || segments[i][1];
      c.push(p);
      i = (at.get(p[2]) || []).find((k) => !used.has(k));
    }
    out.push(c);
  }
  return out.sort((x, y) => x[0][0] - y[0][0]);
}

function levelsOf(cloth, P, back, lo, hi) {
  const levels = [];
  for (let L = 0; L < Math.ceil((hi - lo) / STEP) + 1; L++) {
    const h = Math.min(hi - 1e-5, Math.max(lo + 1e-5, lo + L * STEP)), sides = [[], []];
    for (const behind of [0, 1]) {
      const segments = [];
      cloth.forEach((t, ti) => {
        if (back[ti] !== behind) return;
        const c = [];
        for (let k = 0; k < 3; k++) {
          const [v, w] = [t[k], t[(k + 1) % 3]], [p, q] = [P[v], P[w]];
          if ((p[1] - h) * (q[1] - h) < 0) { const s = (h - p[1]) / (q[1] - p[1]); c.push([p[0] + s * (q[0] - p[0]), p[2] + s * (q[2] - p[2]), `${Math.min(v, w)}-${Math.max(v, w)}`]); }
        }
        if (c.length === 2) segments.push(c);
      });
      for (const sign of [1, -1]) {
        const half = [];
        for (const [p, q] of segments) {
          let a = [p[0] * sign, p[1], p[2]], b = [q[0] * sign, q[1], q[2]];
          if (a[0] < 0 && b[0] < 0) continue;
          if (a[0] * b[0] < 0) { const s = a[0] / (a[0] - b[0]), m = [0, a[1] + s * (b[1] - a[1]), `middle ${a[2]} ${b[2]}`]; if (a[0] < 0) a = m; else b = m; }
          half.push([a, b]);
        }
        const all = chains(half), way = [];
        let d = 0, from = 0;
        for (const c of all) {
          d += Math.max(0, c[0][0] - from);
          c.forEach((p, i) => { if (i) d += Math.hypot(p[0] - c[i - 1][0], p[1] - c[i - 1][1]); way.push([p[0], p[1], d, i === 0]); });
          from = c.at(-1)[0];
        }
        sides[behind][sign > 0 ? 0 : 1] = { way, open: !all.length || all[0][0][0] > 0.002 };
      }
    }
    levels.push({ h, sides });
  }
  return levels;
}

/** How far along a level's line the place nearest to (x, z) lies. */
function along({ way }, x, z) {
  if (!way.length) return null;
  let best = [Infinity, 0];
  for (let i = 0; i + 1 < way.length; i++) {
    const [a, b] = [way[i], way[i + 1]];
    if (b[3]) continue;
    const dx = b[0] - a[0], dz = b[1] - a[1], q = dx * dx + dz * dz, s = q ? Math.min(1, Math.max(0, ((x - a[0]) * dx + (z - a[1]) * dz) / q)) : 0;
    const d = Math.hypot(a[0] + s * dx - x, a[1] + s * dz - z);
    if (d < best[0]) best = [d, a[2] + s * (b[2] - a[2])];
  }
  return best[1];
}

function plane(cloth, P) {
  const N = P.map(() => [0, 0, 0]), near = P.map(() => new Set());
  for (const t of cloth) {
    const n = cross(sub(P[t[1]], P[t[0]]), sub(P[t[2]], P[t[0]]));
    t.forEach((v, k) => { for (let c = 0; c < 3; c++) N[v][c] += n[c]; near[v].add(t[(k + 1) % 3]); near[v].add(t[(k + 2) % 3]); });
  }
  // In front or behind, by which way it faces, evened so that the line between them is one line.
  let z = N.map((n) => n[2] / (len(n) || 1));
  for (let r = 0; r < 6; r++) z = z.map((x, i) => { const l = [...near[i]]; return l.length ? 0.5 * x + (0.5 * l.reduce((s, j) => s + z[j], 0)) / l.length : x; });
  const back = cloth.map((t) => (t.reduce((s, v) => s + z[v], 0) < 0 ? 1 : 0));
  const heights = [...new Set(cloth.flat())].map((v) => P[v][1]), lo = Math.min(...heights), hi = Math.max(...heights);
  const levels = levelsOf(cloth, P, back, lo, hi), n = levels.length;
  // By height: how far the side line is from the middle of the front, and the whole way to the middle of the back; null where the side is open.
  const front = [], whole = [];
  for (const { sides: [f, b] } of levels) {
    const [e, q] = [f[0].way.at(-1), b[0].way.at(-1)], shut = e && q && Math.hypot(e[0] - q[0], e[1] - q[1]) < 0.012;
    front.push(shut ? e[2] : null);
    whole.push(shut ? e[2] + q[2] : null);
  }
  const first = levels.map((l) => l.h < CROTCH && l.sides[0][0].open && l.sides[1][0].open).lastIndexOf(true) + 1, S0 = front.slice(first).find((x) => x !== null);
  const fill = (l) => { const o = l.map((x, i) => (i < first ? null : x)), k = o.findIndex((x) => x !== null); for (let i = k - 1; i >= 0; i--) o[i] = o[i + 1]; for (let i = 1; i < n; i++) if (o[i] === null) o[i] = o[i - 1]; return o; };
  const round = fill(whole), shut = (i) => front[i] !== null;
  // How high the side line goes: to the armhole, or the waist. (Under a chest a level or two can look open; an armhole is a hand high.)
  let topmost = first;
  for (let i = first; i < n && i - topmost < 8; i++) if (shut(i)) topmost = i;
  const top = levels[topmost].h;
  const corners = [], seen = new Map();
  const corner = (v, behind, sign) => {
    // (Within 4 mm of the middle a point belongs to its face's side: behind, the joint is there.)
    const p = P[v], middle = Math.abs(p[0]) < 0.004, s = middle ? sign : Math.sign(p[0]), key = `${v} ${behind} ${middle && !behind ? 0 : s}`;
    if (seen.has(key)) return seen.get(key);
    const f = Math.min(n - 1.001, Math.max(0, (p[1] - lo) / STEP)), L = Math.floor(f), t = f - L, side = sign > 0 ? 0 : 1;
    const x = along(levels[L].sides[behind][side], p[0] * s, p[2]) ?? along(levels[L + 1].sides[behind][side], p[0] * s, p[2]) ?? Math.abs(p[0]);
    const y = along(levels[L + 1].sides[behind][side], p[0] * s, p[2]) ?? x, d = middle ? p[0] * s : x + (y - x) * t;
    let a = behind ? round[L] + (round[L + 1] - round[L]) * t - d : d;
    if (L < first) {
      let A = L;
      while (A > 0 && !shut(A)) A--;
      const M = L + 1 < first && shut(L + 1) ? L + 1 : A, of = (i) => (behind ? whole[i] - front[i] : front[i]);
      if (shut(A)) { const e = of(A) + (of(M) - of(A)) * t; a = behind ? S0 + e - d : S0 - e + d; }
    }
    corners.push({ i: v, a: a * s, h: p[1], behind });
    seen.set(key, corners.length - 1);
    return corners.length - 1;
  };
  let faces = cloth.map((t, ti) => { const sign = t.reduce((s, v) => s + P[v][0], 0) >= 0 ? 1 : -1; return t.map((v) => corner(v, back[ti], sign)); });
  // In front and behind meet at the side line: one corner there, if both say about the same place (under a chest up to some centimetres apart,
  // which `even` shares out; over a shoulder and between the legs it is a hand and more, and there the joint stays).
  const same = corners.map((_, i) => i), twins = new Map(), seam = new Set();
  corners.forEach((c, i) => { const k = `${c.i} ${Math.sign(c.a)}`, j = twins.get(k); if (j === undefined) twins.set(k, i); else if (Math.abs(corners[j].a - c.a) < (c.h < top + STEP ? 0.08 : 0.02)) { corners[j].a = (corners[j].a + c.a) / 2; same[i] = j; seam.add(j); } });
  const kept = corners.flatMap((_, i) => (same[i] === i ? [i] : [])), place = new Map(kept.map((i, k) => [i, k]));
  faces = faces.map((t) => t.map((i) => place.get(same[i])));
  const out = kept.map((i) => corners[i]);
  even(out, faces, P);
  // The side line: where front and back met, as one smooth line by height.
  const line = [...seam].map((i) => corners[i]).filter((c) => c.h > lo + 0.01 && c.h < top + STEP).sort((a, b) => a.h - b.h);
  const sideAt = (h) => { let [w, s] = [0, 0]; for (const c of line) { const k = Math.exp(-(((c.h - h) / 0.05) ** 2)); w += k; s += k * Math.abs(c.a); } return w > 1e-9 ? s / w : Math.abs((h < line[0].h ? line[0] : line.at(-1)).a); };
  const table = Array.from({ length: n + 4 }, (_, i) => sideAt(lo + (i - 1) * STEP));
  const edges = new Map();
  for (const t of cloth) t.forEach((v, k) => { const w = t[(k + 1) % 3], e = `${Math.min(v, w)}-${Math.max(v, w)}`; edges.set(e, edges.has(e) ? null : [v, w]); });
  const hems = [...edges.values()].filter(Boolean);
  for (const c of out) {
    const f = Math.min(n + 2, Math.max(0, (c.h - lo) / STEP + 1)), k = Math.floor(f);
    c.side = Math.abs(c.a) - (table[k] + (table[k + 1] - table[k]) * (f - k));
    c.hem = Math.min(...hems.map(([v, w]) => { const u = sub(P[w], P[v]), q = sub(P[c.i], P[v]), l = u[0] ** 2 + u[1] ** 2 + u[2] ** 2, s = l ? Math.min(1, Math.max(0, (q[0] * u[0] + q[1] * u[1] + q[2] * u[2]) / l)) : 0; return len(q.map((x, i) => x - s * u[i])); }));
  }
  return { corners: out, faces, top, sideAt };
}

/** Move the corners so that lengths are those on the body (Liu and others 2008, "as rigid as possible"), held lightly where they were. */
function even(corners, faces, P, rounds = 12, hold = 0.002) {
  const n = corners.length, flat = [], cot = [], nb = corners.map(() => new Map());
  faces.forEach((t, ti) => {
    const [A, B, C] = t.map((c) => P[corners[c].i]), u = sub(B, A), v = sub(C, A), l = len(u) || 1e-9, x = (u[0] * v[0] + u[1] * v[1] + u[2] * v[2]) / l, y = Math.sqrt(Math.max(1e-12, len(v) ** 2 - x * x));
    flat[ti] = [[0, 0], [l, 0], [x, y]];
    const way = (i) => { const [p, q, r] = [flat[ti][i], flat[ti][(i + 1) % 3], flat[ti][(i + 2) % 3]], [a, b] = [[q[0] - p[0], q[1] - p[1]], [r[0] - p[0], r[1] - p[1]]]; return Math.min(5, Math.max(0.05, (a[0] * b[0] + a[1] * b[1]) / Math.max(1e-9, Math.abs(a[0] * b[1] - a[1] * b[0])))); };
    cot[ti] = [way(2), way(0), way(1)]; // over against the edges 0-1, 1-2, 2-0
    t.forEach((c, k) => { const d = t[(k + 1) % 3], w = cot[ti][k]; nb[c].set(d, (nb[c].get(d) || 0) + w); nb[d].set(c, (nb[d].get(c) || 0) + w); });
  });
  const start = corners.map((c) => [c.a, c.h]), now = start.map((p) => [...p]), all = nb.map((m) => [...m.values()].reduce((s, x) => s + x, 0) + hold);
  const turned = faces.map(([a, b, c]) => { const [p, q, r] = [now[a], now[b], now[c]]; return (q[0] - p[0]) * (r[1] - p[1]) - (r[0] - p[0]) * (q[1] - p[1]); }).reduce((s, x) => s + x, 0) < 0 ? -1 : 1;
  for (let r = 0; r < rounds; r++) {
    const want = corners.map((_, i) => [start[i][0] * hold, start[i][1] * hold]);
    faces.forEach((t, ti) => {
      let [c, s] = [0, 0];
      const edge = (k) => { const [p, q] = [flat[ti][k], flat[ti][(k + 1) % 3]]; return [q[0] - p[0], (q[1] - p[1]) * turned]; };
      for (let k = 0; k < 3; k++) { const e = edge(k), [p, q] = [now[t[k]], now[t[(k + 1) % 3]]], d = [q[0] - p[0], q[1] - p[1]]; c += cot[ti][k] * (e[0] * d[0] + e[1] * d[1]); s += cot[ti][k] * (e[0] * d[1] - e[1] * d[0]); }
      const l = Math.hypot(c, s) || 1;
      for (let k = 0; k < 3; k++) { const e = edge(k), w = cot[ti][k] / l, g = [(c * e[0] - s * e[1]) * w, (s * e[0] + c * e[1]) * w]; for (const x of [0, 1]) { want[t[(k + 1) % 3]][x] += g[x]; want[t[k]][x] -= g[x]; } }
    });
    for (let g = 0; g < 60; g++) for (let i = 0; i < n; i++) for (const x of [0, 1]) { let s = want[i][x]; for (const [j, w] of nb[i]) s += w * now[j][x]; now[i][x] += 1.6 * (s / all[i] - now[i][x]); }
  }
  corners.forEach((c, i) => { [c.a, c.h] = now[i]; });
}

module.exports = { plane, even };
