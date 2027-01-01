#!/usr/bin/env node
// A cloth cap, a hard hat and a wool hat (docs/design/bodies-from-bones.md, "Hats of our own"): binds the shapes of scripts/lib/hat-shape.js to
// MakeHuman's base mesh (CC0, the mesh both bodies share), paints them and writes
//   assets/models/characters/hats/cap, hard_hat and wool_hat (.bin, .dds), SOURCE.md   the garments and their pictures
//   data/characters/hats.ron                                                            their rows
// A picture's left half is its colour, its right half how each place shines, which the finish "helmet" reads (scripts/gen-helmet.js).
//
//   node scripts/gen-hats.js            write them (needs the MakeHuman sources)
//   node scripts/gen-hats.js --check    fail when a file differs from what this makes
'use strict';

const body = require('./gen-makehuman-body.js');
const texture = require('./lib/garment-texture.js');
const suit = require('./lib/suit-shape.js');
const S = require('./lib/hat-shape.js');
const G = require('./lib/shell-garment.js');
const knit = require('./lib/knit-paint.js');
const { noise, mix, near, tone } = G;
const { sub, dot, norm } = suit;
const { clamp, smooth } = S;

const DIR = 'assets/models/characters/hats';
const RON = 'data/characters/hats.ron';
const NOTE = `${DIR}/SOURCE.md`;
const SIZE = 1024;
const HATS = ['cap', 'hard_hat', 'wool_hat'];
/** The base vertices a hat hangs on, so that it grows with the head every way: the crown, over both ears, the forehead and its corners,
 * the back of the head, and high on it behind and on both sides. */
const HEAD = [881, 5399, 11998, 983, 7018, 248, 5389, 5368, 7584, 880, 11975, 5374];

// ── Where each piece lies in the picture (v from, v to) ─────────────
const STRIP = {
  cap: { crown: [0.005, 0.60], inside: [0.625, 0.675], peak: [0.70, 0.965], button: [0.98, 0.995] },
  hard_hat: { shell: [0.005, 0.62], rim: [0.64, 0.74], inside: [0.76, 0.86], band: [0.88, 0.98] },
  wool_hat: { crown: [0.005, 0.50], cuff: [0.525, 0.70], inside: [0.72, 0.79], ball: [0.82, 0.99] },
};

/** A hat as a garment: points bound to the head, what is drawn of them, and how far round it is at each height of its crown. */
function make(id) {
  const src = suit.source(), { X, shared } = src, shape = S[id](src), { points, drawn, faces, point, draw, sew } = G.sewing(X);
  const stiff = body.unorm16([[shared.jointIndex.get('head'), 1]]), ways = HEAD.map((v) => norm(sub(X[v], S.MIDDLE)));
  const bind = (p) => {
    const d = norm(sub(p, S.MIDDLE)), w = ways.map((q) => Math.max(dot(d, q), 0) ** 6 + 0.002), all = w.reduce((a, b) => a + b, 0);
    return point(p, HEAD.map((v, i) => [v, w[i] / all]), stiff);
  };
  const strip = STRIP[id], place = (name, t) => strip[name][0] + (strip[name][1] - strip[name][0]) * t;
  // (Rings are sewn with their outside out when they go up the hat; `turned` for those that are seen from the other side.)
  const ring = (rows, name, v, turned) => sew(rows.map((r) => r.map(bind)), (r, k, n) => [k / n, place(name, v(r))], name, turned);
  const close = (row, n, tip, uv) => { const end = bind(tip); for (let k = 0; k < n; k++) faces.push({ part: 'top', t: [row[k], row[k + 1], draw(end, uv((k + 0.5) / n))] }); };
  if (id === 'cap') {
    const rows = shape.crown.length, inner = shape.inside.length + 1;
    ring([...shape.inside, shape.hem[0], shape.crown[0]], 'inside', (r) => r / inner);
    const d = ring(shape.crown, 'crown', (r) => r / rows);
    close(d.at(-1), shape.turns.length, shape.pole, (u) => [u, place('crown', 1)]);
    const half = shape.peak[0].length / 2;
    // (The upper side on the left of its strip, the under side on the right.)
    const b = shape.peak.map((r) => r.map(bind)), uv = (r, k) => [k < half ? (k / (half - 1)) * 0.49 : 0.51 + ((k - half) / (half - 1)) * 0.49, place('peak', shape.outs[r])];
    const g = b.map((r, i) => r.map((x, k) => draw(x, uv(i, k))));
    for (let r = 1; r < g.length; r++) for (let k = 0; k < 2 * half; k++) {
      const j = (k + 1) % (2 * half);
      if (k === half - 1 || k === 2 * half - 1) continue;
      faces.push({ part: 'peak', t: [g[r - 1][k], g[r - 1][j], g[r][j]].reverse() }, { part: 'peak', t: [g[r - 1][k], g[r][j], g[r][k]].reverse() });
    }
    const t = ring(shape.button, 'button', (r) => r / shape.button.length);
    close(t.at(-1), shape.button[0].length, [shape.pole[0], shape.pole[1] + 0.0042, shape.pole[2]], (u) => [u, place('button', 1)]);
  } else if (id === 'wool_hat') {
    ring([...shape.inside, shape.fold, shape.cuff[0]], 'inside', (r) => r / (shape.inside.length + 1));
    ring(shape.cuff, 'cuff', (r) => Math.min(r / (shape.cuff.length - 4), 1));
    const d = ring(shape.crown, 'crown', (r) => r / shape.crown.length);
    close(d.at(-1), shape.turns.length, shape.pole, (u) => [u, place('crown', 1)]);
    const b = ring(shape.ball, 'ball', (r) => r / shape.ball.length);
    close(b.at(-1), shape.ball[0].length, shape.tip, (u) => [u, place('ball', 1)]);
  } else {
    const rim = [...shape.rim, shape.shell[0]];
    ring([...shape.inside, shape.rim[0]], 'inside', (r) => r / shape.inside.length);
    ring(rim, 'rim', (r) => r / (rim.length - 1));
    const d = ring(shape.shell, 'shell', (r) => r / shape.shell.length);
    close(d.at(-1), shape.turns.length, shape.pole, (u) => [u, place('shell', 1)]);
    ring(shape.band, 'band', (r) => r / (shape.band.length - 1), true);
  }
  return { src, points, drawn, faces, hidden: [], shape };
}

// ── The pictures ────────────────────────────────────────────────────
const TWILL = { c: [0.050, 0.056, 0.078], coat: 0.25, rough: 0.78, back: 0.035 };
const THREAD = { c: [0.120, 0.128, 0.155], coat: 0.3, rough: 0.7, back: 0.035 };
const LINING = { c: [0.020, 0.021, 0.025], coat: 0.2, rough: 0.85, back: 0.03 };
const YELLOW = { c: [0.80, 0.46, 0.015], coat: 1, rough: 0.20, back: 0.045 };
const RED = { c: [0.300, 0.050, 0.036], coat: 0.02, rough: 0.92, back: 0.05 };
const CREAM = { c: [0.560, 0.500, 0.395], coat: 0.02, rough: 0.92, back: 0.05 };
const BLACK = { c: [0.018, 0.018, 0.020], coat: 0.4, rough: 0.55, back: 0.035 };

/** How many metres once round is at a height of the crown: `k` of the way from the edge to the top. */
function round(shape, k) {
  const at = (i) => { const low = shape.lowest[i]; return shape.at(shape.turns[i], low + (Math.PI / 2 - low) * k); };
  const p = shape.turns.map((_, i) => at(i));
  return p.reduce((s, q, i) => s + S.len(sub(p[(i + 1) % p.length], q)), 0);
}

function painter(id, { shape }) {
  const strip = STRIP[id], name = (v) => Object.keys(strip).find((n) => v <= strip[n][1] + 0.008) || Object.keys(strip).at(-1);
  const part = (n, v) => clamp((v - strip[n][0]) / (strip[n][1] - strip[n][0]));
  const wide = Array.from({ length: 33 }, (_, i) => round(shape, Math.min(i / 32, 0.995))), across = (k) => { const x = clamp(k) * 32, i = Math.min(Math.floor(x), 31); return wide[i] + (wide[i + 1] - wide[i]) * (x - i); };
  const HIGH = 0.135;
  if (id === 'cap') {
    // Twill: fine slanting ribs, a little uneven, a little faded where it is handled.
    const twill = (x, y) => { const rib = Math.sin((x + y) * 2 * Math.PI / 0.0046), spread = noise(x * 90, y * 90) * 0.6 + noise(x * 420, y * 420) * 0.4 - 0.5; return tone(TWILL, 1 + 0.05 * rib + 0.20 * spread); };
    const stitched = (m, off, along) => mix(m, THREAD, near(off, 0.00035, 0.0003) * (Math.abs(along / 0.0036 - Math.floor(along / 0.0036) - 0.5) < 0.34 ? 1 : 0));
    return (u, v) => {
      const n = name(v), t = part(n, v);
      if (n === 'inside') { const m = tone(LINING, 1 + 0.3 * (noise(u * 300, v * 300) - 0.5)); return stitched(m, (t - 0.8) * 0.03, u * 0.55); }
      if (n === 'button') return twill(u * 0.05, t * 0.01);
      if (n === 'peak') {
        const under = u > 0.5, s = (under ? (u - 0.51) / 0.49 : u / 0.49) * 2 - 1, long = shape.long * Math.max(1 - Math.abs(s) ** 2.5, 0) ** 0.62, y = t * long, x = s * 0.085;
        let m = twill(x, y);
        if (under) m = tone(m, 0.72);
        for (const row of [0.0045, 0.014, 0.0235, 0.033, 0.0425]) m = stitched(m, long - y - row, x);
        return tone(m, 1 - 0.45 * (1 - smooth(y / 0.005)) * (under ? 0 : 1) + 0.25 * near(long - y, 0.0004, 0.0012));
      }
      const k = t, w = across(k), y = k * HIGH, panel = ((u * shape.panels + 0.5) % 1 - 0.5) / shape.panels * w, middle = (((u * shape.panels) % 1) - 0.5) / shape.panels * w;
      // (The seams lie at the panels' ends: ahead, and every sixth of the way round.)
      let m = twill(u * w, y);
      m = tone(m, 1 - 0.55 * near(panel, 0.0002, 0.0007));
      m = stitched(stitched(m, Math.abs(panel) - 0.0032, y), y - 0.0075, u * w);
      const eye = Math.hypot(middle, (k - 0.60) * HIGH);
      m = mix(m, THREAD, near(eye - 0.0030, 0.0009, 0.0004));
      m = mix(m, { ...LINING, c: [0.006, 0.006, 0.007] }, near(eye, 0.0019, 0.0004));
      return tone(m, 1 + 0.12 * (noise(u * 7, k * 5) - 0.5));
    };
  }
  if (id === 'wool_hat') {
    const ROUND = 0.60, CABLES = 6, tall = 0.155;
    return (u, v) => {
      const n = name(v), t = part(n, v), x = u * ROUND;
      if (n === 'ball') return tone(CREAM, 0.72 + 0.20 * t + 0.34 * (noise(u * 46, t * 15) - 0.5) + 0.30 * (noise(u * 120, t * 40) - 0.5));
      if (n === 'inside') return tone(RED, 0.62 * knit.ribs(x, t * 0.05) * (1 + knit.fuzz(x, t)));
      if (n === 'cuff') return tone(RED, knit.ribs(x, t * shape.high) * (1 - 0.30 * near(t - 1, 0.01, 0.06)) * (1 + knit.fuzz(x, t * shape.high)));
      // Six cables that run up to the ball, and the stitches between them, which fade where they come close together.
      const k = 0.22 + 0.78 * t, w = across(k), y = t * tall, off = (((u * CABLES) % 1) - 0.5) / CABLES * w, close = smooth((t - 0.62) / 0.3);
      return tone(RED, (knit.knit(off, y, [0]) * (1 - close) + close * (0.90 + 0.12 * Math.cos(2 * Math.PI * u * CABLES * 2))) * (1 - 0.35 * near(t, 0.004, 0.03)) * (1 + knit.fuzz(x + 3, y)));
    };
  }
  return (u, v) => {
    const n = name(v), t = part(n, v), spread = noise(u * 60, v * 60) * 0.5 + noise(u * 260, v * 260) * 0.5 - 0.5;
    if (n === 'band') {
      const slot = Math.abs((u * 48) % 1 - 0.5) < 0.16 && t > 0.02 && t < 0.32;
      return tone(BLACK, (slot ? 0.5 : 1) * (1 + 0.15 * spread));
    }
    if (n === 'inside') return tone({ ...YELLOW, coat: 0.5, rough: 0.5 }, 0.55 * (1 + 0.1 * spread));
    // Hard plastic: fine scratches that catch the light, most along the brim and the ribs, where it is put down.
    const scratch = smooth((noise(u * 900 + v * 260, v * 40) - 0.80) / 0.12) * 0.5 + smooth((noise(u * 120, v * 1500 + u * 400) - 0.82) / 0.12) * 0.5;
    const handled = n === 'rim' ? 0.9 : 0.35 + 0.5 * smooth((t - 0.55) / 0.4);
    const m = { ...YELLOW, rough: clamp(YELLOW.rough + 0.20 * scratch * handled + 0.06 * spread, 0.05, 1) };
    return tone(m, 1 + 0.05 * spread - 0.10 * scratch * handled);
  };
}

// ── The files ───────────────────────────────────────────────────────
const ron = (rows) => `// GENERATED by scripts/gen-hats.js: never edit by hand, change the converter and run it again
// (docs/design/bodies-from-bones.md, "Hats of our own"). Each a garment like those of garments.ron; \`crown\`: the hair under it is
// pressed flat.
(
    garments: [
${rows.join('')}    ],
)
`;

const note = (files, made) => `# A cap, a hard hat and a wool hat

GENERATED by \`scripts/gen-hats.js\` (\`scripts/lib/hat-shape.js\`). Our own shape and paint, bound to MakeHuman's base mesh (CC0).
${made.map((m) => `- ${m.id}: ${m.points} bound points, ${m.drawn} vertices, ${m.triangles} triangles; picture ${SIZE} (colour ${m.psnr.colour} dB, coat ${m.psnr.normal} dB).`).join('\n')}

${files.map(([r, b]) => `- \`${r}\` \`${G.sha256(b)}\``).join('\n')}
`;

function makeAll() {
  const files = [], made = [], rows = [];
  for (const id of HATS) {
    const part = make(id), { colour, coat } = G.picture(painter(id, part), SIZE), { dds, psnr } = texture.encodeHalves(colour, coat, SIZE, false);
    files.push([`${DIR}/${id}.bin`, G.bin(part)], [`${DIR}/${id}.dds`, dds]);
    rows.push(G.row({ id, kind: 'Hat', dir: DIR, size: SIZE, colour: G.meanColour(part, colour, SIZE), covers: [], tags: ['crown'] }));
    made.push({ id, points: part.points.length, drawn: part.drawn.length, triangles: part.faces.length, psnr });
  }
  files.push([RON, Buffer.from(ron(rows))]);
  files.push([NOTE, Buffer.from(note(files, made))]);
  return { files, made };
}

if (require.main === module) G.main('scripts/gen-hats.js', "the hats' files", NOTE, makeAll);
module.exports = { DIR, RON, NOTE, HATS, SIZE, make, painter };
