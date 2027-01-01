// THE SPACE SUIT'S CLOTH (docs/design/bodies-from-bones.md, the suit, 2026-12-24): the skin-tight layer
// everybody wears under everything else, cut from MakeHuman's base mesh. It is a garment like the others
// (vertices bound to base vertices, so every slider and every pose moves it with the skin), and cloth:
//
//   - it ends in hems cut through the body's own faces, each with a rounded lip that turns back in to the skin:
//     straight ones above the wrists and ankles, and a round neckline that lies inside every shirt's collar;
//   - it stands `THICK` off the skin;
//   - it is stretched: where the body dips or stands out in small shapes (the chest, the seat, between the
//     legs) the cloth SPANS them, as a squeeze suit's does. Each spanned vertex is a fixed blend of the
//     vertices round the span, worked out here once, so it follows every body and costs a few sums.
//
// Used by scripts/gen-suit.js; lengths in metres, on the raw base mesh.

'use strict';
const body = require('../gen-makehuman-body.js');

// ── Vectors ───────────────────────────────────────────────────────────────
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const add = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const mul = (a, s) => [a[0] * s, a[1] * s, a[2] * s];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const len = (a) => Math.hypot(a[0], a[1], a[2]);
const norm = (a) => { const l = len(a) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const clamp01 = (x) => Math.min(1, Math.max(0, x));
const sum = (list, of) => list.reduce((s, x) => add(s, of(x)), [0, 0, 0]);

/** How far the cloth's outside stands off the skin. */
const THICK = 0.0018;
/** Skin this far inside a hem is left out of the body's drawing; nearer it stays, so no gap opens at the hem. */
const HIDE_IN = 0.003;

// The body's texture coordinates are a mirror image about u = MID, legs below v = WAIST: the suit's own
// picture holds the left half once, top and legs side by side, and both sides wear it.
const MID = 0.3809, WAIST = 0.452, TOP = 0.028;
const LEGS_U = 0.378, SPAN = 0.652;
/** A place in the suit's own picture (0 to 1, v down) from the body's texture coordinate. */
function pack([u0, v], legs) {
  const u = Math.abs(u0 - MID);
  return legs ? [(LEGS_U + u) / SPAN, (v - WAIST + 0.004) / SPAN + 0.004] : [(u + 0.002) / SPAN, (v - TOP) / SPAN + 0.004];
}
/** The body's texture coordinate, folded to one side, from a place in the suit's picture (`pack` backwards). */
const unpack = ([x, y], legs) => (legs ? [x * SPAN - LEGS_U, (y - 0.004) * SPAN + WAIST - 0.004] : [x * SPAN - 0.002, (y - 0.004) * SPAN + TOP]);

/** The base mesh's body faces: corners as [base vertex, texture coordinate], v down. */
function bodyFaces(text) {
  const vt = [], faces = [];
  let group = '';
  for (const line of text.split(/\r?\n/)) {
    const p = line.trim().split(/\s+/);
    if (p[0] === 'vt') vt.push([+p[1], 1 - +p[2]]);
    else if (p[0] === 'g') group = p[1];
    else if (p[0] === 'f' && group === 'body') faces.push(p.slice(1).map((c) => c.split('/')).map(([v, t]) => [+v - 1, +t - 1]));
  }
  return { vt, faces };
}

/** How far a point is inside a hem, and the way into the suit there: off a plane, or, for the neck (`r`), out of a ball. */
const insideHem = (h, p) => (h.r ? len(sub(p, h.at)) - h.r : dot(sub(p, h.at), h.n));
const intoHem = (h, p) => (h.r ? norm(sub(p, h.at)) : h.n);

/** The base mesh as the suit needs it: places, faces, the hems, and how far inside them each vertex stands (`inside`, metres). */
function source(src = body.DEFAULT_SRC) {
  const { shared, bodies } = body.build(src);
  const { vt, faces } = bodyFaces(body.readSourcesChecked(src)['3dobjs/base.obj']);
  const X = shared.raw;
  const joint = (n) => { const l = shared.jointVerts[shared.jointIndex.get(n)]; return mul(sum(l, (v) => X[v]), 1 / l.length); };
  const region = (i) => body.COVER_REGIONS[shared.regions[i]];
  // Each hem is a plane on the limbs it ends (`at` a point of it, `n` into the suit) or, at the neck, a ball round its foot.
  const hems = [];
  for (const [s, side] of [['L', 1], ['R', -1]]) {
    const wrist = joint(`wrist.${s}`), up = norm(sub(joint(`lowerarm01.${s}`), wrist));
    hems.push({ id: 'wrist', on: ['hands', 'forearms'], side, at: add(wrist, mul(up, 0.045)), n: up });
    const ankle = joint(`foot.${s}`), shin = norm(sub(joint(`lowerleg01.${s}`), ankle));
    hems.push({ id: 'ankle', on: ['feet', 'shins'], side, at: add(ankle, mul(shin, 0.055)), n: shin });
  }
  // The neckline (2026-12-26): it stood 4 cm up the neck and showed above every shirt. The collars of the wardrobe's shirts lie
  // 7 to 8 cm from this middle all the way round (measured on the base body), the lowest in front 8.8.
  // (8.8 until 2027-01-01: on MHR's figure the suit's edge then stood through the woman's shirt beside the neck, up to 7 points of it
  // in a stride. At 9.2 two at most, at 9.6 three, at 10 seven.)
  const neck = joint('neck01');
  hems.push({ id: 'neck', on: ['neck', 'torso'], side: 0, at: add(neck, [0, 0, 0.025]), r: 0.092 });
  const inside = X.map((p, i) => {
    const r = region(i);
    // (The head is outside, and so is the neck above the ball.)
    if (!r || r === 'head' || r === 'scalp' || (r === 'neck' && p[1] > neck[1] + 0.02)) return -1;
    return hems.reduce((d, h) => (h.on.includes(r) && (!h.side || p[0] * h.side > 0) ? Math.min(d, insideHem(h, p)) : d), 1);
  });
  return { shared, X, vt, faces, joint, region, hems, inside, female: bodies.female.base.P0 };
}

// ── Stretched cloth ───────────────────────────────────────────────────────

/** Solve A x = B (dense, row pivots); B's columns are solved together. */
function solve(A, B) {
  const n = A.length, m = B[0].length;
  for (let i = 0; i < n; i++) {
    let p = i;
    for (let r = i + 1; r < n; r++) if (Math.abs(A[r][i]) > Math.abs(A[p][i])) p = r;
    [A[i], A[p]] = [A[p], A[i]]; [B[i], B[p]] = [B[p], B[i]];
    for (let r = i + 1; r < n; r++) {
      const k = A[r][i] / A[i][i];
      if (!k) continue;
      for (let c = i; c < n; c++) A[r][c] -= k * A[i][c];
      for (let c = 0; c < m; c++) B[r][c] -= k * B[i][c];
    }
  }
  for (let i = n - 1; i >= 0; i--) {
    for (let r = i + 1; r < n; r++) { const k = A[i][r]; if (k) for (let c = 0; c < m; c++) B[i][c] -= k * B[r][c]; }
    for (let c = 0; c < m; c++) B[i][c] /= A[i][i];
  }
  return B;
}

/**
 * The vertices `set` as blends of the vertices round them. `flat`: where each vertex lies on the cloth
 * laid out (its texture coordinate, or its place where the span crosses a seam). 'tight' pulls straight
 * across, like a drum's skin; 'round' bends as little as it can and meets the cloth round it smoothly.
 */
function span(rows, faces, flat, set, how) {
  const S = [...set].sort((a, b) => a - b), at = new Map(S.map((v, i) => [v, i]));
  const fan = new Map();
  for (const f of faces) for (let i = 0; i < f.length; i++) for (let k = 1; k + 1 < f.length; k++) {
    if (!fan.has(f[i])) fan.set(f[i], []);
    fan.get(f[i]).push([f[(i + k) % f.length], f[(i + k + 1) % f.length]]);
  }
  // A vertex against the mean of its neighbours (mean value weights, its faces' angles opened to a full
  // turn). For 'round' a small face's bending counts by its size, or all of it would gather where faces
  // are smallest and leave a point there.
  const equation = (v) => {
    const t = fan.get(v).map(([a, b]) => {
      const x = sub(flat[a], flat[v]), y = sub(flat[b], flat[v]);
      return { a, b, angle: Math.acos(Math.max(-1, Math.min(1, dot(norm(x), norm(y))))), la: len(x), lb: len(y) };
    });
    const turn = t.reduce((s, x) => s + x.angle, 0) / (2 * Math.PI);
    const w = new Map();
    for (const { a, b, angle, la, lb } of t) {
      const q = Math.tan(angle / turn / 2);
      w.set(a, (w.get(a) || 0) + q / la);
      w.set(b, (w.get(b) || 0) + q / lb);
    }
    const all = [...w.values()].reduce((a, b) => a + b, 0);
    const size = how === 'round' ? t.reduce((s, x) => s + x.la + x.lb, 0) / (2 * t.length) : 1;
    for (const [k, x] of w) w.set(k, -x / all / size);
    w.set(v, 1 / size);
    return w;
  };
  const about = new Set(S);
  if (how === 'round') for (const v of S) for (const [a, b] of fan.get(v)) { about.add(a); about.add(b); }
  const eq = [...about].map(equation);
  const known = new Map();
  for (const r of eq) for (const k of r.keys()) if (!at.has(k) && !known.has(k)) known.set(k, known.size);
  const A = S.map(() => new Float64Array(S.length)), B = S.map(() => new Float64Array(known.size));
  const put = (i, x, r) => { for (const [k, y] of r) if (at.has(k)) A[i][at.get(k)] += x * y; else B[i][known.get(k)] -= x * y; };
  if (how === 'round') for (const r of eq) { for (const [k, x] of r) if (at.has(k)) put(at.get(k), x, r); }
  else eq.forEach((r, i) => put(i, 1, r));
  const X = solve(A, B), from = [...known.keys()];
  return new Map(S.map((v, i) => [v, combine(from.map((k, c) => [rows[k], X[i][c]]))]));
}

/** Rows ({ w: base vertex -> weight, d: offset }) added up, each times its share. */
function combine(parts) {
  const w = new Map();
  let d = [0, 0, 0];
  for (const [row, x] of parts) {
    if (!x) continue;
    for (const [k, y] of row.w) w.set(k, (w.get(k) || 0) + x * y);
    d = add(d, mul(row.d, x));
  }
  return { w, d };
}
const placeRow = (row, P) => { let p = row.d; for (const [k, x] of row.w) p = add(p, mul(P[k], x)); return p; };

// ── The suit ──────────────────────────────────────────────────────────────

/**
 * The suit's mesh: { src, verts, rows, spanned, faces, hidden }.
 *   verts    bound vertices: { v, w } one or two base vertices and their weights, `d` its offset, `at` its
 *            place on the skin of the raw base mesh
 *   rows     each bound vertex as cloth (its blend and offset; a spanned one's blend is wide)
 *   faces    corners { b: bound vertex, uv: the body's texture coordinate }, with `legs`: below the waist
 *   hidden   base vertices the suit hides
 */
function make(srcDir) {
  const src = source(srcDir);
  const { X, vt, inside, hems, joint, region, female: F } = src;
  // The skin's normals, evened over the neighbours, so the cloth's outside is smoother than the skin.
  const N = X.map(() => [0, 0, 0]), near = X.map(() => new Set());
  for (const f of src.faces) {
    const p = f.map(([v]) => X[v]), n = cross(sub(p[2], p[0]), sub(p[3] || p[2], p[1]));
    f.forEach(([v], i) => { const o = f[(i + 1) % f.length][0]; N[v] = add(N[v], n); near[v].add(o); near[o].add(v); });
  }
  let out = N.map(norm);
  for (let k = 0; k < 2; k++) out = out.map((n, i) => (near[i].size ? norm(add(mul(n, 0.5), mul(sum([...near[i]], (j) => out[j]), 0.5 / near[i].size))) : n));

  const verts = [], byKey = new Map();
  const bind = (v, w, off, shift = [0, 0, 0]) => {
    const key = `${v}|${w.map((x) => x.toFixed(6))}|${off}`;
    if (!byKey.has(key)) {
      byKey.set(key, verts.length);
      const n = norm(v.reduce((a, vi, i) => add(a, mul(out[vi], w[i])), [0, 0, 0]));
      verts.push({ v, w, d: add(mul(n, off), shift), at: v.reduce((a, vi, i) => add(a, mul(X[vi], w[i])), [0, 0, 0]) });
    }
    return byKey.get(key);
  };

  // The body's faces inside the hems, as triangles, those a hem crosses cut along it.
  const cloth = [], edge = [];
  for (const quad of src.faces) {
    const legs = quad.reduce((m, [, t]) => m + vt[t][1], 0) / quad.length > WAIST;
    const [a, b, c, d] = quad;
    const tris = !d ? [quad] : len(sub(X[a[0]], X[c[0]])) <= len(sub(X[b[0]], X[d[0]])) ? [[a, b, c], [a, c, d]] : [[a, b, d], [b, c, d]];
    for (const tri of tris) {
      if (tri.every(([v]) => inside[v] <= 0)) continue;
      let poly = tri.map(([v, t]) => ({ v: [v], w: [1], uv: vt[t], in: inside[v], cut: false }));
      if (poly.some((p) => p.in <= 0)) {
        const kept = [];
        poly.forEach((p, i) => {
          const q = poly[(i + 1) % poly.length];
          if (p.in > 0) kept.push(p);
          if ((p.in > 0) === (q.in > 0)) return;
          const [lo, hi] = p.v[0] < q.v[0] ? [p, q] : [q, p], t = lo.in / (lo.in - hi.in);
          kept.push({ v: [lo.v[0], hi.v[0]], w: [1 - t, t], uv: [0, 1].map((k) => lo.uv[k] * (1 - t) + hi.uv[k] * t), in: 0, cut: true });
        });
        poly = kept;
      }
      if (poly.length < 3) continue;
      const face = poly.map((p) => ({ b: bind(p.v, p.w, THICK), uv: p.uv, from: p }));
      face.legs = legs;
      cloth.push(face);
      face.forEach((p, i) => { const q = face[(i + 1) % face.length]; if (p.from.cut && q.from.cut) edge.push([p, q, face]); });
    }
  }
  // Each hem's lip: a step past the edge at half the thickness, then in under the skin.
  const lips = [];
  for (const [p, q, face] of edge) {
    const mid = [0, 1].map((k) => face.reduce((s, c) => s + c.uv[k], 0) / face.length);
    let into = [p.uv[1] - q.uv[1], q.uv[0] - p.uv[0]];
    const l = Math.hypot(...into) || 1, sign = into[0] * (mid[0] - p.uv[0]) + into[1] * (mid[1] - p.uv[1]) < 0 ? -1 : 1;
    into = into.map((x) => (x / l) * sign * 0.0009);
    const place = verts[p.b].at;
    const hem = hems.reduce((m, h) => { const d = h.side && place[0] * h.side < 0 ? 9 : Math.abs(insideHem(h, place)); return d < m[0] ? [d, h] : m; }, [9, null])[1];
    const past = mul(intoHem(hem, place), -0.0012);
    const ring = [p, q].map((c) => [c,
      { b: bind(c.from.v, c.from.w, THICK * 0.55, past), uv: c.uv.map((x, k) => x + into[k]) },
      { b: bind(c.from.v, c.from.w, -0.0008, mul(past, 0.4)), uv: c.uv.map((x, k) => x + 2 * into[k]) }]);
    for (let k = 0; k < 2; k++) { const f = [ring[0][k], ring[0][k + 1], ring[1][k + 1], ring[1][k]]; f.legs = face.legs; lips.push(f); }
  }
  const faces = cloth.concat(lips);

  // The spans. Where they are is read off the female body, whose chest has the shape to span; the same
  // vertices are spanned on every body.
  const rows = verts.map((v) => ({ w: new Map(v.v.map((b, i) => [b, v.w[i]])), d: v.d }));
  const fixed = new Set([...edge.flatMap(([p, q]) => [p.b, q.b]), ...lips.flat().map((c) => c.b)]);
  const corners = faces.map((f) => f.map((c) => c.b));
  const laid = verts.map(() => [0, 0, 0]);
  for (const f of cloth) for (const c of f) laid[c.b] = [c.uv[0], c.uv[1], 0];
  const places = () => rows.map((r) => placeRow(r, F));
  const spanned = new Set();
  const stretch = (flat, inSpan, tight, share = () => 1) => {
    const now = places(), set = new Set();
    now.forEach((p, i) => { if (!fixed.has(i) && inSpan(p)) set.add(i); });
    const a = tight > 0 ? span(rows, corners, flat || now, set, 'tight') : null;
    const b = tight < 1 ? span(rows, corners, flat || now, set, 'round') : null;
    for (const v of set) {
      const s = share(now[v]);
      rows[v] = combine([[rows[v], 1 - s], ...(a ? [[a.get(v), s * tight]] : []), ...(b ? [[b.get(v), s * (1 - tight)]] : [])]);
      spanned.add(v);
    }
  };
  // The front of the chest on each side, rounded over; then across the middle, less towards the neck and the waist.
  let tip = null;
  F.forEach((p, i) => { if (inside[i] > 0 && region(i) === 'torso' && p[0] > 0.05 && p[0] < 0.13 && p[1] > 1.1 && p[1] < 1.28 && (!tip || p[2] > tip[2])) tip = p; });
  const other = [-tip[0], tip[1], tip[2]], fromTips = (p) => Math.min(len(sub(p, tip)), len(sub(p, other)));
  // (Over 6 cm and tight it was drawn on MakeHuman's own figure. On this one the same points end along the lower edge of a man's
  // chest, and the cloth broke there in ridges: 2.6 mm off a smooth curve, 0.8 so. 2027-01-01.)
  stretch(null, (p) => fromTips(p) < 0.045, 0);
  stretch(null, (p) => p[2] > 0.05 && Math.abs(p[1] - tip[1]) < 0.08 && Math.abs(p[0]) < 0.062, 1, (p) => 0.4 * clamp01((0.08 - Math.abs(p[1] - tip[1])) / 0.06));
  // The seat, and between the legs.
  const hip = joint('upperleg01.L')[1];
  stretch(null, (p) => p[2] < 0.03 && Math.abs(p[1] - hip) < 0.1 && Math.abs(p[0]) < 0.045, 1, () => 0.8);
  // (Down to where the thighs have parted on this figure: 6 cm higher the span ended above the fork and left a deep crease there.)
  stretch(null, (p) => p[1] > hip - 0.19 && p[1] < hip + 0.03 && Math.abs(p[0]) < 0.04, 1);

  // Hidden: every base vertex whose faces all lie well inside the suit, so a face a hem crosses stays.
  const deep = X.map((_, i) => near[i].size > 0);
  for (const f of src.faces) if (f.some(([v]) => inside[v] < HIDE_IN)) for (const [v] of f) deep[v] = false;
  return { src, verts, rows, spanned: [...spanned].sort((a, b) => a - b), faces, hidden: deep.flatMap((h, i) => (h ? [i] : [])) };
}

module.exports = { bodyFaces, make, source, span, combine, insideHem, pack, unpack, placeRow, THICK, WAIST, MID, sub, add, mul, dot, len, norm, cross, clamp01 };
