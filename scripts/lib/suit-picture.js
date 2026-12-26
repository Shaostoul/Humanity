// THE SPACE SUIT'S PICTURE (docs/design/bodies-from-bones.md, the suit, 2026-12-24): how light its cloth
// is and how high it stands, worked out at every texel from where that texel lies on the body, so seams
// meet, limbs' lines run round them and one picture fits both sides (scripts/lib/suit-shape.js `pack`).
//
// What is drawn is what a squeeze suit is made of: panels of open weave (the person's own colour, and
// dark), raised lines that cross in long diamonds (they run where skin does not stretch, so the suit
// bends with the body and holds its shape), pads with holes where the body curves inward (under the
// arms, the small of the back, behind the knees), flat sewn seams with a stitch on each side, and ribbed
// hems. The colour half is a TONE: 1 is the person's colour as chosen, less is darker cloth.
//
// Lengths in metres on the raw base mesh; heights in millimetres.

'use strict';
const texture = require('./garment-texture.js');
const { fillGaps } = require('./skin-texture.js');
const { pack, unpack, insideHem, sub, add, mul, dot, len, norm, cross } = require('./suit-shape.js');

/** The picture's side in texels: a texel is 0.4 to 0.8 mm of cloth. */
const SIZE = 2048;
/** How light the dark panels are beside the person's colour. */
const DARK = 0.13;

const { PI } = Math;
/** 0 at `a`, 1 at `b`, eased (`a` may be the larger). */
const ease = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
/** 1 on a line `w` wide at distance `d` from its middle, soft at its edges. */
const stripe = (d, w) => 1 - ease(w / 2, w / 2 + 0.0007, d);
const wrap = (a) => ((a + 3 * PI) % (2 * PI)) - PI;

/** A limb from `a` to `b`: how far along it a place is, its angle round it (0 towards `out`) and how far from its middle. */
function limb(a, b, out) {
  const d = norm(sub(b, a)), o = norm(sub(out, mul(d, dot(out, d)))), q = cross(d, o);
  return { long: len(sub(b, a)), at: (p) => { const r = sub(p, a), t = dot(r, d), e = sub(r, mul(d, t)); return [t, Math.atan2(dot(e, q), dot(e, o)), len(e)]; } };
}
/** Two limb readings blended (`w` of the second), angles the short way round. */
const between = (x, y, w) => [x[0] * (1 - w) + y[0] * w, x[1] + wrap(y[1] - x[1]) * w, x[2] * (1 - w) + y[2] * w];

/** The distance to the nearest of the lines that wind round a limb `n` at a time, `k` turns' worth a metre, both ways. */
function crossing(n, k, along, angle, radius) {
  const steep = Math.hypot(n / (2 * PI * radius), k);
  const one = (s) => { const v = (n * angle) / (2 * PI) + s * k * along; return Math.abs(v - Math.round(v)) / steep; };
  return Math.min(one(1), one(-1));
}

/** Where the body's texture is cut (under the arm, inside the leg, down the back, across the shoulder blades), left side: sewn there. */
function cuts({ faces, inside, X }) {
  const edges = new Map();
  for (const f of faces) {
    if (f.every(([v]) => inside[v] <= 0)) continue;
    f.forEach(([v, t], i) => {
      const [w, u] = f[(i + 1) % f.length], key = `${Math.min(v, w)} ${Math.max(v, w)}`;
      if (!edges.has(key)) edges.set(key, []);
      edges.get(key).push(v < w ? `${t} ${u}` : `${u} ${t}`);
    });
  }
  const CELL = 0.02, REACH = 0.008, grid = new Map();
  const cell = (p, by) => [0, 1, 2].map((k) => Math.floor((p[k] + by) / CELL));
  for (const [key, [a, b]] of edges) {
    if (b === undefined || a === b) continue;
    const [p, q] = key.split(' ').map((v) => X[+v]);
    if (p[0] < -1e-4 || q[0] < -1e-4) continue;
    const s = { p, d: norm(sub(q, p)), l: len(sub(q, p)) };
    const lo = cell(p.map((x, k) => Math.min(x, q[k])), -REACH), hi = cell(p.map((x, k) => Math.max(x, q[k])), REACH);
    for (let x = lo[0]; x <= hi[0]; x++) for (let y = lo[1]; y <= hi[1]; y++) for (let z = lo[2]; z <= hi[2]; z++) {
      const k = `${x} ${y} ${z}`;
      if (!grid.has(k)) grid.set(k, []);
      grid.get(k).push(s);
    }
  }
  return (at) => (grid.get(cell(at, 0).join(' ')) || []).reduce((m, { p, d, l }) => {
    const r = sub(at, p);
    return Math.min(m, len(sub(r, mul(d, Math.min(l, Math.max(0, dot(r, d)))))));
  }, 9);
}

/** Where every texel lies on the body (left side), and which are legs. A texel just off the cloth takes the nearest face's place. */
function places({ verts, faces }, size) {
  const P = new Float32Array(size * size * 3), on = new Uint8Array(size * size); // 0 off, 1 top, 2 legs
  for (const past of [1.6, 0.02]) for (const f of faces) for (let k = 1; k + 1 < f.length; k++) {
    const c = [f[0], f[k], f[k + 1]];
    const [a, b, d] = c.map((x) => pack(x.uv, f.legs).map((q) => q * size - 0.5));
    const at = c.map((x) => verts[x.b].at);
    const area = (b[0] - a[0]) * (d[1] - a[1]) - (b[1] - a[1]) * (d[0] - a[0]);
    if (Math.abs(area) < 1e-6) continue;
    const slack = [[b, d], [d, a], [a, b]].map(([p, q]) => (past * Math.hypot(q[0] - p[0], q[1] - p[1])) / Math.abs(area));
    const g = Math.ceil(past), lo = (i) => Math.max(0, Math.floor(Math.min(a[i], b[i], d[i])) - g), hi = (i) => Math.min(size - 1, Math.max(a[i], b[i], d[i]) + g);
    for (let y = lo(1); y <= hi(1); y++) for (let x = lo(0); x <= hi(0); x++) {
      const wb = ((x - a[0]) * (d[1] - a[1]) - (y - a[1]) * (d[0] - a[0])) / area, wc = ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / area, wa = 1 - wb - wc;
      if (wa < -slack[0] || wb < -slack[1] || wc < -slack[2]) continue;
      const i = y * size + x;
      P[i * 3] = wa * Math.abs(at[0][0]) + wb * Math.abs(at[1][0]) + wc * Math.abs(at[2][0]);
      for (const q of [1, 2]) P[i * 3 + q] = wa * at[0][q] + wb * at[1][q] + wc * at[2][q];
      on[i] = f.legs ? 2 : 1;
    }
  }
  return { P, on };
}

/** The front panel's edge: how far from the middle (in texture units) at each height of the picture, a waist in it. */
const EDGE = [[0.1, 0.125], [0.2, 0.118], [0.233, 0.11], [0.318, 0.086], [0.4, 0.068], [0.452, 0.063], [0.5, 0.066], [0.553, 0.077], [0.62, 0.09]];
function panelEdge(v) {
  let k = 0;
  while (k < EDGE.length - 2 && v > EDGE[k + 1][0]) k++;
  const slope = (i) => (i <= 0 || i >= EDGE.length - 1 ? 0 : (EDGE[i + 1][1] - EDGE[i - 1][1]) / (EDGE[i + 1][0] - EDGE[i - 1][0]));
  const [a, b] = [EDGE[k], EDGE[k + 1]], h = b[0] - a[0], t = Math.min(1, Math.max(0, (v - a[0]) / h)), t2 = t * t, t3 = t2 * t;
  return (2 * t3 - 3 * t2 + 1) * a[1] + (t3 - 2 * t2 + t) * h * slope(k) + (3 * t2 - 2 * t3) * b[1] + (t3 - t2) * h * slope(k + 1);
}

/** Tone and height at every texel: { size, tone, high, P, on }. */
function paint(suit, size = SIZE) {
  const { joint, hems } = suit.src;
  const { P, on } = places(suit, size);
  const sewn = cuts(suit.src);
  const shoulder = joint('upperarm01.L'), elbow = joint('lowerarm01.L'), hip = joint('upperleg01.L'), knee = joint('lowerleg01.L');
  const neck = joint('neck01'), root = joint('root'), back = joint('spine01'), collar = joint('clavicle.L');
  const upperArm = limb(shoulder, elbow, [1, 1, 0]), foreArm = limb(elbow, joint('wrist.L'), [1, 1, 0]), collarBone = limb(collar, shoulder, [0, 1, 0]);
  const thigh = limb(hip, knee, [1, 0, 0]), shin = limb(knee, joint('foot.L'), [1, 0, 0]);
  // Round the chest and waist: an oval, by the length of its edge, so the lines are as far apart in front as at the sides.
  const midZ = joint('spine03')[2] + 0.03, WIDE = 0.155, DEEP = 0.105, oval = [0];
  for (let k = 1; k <= 720; k++) { const q = ((k - 0.5) * PI) / 360; oval.push(oval[k - 1] + (Math.hypot(WIDE * Math.cos(q), DEEP * Math.sin(q)) * PI) / 360); }
  const round = (p) => { let q = Math.atan2(p[0] / WIDE, (p[2] - midZ) / DEEP); if (q < 0) q += 2 * PI; const x = (q * 360) / PI, k = Math.min(719, Math.floor(x)); return ((oval[k] + (oval[k + 1] - oval[k]) * (x - k)) / oval[720]) * 2 * PI; };
  const sleeveCut = [[collar[0] + 0.035, neck[1], collar[2]], norm([1, 0.62, 0])], legCut = [[0.02, hip[1] - 0.115, 0], norm([0.62, -1, 0])];
  const past = ([a, n], p) => dot(sub(p, a), n);
  const pad = (at, r0, r1, p) => 1 - ease(r0, r1, len(sub(p, at)));

  const tone = new Float32Array(size * size), high = new Float32Array(size * size);
  const step = SIZE / size; // the weave is counted in texels of the full size
  for (let i = 0; i < size * size; i++) {
    if (!on[i]) { tone[i] = 0.5; continue; }
    const p = [P[i * 3], P[i * 3 + 1], P[i * 3 + 2]], x = i % size, y = Math.floor(i / size), legs = on[i] === 2;
    const sleeve = legs ? -1 : past(sleeveCut, p), leg = legs ? past(legCut, p) : -1;
    // Which panel (`edge` below 0: the person's colour), the nearest seam, the lines and the pads.
    let edge, seam, line, soft, along, about;
    if (sleeve > 0) {
      const u = upperArm.at(p);
      let at = between(u, foreArm.at(p).map((q, k) => (k ? q : q + upperArm.long)), ease(-0.03, 0.03, u[0] - upperArm.long));
      at = between(at, collarBone.at(p).map((q, k) => (k ? q : q - collarBone.long)), ease(0.05, -0.05, u[0]));
      const yoke = len(sub(p, [0, neck[1] - 0.01, neck[2] - 0.01])) - 0.125;
      edge = Math.min((Math.abs(at[1]) - (0.95 - 0.3 * ease(0, 0.5, at[0]))) * at[2], yoke);
      seam = Math.min(Math.abs(edge), sleeve);
      line = crossing(3, 5.5, ...at) + 0.003 * ease(-0.01, -0.05, u[0]);
      soft = pad(add(shoulder, [-0.005, -0.075, -0.01]), 0.02, 0.055, p);
      [along, about] = [at[0], at[1] * at[2]];
    } else if (leg > 0) {
      const t = thigh.at(p), at = between(t, shin.at(p).map((q, k) => (k ? q : q + thigh.long)), ease(-0.04, 0.04, t[0] - thigh.long));
      const half = 0.8 - 0.42 * ease(0.1, 0.6, at[0]) + 0.25 * ease(0.62, 0.8, at[0]);
      edge = (Math.abs(at[1] + 0.55 * (1 - ease(0.25, 0.55, at[0]))) - half) * at[2];
      seam = Math.min(Math.abs(edge), leg);
      line = crossing(4, 4.2, ...at);
      soft = pad(add(knee, [0, 0, -0.055]), 0.03, 0.06, p);
      [along, about] = [at[0], at[1] * at[2]];
    } else {
      const front = p[2] > midZ - 0.02, [u, v] = unpack([(x + 0.5) / size, (y + 0.5) / size], legs);
      const up = (p[1] - root[1]) / (neck[1] - root[1]);
      const side = front ? (u - panelEdge(v)) * 1.75 : p[0] - (0.085 + 0.055 * ease(0.35, 0.95, up) + 0.035 * ease(0.25, -0.15, up));
      const point = (front ? root[1] + 0.05 + 0.75 * p[0] : root[1] + 0.135 + 0.45 * p[0]) - p[1];
      edge = Math.max(side, point * 0.8);
      seam = Math.min(Math.abs(edge), legs ? -leg : -sleeve);
      // The lines thin out to nothing below the waist's point, front and back.
      const fade = Math.max(ease(0.1, 0.14, p[0]), ease(root[1] + 0.02, root[1] + 0.1, p[1]));
      // (Half a turn on from the hips, so that the front of the chest lies in the middle of a diamond, not on a crossing.)
      line = crossing(6, 4.6, p[1] - root[1] + 0.5 / 4.6, round(p), oval[720] / (2 * PI)) + 0.003 * (1 - fade);
      soft = Math.max(p[2] < midZ ? 1 - ease(0.045, 0.075, Math.hypot(p[0], (p[1] - back[1] + 0.03) * 0.8)) : 0, legs ? 0 : pad(add(shoulder, [-0.03, -0.09, -0.01]), 0.03, 0.06, p));
      [along, about] = [p[1], Math.atan2(p[0], p[2] - midZ) * Math.hypot(p[0], p[2] - midZ)];
    }
    seam = Math.min(seam, sewn(p));
    const own = edge < 0;
    let hem = 9;
    for (const h of hems) if (h.side >= 0 && (h.id === 'neck' ? p[0] < 0.13 && p[1] > 1.3 : h.id === 'ankle' ? p[1] < 0.4 : sleeve > 0.1)) hem = Math.min(hem, Math.abs(insideHem(h, p)));

    let H = 0, T = own ? 1 : DARK;
    if (hem < 0.022) {
      // The hem: thicker, ribbed.
      T = own ? 0.8 : 0.1;
      H = 0.35 - 0.12 * (0.5 + 0.5 * Math.cos((2 * PI * hem) / 0.0022));
    } else {
      // The open weave: rows of holes `every` texels apart, every other row half a step along.
      const holes = (every, r0, r1) => {
        const row = ((y + 0.5) * step) / (every / 2), r = Math.round(row), c = ((x + 0.5) * step) / every + (r & 1 ? 0.5 : 0);
        return 1 - ease(r0 * every, r1 * every, Math.hypot((c - Math.round(c)) * every, ((row - r) * every) / 2));
      };
      const raised = stripe(line, 0.0026), open = 1 - Math.max(raised, stripe(seam, 0.006));
      const small = holes(8, 0.11, 0.26) * open * (1 - soft), large = holes(16, 0.17, 0.27) * open * soft;
      H = 0.75 * raised - (own ? 0.22 : 0.3) * small - 0.8 * large;
      T *= (1 - (own ? 0.45 : 0.35) * small) * (1 - 0.6 * large);
      T = T * (1 - raised) + raised * (own ? 0.62 : 0.3);
    }
    // A flat seam: a low band, a groove down its middle, a row of stitches on each side.
    const hemSeam = Math.abs(hem - 0.022);
    for (const s of [seam, hem < 0.026 ? hemSeam : 9]) {
      const band = stripe(s, 0.0062);
      if (band <= 0) continue;
      H += 0.3 * band - 0.55 * (1 - ease(0.0002, 0.0009, s));
      T *= 1 - 0.35 * (1 - ease(0.0002, 0.0011, s));
      const stitch = Math.abs(((along + about * 0.5) / 0.0032) % 1) < 0.62 ? stripe(Math.abs(s - 0.0021), 0.0008) : 0;
      H += 0.25 * stitch;
      T = T * (1 - 0.5 * stitch) + 0.275 * stitch;
    }
    tone[i] = T; high[i] = H;
  }
  return { size, tone, high, P, on };
}

/** The picture as the game's garments are packed (RGBA, sRGB; +y up the picture), and each part's mean tone. */
function prepare(suit, size = SIZE) {
  const { tone, high, P, on } = paint(suit, size);
  const colour = new Uint8Array(size * size * 4), normals = new Uint8Array(size * size * 4);
  const sums = [[0, 0], [0, 0]];
  // A texel's width on the cloth in millimetres, one way; 0.6 where a neighbour is off the cloth or across a cut.
  const wide = (a, b) => { const d = Math.hypot(P[a * 3] - P[b * 3], P[a * 3 + 1] - P[b * 3 + 1], P[a * 3 + 2] - P[b * 3 + 2]) * 1000; return on[a] && on[a] === on[b] && d < 4 * (SIZE / size) ? d : 1.2 * (SIZE / size); };
  for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
    const i = y * size + x, o = i * 4;
    const [l, r, t, b] = [y * size + Math.max(0, x - 1), y * size + Math.min(size - 1, x + 1), Math.max(0, y - 1) * size + x, Math.min(size - 1, y + 1) * size + x];
    const flat = !on[i] || !on[l] || !on[r] || !on[t] || !on[b];
    const gx = flat ? 0 : (high[r] - high[l]) / Math.max(0.3, wide(l, r)), gy = flat ? 0 : (high[b] - high[t]) / Math.max(0.3, wide(t, b));
    const n = Math.hypot(gx, gy, 1), v = texture.toSrgb(Math.min(1, Math.max(0, tone[i])));
    colour.set([v, v, v, 255], o);
    normals.set([texture.toSrgb(0.5 - (0.5 * gx) / n), texture.toSrgb(0.5 + (0.5 * gy) / n), texture.toSrgb(0.5 + 0.5 / n), 255], o);
    if (on[i]) { sums[on[i] - 1][0] += tone[i]; sums[on[i] - 1][1] += 1; }
  }
  // Off the cloth, the colour nearest: the smaller levels mix a little of it into the edges.
  fillGaps(colour, on, size);
  const [top, legs] = sums.map(([s, n]) => Math.round((s / n) * 10000) / 10000);
  return { size, colour, normals, tones: { top, legs } };
}

module.exports = { SIZE, DARK, paint, prepare };
