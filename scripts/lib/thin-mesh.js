// thin-mesh: fewer triangles in the same shape, for garments that are worn near you by a whole crowd.
//
// `collapse` pulls a point of a closed-enough mesh onto a neighbor, the cheapest first (how far the surface moves: Garland and
// Heckbert's quadrics, 1997), until `want` triangles are left. Every point that stays is one that was there, so what it hangs on and its
// place in the picture stay true. A point on an open edge or on a seam of the picture never goes, and no triangle may turn over.
'use strict';
const { sub, cross, dot, len } = require('./suit-shape.js');

/** `tris`: triples of corners `[point, seam]`; `at(point)` its place; `dear(point)` how much dearer a point is than another (1 = no more). */
function collapse(tris, at, want, dear = () => 1) {
  const T = tris.map((t) => t.map((c) => c.slice())), live = new Set(T.keys()), of = new Map(), seams = new Map(), Q = new Map(), edges = new Map();
  const key = (a, b) => (a < b ? `${a}/${b}` : `${b}/${a}`), normal = (t) => cross(sub(at(t[1][0]), at(t[0][0])), sub(at(t[2][0]), at(t[0][0])));
  T.forEach((t, i) => {
    const n = normal(t), l = len(n) || 1, p = n.map((x) => x / l), d = -dot(p, at(t[0][0])), v = [...p, d];
    t.forEach(([a, s], k) => {
      if (!of.has(a)) { of.set(a, new Set()); seams.set(a, new Set()); Q.set(a, new Float64Array(16)); }
      of.get(a).add(i); seams.get(a).add(s);
      const q = Q.get(a); for (let r = 0; r < 4; r++) for (let c = 0; c < 4; c++) q[r * 4 + c] += v[r] * v[c] * l;
      const e = key(a, t[(k + 1) % 3][0]); edges.set(e, (edges.get(e) || 0) + 1);
    });
  });
  const fixed = new Set([...seams].filter(([, s]) => s.size > 1).map(([a]) => a));
  for (const [e, n] of edges) if (n !== 2) e.split('/').forEach((a) => fixed.add(+a));
  const cost = (a, b) => { const p = [...at(b), 1], q = Q.get(a); let s = 0; for (let r = 0; r < 4; r++) for (let c = 0; c < 4; c++) s += p[r] * q[r * 4 + c] * p[c]; const l = len(sub(at(a), at(b))); return (Math.max(s, 0) + l ** 4 * 2e-3) * dear(a); };
  const round = (a) => new Set([...of.get(a)].flatMap((i) => T[i].map((c) => c[0])).filter((x) => x !== a));
  const best = (a) => {
    if (fixed.has(a) || !of.has(a)) return null;
    let out = null; const near = round(a);
    for (const b of near) {
      const s = cost(a, b); if (out && s >= out.s) continue;
      // (Only two triangles may lie on both, or the skin would pinch.)
      if ([...round(b)].filter((x) => near.has(x)).length !== 2) continue;
      const seam = [...of.get(a)].map((i) => T[i]).find((t) => t.some((c) => c[0] === b)).find((c) => c[0] === b)[1];
      const turns = [...of.get(a)].some((i) => { const t = T[i]; if (t.some((c) => c[0] === b)) return false; const n = normal(t), m = normal(t.map((c) => (c[0] === a ? [b, seam] : c))); return dot(n, m) < 0.35 * len(n) * len(m) || len(m) < 0.02 * len(n); });
      // (A point on the picture's seam has a place in the picture on each side of it: the triangles take the one of their own side.)
      const own = new Set([...of.get(a)].map((i) => T[i].find((c) => c[0] === b)?.[1]).filter((x) => x !== undefined));
      if (!turns && own.size === 1) out = { s, a, b, seam };
    }
    return out;
  };
  const open = new Map([...of.keys()].map((a) => [a, best(a)]).filter(([, x]) => x));
  while (live.size > want && open.size) {
    let m = null; for (const x of open.values()) if (!m || x.s < m.s) m = x;
    const { a, b, seam } = m, touched = round(a);
    for (const i of of.get(a)) {
      const t = T[i];
      if (t.some((c) => c[0] === b)) { live.delete(i); for (const [c] of t) if (c !== a) of.get(c).delete(i); } else { t.forEach((c) => { if (c[0] === a) { c[0] = b; c[1] = seam; } }); of.get(b).add(i); }
    }
    const q = Q.get(b); Q.get(a).forEach((x, i) => { q[i] += x; }); of.delete(a); open.delete(a);
    for (const c of touched) { const x = best(c); if (x) open.set(c, x); else open.delete(c); }
  }
  return [...live].map((i) => T[i]);
}

/** A piece made of rows, with only the rows `keep` and every `each`-th point round; its places in the picture stay what they were. */
function thinned(piece, keep, each) {
  const uv = piece.uv, rows = keep.map((r) => (r < 0 ? piece.rows.length + r : r));
  return { ...piece, rows: rows.map((r) => piece.rows[r].filter((_, k) => k % each === 0)), uv: (r, k) => uv(rows[r], k * each) };
}

module.exports = { collapse, thinned };
