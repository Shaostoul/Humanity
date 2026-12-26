#!/usr/bin/env node
// THE PICTURE OF STRANDS that hair grown from its recipe is drawn with (docs/design/bodies-from-bones.md,
// "Hair", 2026-12-25). Our own drawing: eight columns side by side, each a bundle of hairs from the roots at
// the top to the tips at the bottom, from a full straight one to springs, as tight coils are.
//
//   assets/models/characters/hair/strands.dds   how light each hair is with its cover, beside how far the hairs
//       of its column wind (the garments' layout), every level, BC7
//   assets/models/characters/hair/SOURCE.md     where it comes from, the picture's hash
//
//   node scripts/gen-hair-sheet.js           write both (about 5 s; needs nothing but this script)
//   node scripts/gen-hair-sheet.js --check   exit 1 if a committed file differs
//
// How light it is on the average, its size and its columns are data/characters/hair.ron's (`sheet`), and how its springs
// wind (`single: springs`), so that the single hairs drawn up close wind the same. Deterministic.

'use strict';
const fs = require('fs');
const path = require('path');
const crypto = require('crypto');
const { encodeHalves, toSrgb, TO_LINEAR } = require('./lib/garment-texture.js');

const ROOT = process.env.HUMANITY_LOOK_ROOT || path.join(__dirname, '..');
const DIR = 'assets/models/characters/hair';
const FILE = `${DIR}/strands.dds`;
const NOTE = `${DIR}/SOURCE.md`;
const RON = 'data/characters/hair.ron';
const at = (rel) => path.join(ROOT, rel);

/**
 * The columns: how many hairs, how far each swings to its sides (of the column's width) and how often on the way
 * down; `gather`: how far they draw together to the tips; `thick`: half a hair's width, texels of a 1024 picture;
 * `spread`: how much of the column they start in; `tone`: darker than the others; `wind`: how far they turn from the
 * strip's own way, radians: their shine is spread that much wider (by eye against a lit afro and waves, 2026-12-25).
 */
const COLUMNS = [
  { hairs: 190, swing: 0.01, turns: 1.2, gather: 0.95, tone: 0.55, wind: 0.05 }, // 0 the short coat close to the scalp
  { hairs: 160, swing: 0.008, turns: 1.4, wind: 0.05 }, // 1 full and straight
  { hairs: 75, swing: 0.02, turns: 1.4, gather: 0.75, wind: 0.1 }, // 2 loose and straight
  { hairs: 16, swing: 0.03, turns: 1.3, thick: 0.8, wind: 0.1 }, // 3 a few stray hairs
  { hairs: 130, swing: 0.03, turns: 2.2, gather: 0.7, wind: 0.55 }, // 4 waves
  { hairs: 55, swing: 0.05, turns: 2.6, wind: 0.6 }, // 5 loose waves
  { springs: true, behind: 2, wind: 0.75 }, // 6 tight coils: hair.ron's springs side by side, and as many more behind them
  { springs: true, behind: 1, wind: 0.8 }, // 7 fewer of them, with gaps
];

/** Numbers from 0 up to 1, the same each time. */
function dice(seed) {
  let s = seed;
  return () => { s = (Math.imul(s, 1103515245) + 12345) & 0x7fffffff; return s / 0x80000000; };
}

/** The strands: `cover` 0 to 1 and `light` (about 1 on the average) a texel, `px` a side; `coils`: hair.ron's springs. */
function draw(px, coils) {
  const cover = new Float32Array(px * px), light = new Float32Array(px * px).fill(0.5), nearest = new Float32Array(px * px).fill(-1);
  const wide = px / COLUMNS.length, rnd = dice(1), size = px / 1024;
  COLUMNS.forEach((c, column) => {
    if (c.springs) {
      drawSprings(c, coils, coils.side[column - coils.from], { px, wide, size, left: column * wide, rnd, cover, light, nearest });
      return;
    }
    for (let n = 0; n < c.hairs; n++) {
      const root = 0.5 + (rnd() + rnd() - 1) * 0.46 * (c.spread ?? 1);
      const tip = 0.5 + (root - 0.5) * (c.gather ?? 0.8) + (rnd() - 0.5) * 0.12;
      const long = 0.55 + 0.45 * Math.sqrt(rnd()), tone = 0.55 + 0.9 * rnd() * (0.4 + 0.6 * rnd());
      const depth = rnd(), phase = rnd() * 2 * Math.PI, swing = c.swing * (0.5 + rnd()), turns = c.turns * (0.85 + 0.3 * rnd());
      const thick = (c.thick ?? 1.1) * (0.6 + 0.8 * rnd()) * size, from = 0.05 * rnd();
      const steps = px * (c.swing > 0.05 ? 3 : 1);
      for (let s = Math.ceil(from * steps); s < steps && s / steps <= long; s++) {
        const v = s / steps;
        const x = (root + (tip - root) * v + Math.sin(v * turns * 2 * Math.PI + phase) * swing) * wide;
        const thin = thick * (1 - 0.75 * Math.max(0, (v / long - 0.72) / 0.28));
        for (let i = Math.floor(x - thin - 1); i <= x + thin + 1; i++) {
          if (i < 1 || i >= wide - 1) continue;
          const off = Math.abs(i + 0.5 - x), part = Math.max(0, Math.min(1, thin - off + 0.5));
          if (!part) continue;
          const t = Math.floor(v * px) * px + column * wide + i;
          // The hair in front is the one seen; round, so darker to its sides, and darker near the root, where others shade it.
          if (depth > nearest[t]) {
            const shade = tone * (1 - 0.5 * off / (thin + 1)) * (c.tone ?? 1) * (0.72 + 0.28 * Math.min(1, v * 5));
            light[t] += (shade - light[t]) * part;
            if (part > 0.5) nearest[t] = depth;
          }
          cover[t] += part * (1 - cover[t]);
        }
      }
    }
  });
  return { cover, light };
}

/**
 * Tight coils: springs winding down the column, `side` of them side by side and `c.behind` more behind, each of ten hairs
 * that lie next to one another round it. What is at the front of a turn is light and hides what is at its back.
 */
function drawSprings(c, coils, side, { px, wide, size, left, rnd, cover, light, nearest }) {
  // As far in from the column's sides as the widest reaches, or a turn would be cut off straight there.
  const inside = coils.round * 1.45 + 0.02;
  for (let i = 0; i < side + c.behind; i++) {
    const front = i < side;
    const middle = front ? inside + ((1 - 2 * inside) * i) / Math.max(1, side - 1) : 0.25 + 0.5 * rnd();
    const round = coils.round * (0.75 + 0.5 * rnd()), turns = coils.turns * (0.85 + 0.35 * rnd()) * (rnd() < 0.5 ? -1 : 1);
    const layer = (front ? 0.5 : 0.1) + 0.3 * rnd(), starts = rnd() * 2 * Math.PI, sway = front ? 0.02 : 0.05, often = 1.5 + 2.5 * rnd();
    const tone = 0.75 + 0.5 * rnd(), ends = i % 5 === 0 ? 1 : 0.94 + 0.06 * rnd();
    for (let q = 0; q < 10; q++) {
      const lies = starts + (q / 9 - 0.5) * 1.5 + (rnd() - 0.5) * 0.25, r = round * (0.8 + 0.4 * rnd());
      const own = tone * (0.55 + 0.9 * rnd() * (0.4 + 0.6 * rnd())), thick = (0.62 + 0.45 * rnd()) * size, last = ends * (1 - 0.05 * rnd());
      const strays = rnd() < 0.12 ? 0.5 : 0, down = (rnd() - 0.5) * 0.004;
      const steps = Math.ceil(Math.abs(turns) * 70 * size);
      for (let s = 0; s <= steps && s / steps <= last; s++) {
        const v = s / steps, angle = 2 * Math.PI * turns * v + lies, near = Math.cos(angle);
        // It draws in at its end; a stray hair goes its own way round.
        const reach = r * (1 + strays * Math.sin(v * 31 + lies)) * (1 - 0.55 * Math.max(0, (v - last + 0.06) / 0.06));
        const x = (middle + Math.sin(v * often * 2 * Math.PI + starts) * sway + Math.sin(angle) * reach) * wide, y = (v + down) * px;
        const depth = layer + near * r, shade = own * (0.3 + 0.7 * Math.pow(0.5 + 0.5 * near, 1.2));
        for (let ty = Math.max(0, Math.floor(y - thick - 1)); ty <= Math.min(px - 1, y + thick + 1); ty++) {
          for (let tx = Math.max(1, Math.floor(x - thick - 1)); tx <= Math.min(wide - 2, x + thick + 1); tx++) {
            const off = Math.sqrt((tx + 0.5 - x) ** 2 + (ty + 0.5 - y) ** 2), part = Math.max(0, Math.min(1, thick - off + 0.5));
            if (!part) continue;
            const t = ty * px + left + tx;
            if (depth >= nearest[t] - 1e-3) {
              light[t] += (shade - light[t]) * part;
              if (part > 0.4) nearest[t] = depth;
            }
            cover[t] = Math.max(cover[t], part);
          }
        }
      }
    }
  }
}

/** Both halves as the garments' pictures are held, `luma` light on the average where a hair is. */
function halves(px, luma, coils) {
  const { cover, light } = draw(px, coils);
  let sum = 0, n = 0;
  for (let i = 0; i < light.length; i++) if (cover[i] >= 0.5) { sum += light[i]; n++; }
  const colour = new Uint8Array(px * px * 4), winds = new Uint8Array(px * px * 4), wide = px / COLUMNS.length;
  for (let i = 0; i < light.length; i++) {
    const v = toSrgb((light[i] * luma * n) / sum);
    colour.set([v, v, v, Math.round(cover[i] * 255)], i * 4);
    const w = toSrgb(COLUMNS[Math.floor((i % px) / wide)].wind);
    winds.set([w, w, w, 255], i * 4);
  }
  return { colour, winds };
}

/** What data/characters/hair.ron says of the picture. */
function sheet() {
  const m = fs.readFileSync(at(RON), 'utf8').match(/^\s*sheet: \(file: "([^"]+)", px: (\d+), columns: (\d+), luma: ([\d.]+)/m);
  if (!m) throw new Error(`${RON}: no line "sheet: (file: ..., px: ..., columns: ..., luma: ..."`);
  if (m[1] !== FILE || +m[3] !== COLUMNS.length) throw new Error(`${RON}: its sheet is ${m[1]} with ${m[3]} columns; this script makes ${FILE} with ${COLUMNS.length}`);
  const c = fs.readFileSync(at(RON), 'utf8').match(/^\s*springs: \(from: (\d+), tall_mm: [\d.]+, turns: ([\d.]+), round: ([\d.]+), side: \[([\d, ]+)\]/m);
  if (!c) throw new Error(`${RON}: no line "springs: (from: ..., tall_mm: ..., turns: ..., round: ..., side: [...]"`);
  const coils = { from: +c[1], turns: +c[2], round: +c[3], side: c[4].split(',').map(Number) };
  if (coils.from !== COLUMNS.findIndex((k) => k.springs) || coils.side.length !== COLUMNS.length - coils.from) throw new Error(`${RON}: its springs begin at column ${coils.from}, ${coils.side.length} of them; this script draws them otherwise`);
  return { px: +m[2], luma: +m[4], coils };
}

/** Both files: [place in the repo, bytes]. */
function make() {
  const { px, luma, coils } = sheet();
  const { colour, winds } = halves(px, luma, coils);
  const { dds, psnr } = encodeHalves(colour, winds, px, true);
  const note = `# The strands: where they come from

Made by \`scripts/gen-hair-sheet.js\` (HumanityOS, hair from a recipe, 2026-12-25). Do not edit the picture by
hand: change the script and run it again.

## Licence

Our own drawing, under **CC0 1.0 Universal** (https://creativecommons.org/publicdomain/zero/1.0/).

## What was made

${COLUMNS.length} columns of hairs, ${px} texels a half (the strands with their cover, and how far they wind), every level down to 4,
BC7 (sRGB) by our own encoder. Level 0 against its source, peak signal-to-noise ratio in dB (about 40 and over is
hard to tell apart): colour ${psnr.colour}, cover ${psnr.alpha}.

- \`${FILE}\` SHA-256 \`${crypto.createHash('sha256').update(dds).digest('hex')}\`
`;
  return [[FILE, dds], [NOTE, Buffer.from(note)]];
}

function main() {
  const files = make();
  if (process.argv.includes('--check')) {
    const same = ([rel, b]) => {
      if (!fs.existsSync(at(rel))) return false;
      const have = fs.readFileSync(at(rel));
      return b.equals(rel === NOTE ? Buffer.from(have.toString().replace(/\r\n/g, '\n')) : have);
    };
    const bad = files.filter((f) => !same(f));
    for (const [rel] of bad) console.error(`${rel} differs from what scripts/gen-hair-sheet.js makes`);
    if (bad.length) process.exit(1);
    console.log('the picture of strands matches its script');
    return;
  }
  for (const [rel, b] of files) { fs.mkdirSync(path.dirname(at(rel)), { recursive: true }); fs.writeFileSync(at(rel), b); }
  console.log(`wrote ${files.map(([rel, b]) => `${rel} (${(b.length / 1024).toFixed(0)} KB)`).join(', ')}`);
}

if (require.main === module) main();
module.exports = { COLUMNS, FILE, NOTE, RON, halves, sheet, TO_LINEAR };
