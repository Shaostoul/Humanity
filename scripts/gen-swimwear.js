#!/usr/bin/env node
// SWIMWEAR, MADE (docs/design/bodies-from-bones.md, "Swimwear", 2026-12-31): a plain one-piece swimsuit with wide straps and short
// legs, and swim shorts to the middle of the thigh. They lie on the skin and follow it at every body shape, so a body is judged
// in them (operator, 2026-12-29: "A swim suit is acceptable attire. If we see the skin and it looks right then we know anything we
// put on top should look right too."). Our own design, cut from MakeHuman's CC0 base mesh:
//
//   assets/models/characters/swim/<id>.bin, .dds   the cloth and its picture (scripts/lib/shell-garment.js)
//   data/characters/swimwear.ron                   their rows, like those of garments.ron
//   assets/models/characters/swim/SOURCE.md        where it comes from, the files' hashes
//
//   node scripts/gen-swimwear.js           write everything (needs the MakeHuman sources)
//   node scripts/gen-swimwear.js --check   exit 1 if a committed file differs (without the sources: against SOURCE.md's hashes)
//
// How it follows the skin: near you the game draws bare skin as a smooth surface through MakeHuman's points (Loop's
// subdivision, crates/humanity-animation/src/finer.rs). A point of this cloth is a fixed blend of those same points, the one that gives
// its place on that smooth surface, so it lies on the skin whatever the sliders do. Deterministic.

'use strict';
const shape = require('./lib/suit-shape.js');
const shell = require('./lib/shell-garment.js');
const texture = require('./lib/garment-texture.js');
const body = require('./gen-makehuman-body.js');
const { add, sub, mul, dot, len, norm, cross, combine, placeRow, span } = shape;

const DIR = 'assets/models/characters/swim';
const RON = 'data/characters/swimwear.ron';
const NOTE = `${DIR}/SOURCE.md`;
const SIZE = 512;
/** The cloth stands this far off the skin, metres; where a hem ends it goes in under the skin, which dips a little there (`look.rs` lays it under the cloth). */
const THICK = 0.0016, UNDER = -0.0050;
/** The skin ends this far inside a hem, cut along a line of its own; nearer it stays, so no gap opens at the hem. Further in nothing may show
 * between the legs and at the chest in any pose: cloth is pulled straight there and bends otherwise than skin. */
const HIDE_IN = 0.0015; // (At 4 mm the corner of a neckline still folded through in a crouch, at 2.5 a large thigh beside the hem; 1 mm showed 16 places on shorts.)
/** A point this near a hem goes onto it, so that no slivers are cut. */
const SNAP = 0.0008;
/** The picture runs from the hem this far into the cloth; further in it is plain. */
const HEM_M = 0.03;

// ── The cuts: above 0 is cloth, 0 is its hem (about metres, on the raw base figure) ─────────────────────
const ellipse = (x, y, cx, cy, rx, ry) => (Math.hypot((x - cx) / rx, (y - cy) / ry) - 1) * Math.min(rx, ry);
/** The smaller of two, the corner between them rounded over `k`. */
const both = (a, b, k = 0.012) => { const h = Math.max(0, k - Math.abs(a - b)) / k; return Math.min(a, b) - h * h * k * 0.25; };
const CUT = {
  // One piece: a round neck, lower at the back; wide straps; legs to just under the seat.
  swimsuit: ([x0, y, z]) => {
    const x = Math.abs(x0), front = shape.clamp01((z + 0.005) / 0.05);
    const neck = y > 1.22 ? ellipse(x, y, 0, 1.43, 0.064, 0.145 * front + 0.19 * (1 - front)) : 1;
    return both(both(neck, ellipse(x, y, 0.2, 1.37, 0.094, 0.125)), y - (0.752 + 0.1 * Math.max(0, x - 0.06)));
  },
  // Shorts: from under the navel, a little higher at the back, to the middle of the thigh.
  swim_shorts: ([, y, z]) => both(0.955 + 0.02 * shape.clamp01((0.05 - z) / 0.1) - y, y - 0.63),
};
const ROWS = {
  swimsuit: { tags: ['female', 'sport', 'skin_tight'] },
  swim_shorts: { tags: ['male', 'sport', 'skin_tight'] },
};
const IDS = Object.keys(CUT);

/** The body as triangles one step finer (Loop), each point a blend of base points at its place on the smooth surface. */
function fineBody(src) {
  const { X, faces } = src, tris = [];
  for (const f of faces) {
    const [a, b, c, d] = f.map(([v]) => v);
    if (d === undefined) tris.push([a, b, c]);
    else if (len(sub(X[a], X[c])) <= len(sub(X[b], X[d]))) tris.push([a, b, c], [a, c, d]);
    else tris.push([a, b, d], [b, c, d]);
  }
  const n = X.length, near = X.map(() => []), edges = new Map(), list = [];
  const edge = (a, b, across) => {
    const k = a < b ? a * n + b : b * n + a;
    if (!edges.has(k)) { edges.set(k, list.length); list.push([a, b, []]); near[a].push(b); near[b].push(a); }
    list[edges.get(k)][2].push(across);
    return n + edges.get(k);
  };
  const fine = [];
  for (const [a, b, c] of tris) { const x = edge(a, b, c), y = edge(b, c, a), z = edge(c, a, b); fine.push([a, x, z], [x, b, y], [z, y, c], [x, y, z]); }
  const open = new Set(list.filter((e) => e[2].length !== 2).flatMap(([a, b]) => [a, b]));
  const one = (v) => ({ w: new Map([[v, 1]]), d: [0, 0, 0] });
  const ring = (l) => (l.length === 3 ? 3 / 16 : 3 / (8 * l.length));
  const rows = X.map((_, v) => { const l = near[v]; if (open.has(v) || !l.length) return one(v); const k = ring(l); return combine([[one(v), 1 - l.length * k], ...l.map((j) => [one(j), k])]); });
  for (const [a, b, o] of list) rows.push(o.length === 2 ? combine([[one(a), 0.375], [one(b), 0.375], [one(o[0]), 0.125], [one(o[1]), 0.125]]) : combine([[one(a), 0.5], [one(b), 0.5]]));
  // Where each finer point ends up when the steps go on for ever.
  const about = rows.map(() => new Set());
  for (const t of fine) for (let i = 0; i < 3; i++) { about[t[i]].add(t[(i + 1) % 3]); about[t[i]].add(t[(i + 2) % 3]); }
  const last = (v) => { const l = [...about[v]].sort((a, b) => a - b), k = 1 / (3 / (8 * ring(l)) + l.length); return combine([[rows[v], 1 - l.length * k], ...l.map((j) => [rows[j], k])]); };
  return { tris, fine, rows, last, places: rows.map((r) => placeRow(r, X)) };
}

/** The cuts are lines on the raw base figure, and waves on the one people have, whose points lie otherwise by a few millimetres each: the
 * neckline showed them (2027-01-01). So each place takes what the straightest field through the 4 cm round it says, measured on that figure. */
function straight(cuts, places) {
  const CELL = 0.04, WIDE = 0.018, cell = (p) => p.map((x) => Math.floor(x / CELL)), grid = new Map();
  places.forEach((p, v) => { if (cuts[v] === null) return; const k = cell(p).join(); if (!grid.has(k)) grid.set(k, []); grid.get(k).push(v); });
  return cuts.map((f, v) => {
    if (f === null || Math.abs(f) > 0.05) return f;
    const p = places[v], c = cell(p), A = Array.from({ length: 4 }, () => [0, 0, 0, 0, 0]);
    for (let i = -1; i < 2; i++) for (let j = -1; j < 2; j++) for (let k = -1; k < 2; k++) for (const q of grid.get([c[0] + i, c[1] + j, c[2] + k].join()) || []) {
      const d = sub(places[q], p), l = len(d);
      if (l > CELL || Math.sign(places[q][0]) * Math.sign(p[0]) < 0 && Math.abs(p[0]) > CELL) continue;
      const w = Math.exp(-((l / WIDE) ** 2)), e = [1, d[0] / WIDE, d[1] / WIDE, d[2] / WIDE];
      for (let a = 0; a < 4; a++) { for (let b = 0; b < 4; b++) A[a][b] += w * e[a] * e[b]; A[a][4] += w * e[a] * cuts[q]; }
    }
    for (let a = 1; a < 4; a++) A[a][a] += 0.02 * A[0][0];
    for (let a = 0; a < 4; a++) { const row = A[a].map((x) => x / A[a][a]); A[a] = row; for (let b = 0; b < 4; b++) if (b !== a) { const t = A[b][a]; A[b] = A[b].map((x, i) => x - t * row[i]); } }
    return A[0][4];
  });
}

/** `worn`: where the base points lie on the figure people have, on which the cloth is cut. */
function make(id, src, fb, worn) {
  const { X, joint } = src, cut = CUT[id], own = fb.places.map((p, v) => (inTrunk(src, fb, v) ? cut(p) : null));
  const even = worn ? straight(own, fb.rows.map((r) => placeRow(r, worn))) : own, depth = even.map((d) => d ?? -1).map((d) => (Math.abs(d) < SNAP ? 0 : d));
  const points = [], at = new Map();
  const point = (key, row, f) => { if (!at.has(key)) { at.set(key, points.length); points.push({ row, f }); } return at.get(key); };
  const whole = (v) => point(`${v}`, fb.last(v), Math.max(0, depth[v]));
  const cloth = [];
  for (const t of fb.fine) {
    if (t.every((v) => depth[v] <= 0)) continue;
    const poly = [];
    t.forEach((a, i) => {
      const b = t[(i + 1) % 3];
      if (depth[a] >= 0) poly.push(whole(a));
      if (depth[a] * depth[b] >= 0) return;
      const [lo, hi] = a < b ? [a, b] : [b, a], k = depth[lo] / (depth[lo] - depth[hi]);
      poly.push(point(`${lo}-${hi}`, combine([[fb.last(lo), 1 - k], [fb.last(hi), k]]), 0));
    });
    cloth.push(poly);
  }
  // Its hems: the edges only one face has.
  const sides = new Map(), side = (a, b) => `${Math.min(a, b)}-${Math.max(a, b)}`;
  for (const f of cloth) f.forEach((a, i) => { const b = f[(i + 1) % f.length], k = side(a, b); sides.set(k, sides.has(k) ? null : [a, b]); });
  const hems = [...sides.values()].filter(Boolean);
  // Across the seat and between the legs cloth is pulled straight; elsewhere it lies on the skin, whatever its size there.
  const rim = new Set(hems.flat()), hip = joint('upperleg01.L')[1];
  const stretch = (inside, share) => {
    const now = points.map((p) => placeRow(p.row, X)), set = new Set();
    now.forEach((p, i) => { if (!rim.has(i) && inside(p)) set.add(i); });
    for (const [v, r] of span(points.map((p) => p.row), cloth, now, set, 'tight')) {
      // (Less towards a hem: there skin is drawn close under the cloth.)
      const s = share * shape.clamp01((points[v].f - HIDE_IN * 2) / HEM_M);
      points[v].row = combine([[points[v].row, 1 - s], [r, s]]);
    }
  };
  stretch((p) => p[2] < 0.02 && Math.abs(p[1] - hip) < 0.11 && Math.abs(p[0]) < 0.03, 0.85);
  stretch((p) => p[1] > hip - 0.13 && p[1] < hip + 0.03 && Math.abs(p[0]) < 0.026, 1);
  // Off the skin by the cloth's thickness, along the way the surface faces.
  const places = points.map((p) => placeRow(p.row, X)), out = points.map(() => [0, 0, 0]);
  for (const f of cloth) for (let k = 2; k < f.length; k++) { const n = cross(sub(places[f[k - 1]], places[f[0]]), sub(places[f[k]], places[f[0]])); for (const v of [f[0], f[k - 1], f[k]]) out[v] = add(out[v], n); }
  const sheet = [], drawn = [], faces = [];
  const put = (i, off, into) => {
    const r = points[i].row, d = mul(norm(out[i]), off), shares = [...r.w].filter(([, x]) => Math.abs(x) > 1e-4).sort((a, b) => a[0] - b[0]), all = shares.reduce((s, [, x]) => s + x, 0);
    const fixed = shares.map(([v, x]) => [v, x / all]);
    sheet.push({ p: add(places[i], d), shares: fixed, d });
    const p = places[i];
    // (Across, from the front's middle to the back's on either side: once round, it jumped at the back from the picture's one edge to the
    // other, and a thread of the half beside it, its relief, showed down the back in yellow.)
    drawn.push([sheet.length - 1, [0.03 + 0.94 * Math.abs(Math.atan2(p[0], p[2])) / Math.PI, into ?? Math.min(0.98, 0.02 + (points[i].f / HEM_M) * 0.96)]]);
    return sheet.length - 1;
  };
  points.forEach((_, i) => put(i, THICK));
  for (const f of cloth) for (let k = 2; k < f.length; k++) faces.push({ part: 'cloth', t: [f[0], f[k - 1], f[k]] });
  // The hem's lip, from the cloth's edge in under the skin.
  const low = new Map(), lip = (i) => { if (!low.has(i)) low.set(i, put(i, UNDER, 0.01)); return low.get(i); };
  for (const [a, b] of hems) { const [x, y] = [lip(a), lip(b)]; faces.push({ part: 'hem', t: [b, a, x] }, { part: 'hem', t: [b, x, y] }); }
  // Left out of the body's drawing: every base point whose faces all lie well inside the hems.
  // How far inside is measured from the hem itself on the figure people have: by the cuts' own numbers the skin ended up to a centimetre in,
  // where they change unevenly from point to point, and came out there in a crouch (2027-01-01).
  const line = hems.map((h) => h.map((i) => placeRow(points[i].row, worn)));
  const away = (p) => line.reduce((m, [a, b]) => { const e = sub(b, a), q = sub(p, a), t = shape.clamp01(dot(q, e) / (dot(e, e) || 1)); return Math.min(m, len(sub(q, mul(e, t)))); }, 0.1);
  const deep = X.map((_, v) => src.region(v) !== undefined), base = X.map((_, v) => Math.sign(depth[v]) * (src.region(v) === undefined ? 0.1 : away(worn[v])));
  for (const f of src.faces) if (f.some(([v]) => base[v] < HIDE_IN)) for (const [v] of f) deep[v] = false;
  const hidden = deep.flatMap((h, v) => (h ? [v] : []));
  // The faces beside them that reach in under the cloth are cut where it is that deep: how deep their corners lie.
  const rest = new Set(src.faces.filter((f) => f.some(([v]) => base[v] > HIDE_IN) && !f.every(([v]) => deep[v])).flatMap((f) => f.map(([v]) => v)));
  const under = [...rest].sort((a, b) => a - b).map((v) => [v, Math.max(-0.1, base[v] - HIDE_IN)]);
  return { src, points: sheet, drawn, faces, hidden, under };
}

/** Is a point of the finer body on the trunk or a thigh: the arms hang beside them at the same height. */
function inTrunk(src, fb, v) {
  const of = v < src.X.length ? [v] : [...fb.rows[v].w.keys()];
  return of.every((k) => ['torso', 'hips', 'thighs', 'neck', 'upper_arms'].includes(src.region(k))) && (Math.abs(fb.places[v][0]) < 0.185 || fb.places[v][1] < 1.0);
}

// ── The picture: plain cloth, its hem a band with one seam ─────────────────────────────
const CLOTH = { c: [0.016, 0.055, 0.085], coat: 0.12, rough: 0.62, back: 0.04 };
function paint(u, v) {
  const mm = ((v - 0.02) / 0.96) * HEM_M * 1000;
  const seam = shell.near(mm - 9, 0.5, 0.6), band = 1 - shape.clamp01((mm - 8) / 1.2);
  return shell.tone(shell.mix(CLOTH, { ...CLOTH, c: [0.03, 0.095, 0.14] }, band * 0.7), 1 - 0.55 * seam);
}

function makeAll() {
  const src = shape.source(), fb = fineBody(src), files = [], made = {}, { bodies: figures } = body.build(body.DEFAULT_SRC);
  let rows = '';
  const pic = shell.picture(paint, SIZE), { dds } = texture.encodeHalves(pic.colour, pic.coat, SIZE, false);
  for (const id of IDS) {
    const g = make(id, src, fb, figures[id === 'swimsuit' ? 'female' : 'male'].base.P0), colour = shell.meanColour(g, pic.colour, SIZE);
    files.push([`${DIR}/${id}.bin`, shell.bin(g)], [`${DIR}/${id}.dds`, dds]);
    rows += shell.row({ id, kind: 'Clothes', dir: DIR, size: SIZE, colour, covers: [], tags: ROWS[id].tags });
    made[id] = { points: g.points.length, triangles: g.faces.length, hidden: g.hidden.length };
  }
  files.push([RON, Buffer.from(`// GENERATED by scripts/gen-swimwear.js: never edit by hand, change the converter and run it again\n// (docs/design/bodies-from-bones.md, "Swimwear"). Each a garment like those of garments.ron; \`skin_tight\`: it lies on the\n// skin and follows it, hides what its file lists, and covers no region whole, so that the skin beside it stays as fine as bare skin.\n(\n    garments: [\n${rows}    ],\n)\n`)]);
  files.push([NOTE, Buffer.from(`# Swimwear: where it comes from\n\nMade by \`scripts/gen-swimwear.js\` (HumanityOS, bodies from bones, 2026-12-31). Do not edit these files by hand: change the\nconverter and run it again.\n\n## Licence\n\nOur own design, under **CC0 1.0 Universal** (https://creativecommons.org/publicdomain/zero/1.0/), like the body it is\ncut from: MakeHuman's base mesh, CC0 (\`../makehuman/SOURCE.md\` has the record and the inputs' hashes).\n\n## Output hashes (SHA-256)\n\n\`node scripts/gen-swimwear.js --check\` compares the files with these when the sources are not on the machine.\n\n${files.map(([r, b]) => `- \`${r}\` \`${shell.sha256(b)}\``).join('\n')}\n`)]);
  return { files, made };
}

if (require.main === module) shell.main('scripts/gen-swimwear.js', 'the swimwear files', NOTE, makeAll);
module.exports = { DIR, RON, NOTE, IDS, CUT, make, fineBody };
