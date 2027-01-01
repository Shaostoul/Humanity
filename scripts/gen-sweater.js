#!/usr/bin/env node
// A wool sweater with cables (docs/design/bodies-from-bones.md, "A wool sweater"): the lab coat's cut (scripts/lib/coat-shape.js), shorter and
// looser, with a ribbed band at its neck, its hem and its cuffs; its knitting is painted stitch by stitch. Writes
//   assets/models/characters/knits/wool_sweater.bin, .dds, SOURCE.md   the garment and its picture
//   data/characters/knits.ron                                          its row
//
//   node scripts/gen-sweater.js            write them (needs the MakeHuman sources)
//   node scripts/gen-sweater.js --check    fail when a file differs from what this makes
'use strict';

const texture = require('./lib/garment-texture.js');
const suit = require('./lib/suit-shape.js');
const P = require('./lib/pack-shape.js');
const C = require('./lib/coat-shape.js');
const G = require('./lib/shell-garment.js');
const { noise, mix, near, tone } = G;
const { clamp, smooth, lerp } = P;

const DIR = 'assets/models/characters/knits';
const RON = 'data/characters/knits.ron';
const NOTE = `${DIR}/SOURCE.md`;
const SIZE = 1024;
const ID = 'wool_sweater';
const COVERS = ['torso', 'upper_arms', 'forearms'];
/** The cut: to the hips, loose, a round neck that stands 2 cm and is folded in, 5 cm of ribbing that draws it in. */
const CUT = { hem: 0.900, rows: 9, ease: { trunk: 0.018, sleeve: 0.0135 }, collar: [[0.000, 0.0060], [0.007, 0.0072], [0.014, 0.0074], [0.020, 0.0062], [0.0215, 0.0046], [0.019, 0.0034], [0.008, 0.0030]], flutes: 0, folds: 0.0026, narrows: 1, band: 0.05 };

// ── Where each piece lies in the picture: u from, u to, v from, v to ─
const PLACE = { body: [0.03, 0.97, 0.004, 0.560], sleeve: [0.03, 0.60, 0.584, 0.994], collar: [0.66, 0.97, 0.584, 0.640] };
const uvOf = (name, u, v) => { const [a, b, c, d] = PLACE[name]; return [lerp(a, b, u), lerp(c, d, v)]; };
const HIGH = 1.462, ARM = 0.46;

function make() {
  const src = suit.source(), coat = C.make(src, CUT), { points, drawn, faces, point, draw } = G.sewing(src.X);
  const bound = coat.points.map((q) => point(q.p, [...q.w]));
  C.lay(src, coat, { bound, draw, faces }, uvOf, { high: HIGH, arm: ARM });
  const inner = new Set(coat.tris.flatMap((x) => x.t));
  const hidden = [...new Set(coat.points.flatMap((q, v) => (inner.has(v) && q.w.size === 1 ? [[...q.w.keys()][0]] : [])))].filter((v) => COVERS.includes(src.region(v))).sort((a, b) => a - b);
  return { src, points, drawn, faces, hidden };
}

// ── The picture ─────────────────────────────────────────────────────
const WOOL = { c: [0.560, 0.500, 0.395], coat: 0.02, rough: 0.92, back: 0.05 };
/** A stitch, metres: how wide, how high; a cable: how wide one of its strands is, how far it goes to cross and come back. */
const STITCH = [0.0066, 0.0054], STRAND = 0.0105, CROSSES = 0.066;

function painter() {
  const wave = (x) => Math.cos(2 * Math.PI * x), frac = (x) => x - Math.floor(x);
  const fuzz = (x, y) => 0.10 * (noise(x * 900, y * 900) - 0.5) + 0.10 * (noise(x * 60, y * 60) - 0.5) + 0.07 * (noise(x * 9, y * 9) - 0.5);
  /** Plain knitting: columns of little Vs. */
  const plain = (x, y, lean = 0) => {
    const k = frac(x / STITCH[0]) - 0.5, v = y / STITCH[1] + Math.abs(k) * 1.5 + lean;
    return 1 + 0.17 * wave(v) - 0.30 * near(Math.abs(k) - 0.5, 0.05, 0.10) - 0.12 * near(k, 0.02, 0.07);
  };
  /** The ground beside the cables: the back of the stitch, rows of little bumps. */
  const bumps = (x, y) => 0.80 + 0.13 * wave(y / STITCH[1] + 0.5 * Math.round(x / STITCH[0])) * wave(x / STITCH[0]);
  const ribs = (x, y) => { const k = wave(x / 0.0098); return 0.90 + 0.19 * Math.sign(k) * Math.abs(k) ** 0.6 + (k > 0.1 ? 0.07 * wave(y / STITCH[1] + Math.abs(frac(x / 0.0098 + 0.5) - 0.5) * 3) : 0); };
  /** A cable of two strands round its middle line `x` = 0: which strand is on top, how round it stands there. */
  const cable = (x, y) => {
    const t = y / CROSSES, over = Math.sin(2 * Math.PI * t) > 0 ? 1 : -1, side = Math.cos(2 * Math.PI * t) * STRAND * 0.92;
    let best = null;
    for (const s of [over, -over]) {
      const middle = s * side, off = (x - middle) / (STRAND * 0.96);
      if (Math.abs(off) >= 1) continue;
      const slope = -s * Math.sin(2 * Math.PI * t) * 2 * Math.PI / CROSSES * STRAND * 0.92;
      best = (0.62 + 0.50 * Math.sqrt(1 - off * off)) * (0.55 + 0.45 * plain(x - middle + STITCH[0] * 0.5, y + slope * (x - middle))) * (s === over ? 1 : 0.94);
      break;
    }
    return best;
  };
  /** `lines`: where cables run, metres; between the outermost two and a little past them the ground is bumps. */
  const knit = (x, y, lines) => {
    for (const l of lines) { const c = cable(x - l, y + l * 0.5); if (c !== null) return c; }
    const beside = Math.min(...lines.map((l) => Math.abs(x - l)));
    return beside < 0.0285 ? bumps(x, y) : plain(x, y);
  };
  // (On top of the shoulder the picture is drawn out to streaks: the stitches fade there.)
  const fades = (value, how) => lerp(value, 0.95, smooth(how));
  const paint = {
    body(u, v) {
      // (Once round from behind: the front's middle is at a half. The same on both sides of the back's middle.)
      const k = ((u % 1) + 1) % 1, round = 1.06, x = (k - 0.5) * round, behind = (Math.min(k, 1 - k)) * round * (k < 0.5 ? 1 : -1), y = HIGH - v * (HIGH - CUT.hem);
      if (y < CUT.hem + CUT.band) return tone(WOOL, (ribs(x, y) - 0.25 * near(y - CUT.hem - CUT.band, 0.0008, 0.002)) * (1 + fuzz(x, y)));
      const front = Math.abs(x) < round / 4;
      const top = Math.min((y - 1.375) / 0.04, (Math.min(Math.abs(x), Math.abs(behind)) - 0.10) / 0.03);
      return tone(WOOL, fades(knit(front ? x : behind, y, front ? [-0.088, 0, 0.088] : [-0.075, 0.075]), top) * (1 + fuzz(x, y)));
    },
    sleeve(u, v) {
      // (Once round from below: the top of the arm is at a half, and a cable runs down it.)
      const k = ((u % 1) + 1) % 1, y = v * ARM, x = (k - 0.5) * 0.37, cuff = 0.402 - CUT.band;
      if (y > cuff) return tone(WOOL, (ribs(x, y) - 0.25 * near(y - cuff, 0.0008, 0.002)) * (1 + fuzz(x + 4, y)));
      return tone(WOOL, fades(knit(x, y, [0]), (0.075 - y) / 0.04) * (1 + fuzz(x + 4, y)));
    },
    collar(u, v) { const x = u * 0.44, y = v * 0.055; return tone(WOOL, ribs(x, y) * (1 - 0.35 * smooth((v - 0.70) / 0.2)) * (1 + fuzz(x + 8, y))); },
  };
  return (u, v) => {
    const name = Object.keys(PLACE).find((n) => { const [a, b, c, d] = PLACE[n], e = n === 'collar' ? 0.02 : 0.029; return u >= a - e && u <= b + e && v >= c - 0.011 && v <= d + 0.011; }) || 'body';
    const [a, b, c, d] = PLACE[name], x = (u - a) / (b - a);
    return paint[name](name === 'collar' ? clamp(x) : x, clamp((v - c) / (d - c)));
  };
}

// ── The files ───────────────────────────────────────────────────────
const ron = (row) => `// GENERATED by scripts/gen-sweater.js: never edit by hand, change the converter and run it again
// (docs/design/bodies-from-bones.md, "A wool sweater"). Each a garment like those of garments.ron; trousers go under it.
(
    garments: [
${row}    ],
)
`;
const note = (files, m) => `# A wool sweater

GENERATED by \`scripts/gen-sweater.js\` (\`scripts/lib/coat-shape.js\`). Our own cut and paint, over MakeHuman's base mesh (CC0).
- ${ID}: ${m.points} bound points, ${m.drawn} vertices, ${m.triangles} triangles; picture ${SIZE} (colour ${m.psnr.colour} dB, coat ${m.psnr.normal} dB).

${files.map(([r, b]) => `- \`${r}\` \`${G.sha256(b)}\``).join('\n')}
`;
function makeAll() {
  const part = make(), { colour, coat } = G.picture(painter(part), SIZE), { dds, psnr } = texture.encodeHalves(colour, coat, SIZE, false);
  const files = [[`${DIR}/${ID}.bin`, G.bin(part)], [`${DIR}/${ID}.dds`, dds], [RON, Buffer.from(ron(G.row({ id: ID, kind: 'Clothes', dir: DIR, size: SIZE, colour: G.meanColour(part, colour, SIZE), covers: COVERS, tags: [] })))]];
  const made = { id: ID, points: part.points.length, drawn: part.drawn.length, triangles: part.faces.length, psnr };
  files.push([NOTE, Buffer.from(note(files, made))]);
  return { files, made: [made] };
}

if (require.main === module) G.main('scripts/gen-sweater.js', "the wool sweater's files", NOTE, makeAll);
module.exports = { DIR, RON, NOTE, ID, SIZE, CUT, make, painter };
