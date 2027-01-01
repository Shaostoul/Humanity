// KNITTED WOOL, painted stitch by stitch (docs/design/bodies-from-bones.md, "A wool sweater"): how light a place of it is, 1 as its wool.
// Places are metres along a row (x) and up the rows (y). Used by scripts/gen-sweater.js and the wool hat of scripts/gen-hats.js.
'use strict';
const { noise, near } = require('./shell-garment.js');

/** A stitch, metres: how wide, how high; a cable: how wide one of its strands is, how far it goes to cross and come back; a rib's width. */
const STITCH = [0.0066, 0.0054], STRAND = 0.0105, CROSSES = 0.066, RIB = 0.0098;

const wave = (x) => Math.cos(2 * Math.PI * x), frac = (x) => x - Math.floor(x);
const fuzz = (x, y) => 0.10 * (noise(x * 900, y * 900) - 0.5) + 0.10 * (noise(x * 60, y * 60) - 0.5) + 0.07 * (noise(x * 9, y * 9) - 0.5);
/** Plain knitting: columns of little Vs. */
const plain = (x, y, lean = 0) => {
  const k = frac(x / STITCH[0]) - 0.5, v = y / STITCH[1] + Math.abs(k) * 1.5 + lean;
  return 1 + 0.17 * wave(v) - 0.30 * near(Math.abs(k) - 0.5, 0.05, 0.10) - 0.12 * near(k, 0.02, 0.07);
};
/** The ground beside the cables: the back of the stitch, rows of little bumps. */
const bumps = (x, y) => 0.80 + 0.13 * wave(y / STITCH[1] + 0.5 * Math.round(x / STITCH[0])) * wave(x / STITCH[0]);
const ribs = (x, y) => { const k = wave(x / RIB); return 0.90 + 0.19 * Math.sign(k) * Math.abs(k) ** 0.6 + (k > 0.1 ? 0.07 * wave(y / STITCH[1] + Math.abs(frac(x / RIB + 0.5) - 0.5) * 3) : 0); };
/** A cable of two strands round its middle line `x` = 0: which strand is on top, how round it stands there; null beside it. */
const cable = (x, y) => {
  const t = y / CROSSES, over = Math.sin(2 * Math.PI * t) > 0 ? 1 : -1, side = Math.cos(2 * Math.PI * t) * STRAND * 0.92;
  for (const s of [over, -over]) {
    const middle = s * side, off = (x - middle) / (STRAND * 0.96);
    if (Math.abs(off) >= 1) continue;
    const slope = -s * Math.sin(2 * Math.PI * t) * 2 * Math.PI / CROSSES * STRAND * 0.92;
    return (0.62 + 0.50 * Math.sqrt(1 - off * off)) * (0.55 + 0.45 * plain(x - middle + STITCH[0] * 0.5, y + slope * (x - middle))) * (s === over ? 1 : 0.94);
  }
  return null;
};
/** `lines`: where cables run, metres; beside each the ground is bumps, and plain further off. */
const knit = (x, y, lines) => {
  for (const l of lines) { const c = cable(x - l, y + l * 0.5); if (c !== null) return c; }
  return Math.min(...lines.map((l) => Math.abs(x - l))) < 0.0285 ? bumps(x, y) : plain(x, y);
};

module.exports = { STITCH, RIB, fuzz, plain, bumps, ribs, cable, knit };
