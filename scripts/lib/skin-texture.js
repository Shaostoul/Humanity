// A PERSON'S SKIN, MADE READY TO DRAW (bodies from bones, rung 0, 2026-12-24; docs/design/
// bodies-from-bones.md). Called by scripts/gen-makehuman-skins.js, each skin on a worker thread of its
// own (this file is also the worker).
//
// WHAT GOES IN is one of MakeHuman's photographic skins (CC0), a square picture over the body's own
// texture coordinates. WHAT COMES OUT is packed as a garment's texture is (garment-texture.js: colour
// in the left half, normal map in the right, every level, BC7), so the game draws skin with the
// shading it already has.
//
// THE COLOUR STAYS THE PERSON'S. The picture brings what a photograph knows and one colour does not:
// lips, the red of a nose and ears, lids, freckles, stubble, lines. The game multiplies it by the
// person's chosen skin colour over the picture's own `mean` (the middle of the face, measured here),
// so a face's middle is exactly the colour chosen.
//
// THE BODY UNDER THE CLOTHES IS PLAIN. From the collarbones to the knees the picture is replaced by
// its own mean colour, fading over the edges (`plainAt`): everyone here is dressed, nothing under the
// clothes is shipped.
//
// A DARK PICTURE'S LIGHT PARTS ARE DRAWN NEARER ITS MIDDLE (`evenLights`). One dark picture is worn by every
// tone from the darkest to a mid brown, and is far darker than most of them. Multiplied up to a mid brown,
// what is lighter than the cheek in it (lips above all) came out paler than any skin, like chalk, and lids a
// little browner than the cheek turned orange (2026-12-25).
//
// THE GAPS between the picture's pieces take the skin beside them (`fillGaps`).
//
// THE RELIEF is worked out from the picture: what is darker than its neighbourhood, between half a
// millimetre and three, is read as lying deeper (lines, pores, stubble). It is kept slight (`RELIEF_MM`):
// at three times this it read as orange peel in the trial drawings of 2026-12-24.

'use strict';
const texture = require('./garment-texture.js');

// How much lies between the lightest and the darkest of the fine shade, in millimetres, and the most
// a texel's shade counts for (natural-log units).
const RELIEF_MM = 0.5;
const SHADE_CAP = 0.25;
// One texel of a 2048 picture on the face, in millimetres (measured over the head's triangles).
const TEXEL_MM_2048 = 0.37;

const smooth = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };

// The height every body is measured as (the male body's own), in metres.
const AS_TALL = 1.73;

/** How plain the skin is made at a place on the standing body (metres, the body `AS_TALL`): 1 under the clothes, 0 on the head, the arms and the lower legs. */
function plainAt(x, y) {
  const up = smooth(0.50, 0.58, y) * (1 - smooth(1.34, 1.42, y));
  return up * (1 - smooth(0.20, 0.26, Math.abs(x)));
}

// The limbs whose photograph goes on where the plain part ends: `beside` marks the places next to it, whose mean is
// brought to the plain colour, `on` the limb itself, and `lighter` how much of the shift a place gets where that makes it lighter.
const LIMBS = [
  // The lower legs: on the light pictures they have as little as 0.57 of the face's green, and dark knees stood under plain
  // thighs. The feet are photographed nearly as light as the face, so nothing is made lighter below the ankles.
  { beside: (x, y) => y > 0.38 && y < 0.50, on: (x, y) => (y < 0.60 ? 1 : 0), lighter: (x, y) => (y < 0.60 ? smooth(0.05, 0.12, y) : 0) },
  // The arms and the hands: on the dark pictures of men they are up to 1.7 times as light as the face.
  { beside: (x, y) => y > 0.60 && Math.abs(x) > 0.27 && Math.abs(x) < 0.35, on: (x, y) => (y > 0.60 ? smooth(0.16, 0.20, Math.abs(x)) : 0), lighter: (x, y) => (y > 0.60 ? smooth(0.16, 0.20, Math.abs(x)) : 0) },
];

/**
 * Lay a value given at each corner over the picture: for every triangle, `at` (three values) is
 * interpolated into the texels it covers, the largest winning, half a texel beyond its edges too.
 */
function raster(tris, size, out) {
  for (const { uv, at } of tris) {
    const [a, b, c] = uv.map(([u, v]) => [u * size - 0.5, v * size - 0.5]);
    const area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    if (Math.abs(area) < 1e-9) continue;
    const x0 = Math.max(0, Math.floor(Math.min(a[0], b[0], c[0]) - 1)), x1 = Math.min(size - 1, Math.ceil(Math.max(a[0], b[0], c[0]) + 1));
    const y0 = Math.max(0, Math.floor(Math.min(a[1], b[1], c[1]) - 1)), y1 = Math.min(size - 1, Math.ceil(Math.max(a[1], b[1], c[1]) + 1));
    // A texel's worth of each corner's weight, so edges reach half a texel out.
    const reach = (p, q) => 0.75 * Math.hypot(q[0] - p[0], q[1] - p[1]) / Math.abs(area);
    const ra = reach(b, c), rb = reach(c, a), rc = reach(a, b);
    for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) {
      const wb = ((x - a[0]) * (c[1] - a[1]) - (y - a[1]) * (c[0] - a[0])) / area;
      const wc = ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / area;
      const wa = 1 - wb - wc;
      if (wa < -ra || wb < -rb || wc < -rc) continue;
      const v = Math.max(0, wa) * at[0] + Math.max(0, wb) * at[1] + Math.max(0, wc) * at[2];
      const i = y * size + x;
      if (v > out[i]) out[i] = Math.min(1, v);
    }
  }
  return out;
}

/**
 * Fill every texel no triangle covers from the skin nearest it (pull and push: the covered texels are
 * averaged down a pyramid, and each gap takes the finest level that has any). A picture's pieces lie
 * apart with whatever the photographer left between them, which bled in along their edges as the
 * picture shrinks with distance (up to 63 of 255 at the 256-texel level, 2026-12-24).
 */
function fillGaps(rgba, covered, size) {
  const lin = texture.TO_LINEAR;
  const levels = [{ n: size, c: new Float32Array(size * size * 3), w: new Float32Array(size * size) }];
  for (let i = 0; i < size * size; i++) {
    if (!covered[i]) continue;
    levels[0].w[i] = 1;
    for (let k = 0; k < 3; k++) levels[0].c[i * 3 + k] = lin[rgba[i * 4 + k]];
  }
  while (levels[levels.length - 1].n > 1) {
    const up = levels[levels.length - 1], n = up.n >> 1;
    const c = new Float32Array(n * n * 3), w = new Float32Array(n * n);
    for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
      const d = y * n + x;
      for (let q = 0; q < 4; q++) {
        const s = (y * 2 + (q >> 1)) * up.n + x * 2 + (q & 1);
        if (!up.w[s]) continue;
        w[d] += up.w[s];
        for (let k = 0; k < 3; k++) c[d * 3 + k] += up.c[s * 3 + k] * up.w[s];
      }
      if (w[d]) for (let k = 0; k < 3; k++) c[d * 3 + k] /= w[d];
      w[d] = Math.min(1, w[d]);
    }
    levels.push({ n, c, w });
  }
  for (let l = levels.length - 2; l >= 0; l--) {
    const { n, c, w } = levels[l], from = levels[l + 1];
    for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
      const d = y * n + x;
      if (w[d]) continue;
      const s = (y >> 1) * from.n + (x >> 1);
      w[d] = 1;
      for (let k = 0; k < 3; k++) c[d * 3 + k] = from.c[s * 3 + k];
    }
  }
  for (let i = 0; i < size * size; i++) if (!covered[i]) for (let k = 0; k < 3; k++) rgba[i * 4 + k] = texture.toSrgb(levels[0].c[i * 3 + k]);
}

/** Three box passes each way, about a Gaussian of `sigma` texels, edges held. */
function blur(src, size, sigma) {
  const r = Math.max(1, Math.round(Math.sqrt(4 * sigma * sigma + 1) / 2 - 0.5));
  const n = 2 * r + 1;
  let from = Float32Array.from(src), to = new Float32Array(src.length);
  const pass = (stride, step) => {
    for (let line = 0; line < size; line++) {
      const o = line * stride;
      const at = (k) => from[o + (k < 0 ? 0 : k >= size ? size - 1 : k) * step];
      let sum = 0;
      for (let k = -r; k <= r; k++) sum += at(k);
      for (let k = 0; k < size; k++) { to[o + k * step] = sum / n; sum += at(k + r + 1) - at(k - r); }
    }
    [from, to] = [to, from];
  };
  for (let k = 0; k < 3; k++) { pass(size, 1); pass(1, size); }
  return from;
}

/** The face's middle colour (linear): the mean of the texels `face` marks whose shade is within a third of the median's, so lips, lids and stubble do not count. */
function faceMean(rgba, face) {
  const lin = texture.TO_LINEAR;
  const lum = [];
  const luma = (i) => 0.2126 * lin[rgba[i * 4]] + 0.7152 * lin[rgba[i * 4 + 1]] + 0.0722 * lin[rgba[i * 4 + 2]];
  for (let i = 0; i < face.length; i += 5) if (face[i] > 0.5) lum.push(luma(i));
  if (!lum.length) throw new Error('no face in the picture');
  lum.sort((a, b) => a - b);
  const mid = lum[lum.length >> 1];
  const sum = [0, 0, 0];
  let n = 0;
  for (let i = 0; i < face.length; i += 5) {
    if (face[i] <= 0.5 || Math.abs(luma(i) - mid) > mid / 3) continue;
    for (let k = 0; k < 3; k++) sum[k] += lin[rgba[i * 4 + k]];
    n++;
  }
  return sum.map((s) => Math.round((s / n) * 10000) / 10000);
}

/** The relief as a normal map (RGBA, sRGB-encoded as a garment's is; +y up the picture), and how steep it is on the average. `mm`: a texel's width on the face. */
function relief(rgba, size, mm = TEXEL_MM_2048 * (2048 / size)) {
  const lin = texture.TO_LINEAR;
  const shade = new Float32Array(size * size);
  for (let i = 0; i < shade.length; i++) shade[i] = Math.log(Math.max(0.01, 0.35 * lin[rgba[i * 4]] + 0.55 * lin[rgba[i * 4 + 1]] + 0.1 * lin[rgba[i * 4 + 2]]));
  const fine = blur(shade, size, Math.max(0.8, 0.45 / mm)), wide = blur(shade, size, 3.2 / mm);
  for (let i = 0; i < shade.length; i++) shade[i] = RELIEF_MM * SHADE_CAP * Math.tanh((fine[i] - wide[i]) / SHADE_CAP);
  const out = new Uint8Array(size * size * 4);
  let steep = 0;
  for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
    const gx = (shade[y * size + Math.min(size - 1, x + 1)] - shade[y * size + Math.max(0, x - 1)]) / (2 * mm);
    const gy = (shade[Math.min(size - 1, y + 1) * size + x] - shade[Math.max(0, y - 1) * size + x]) / (2 * mm);
    steep += gx * gx + gy * gy;
    const len = Math.hypot(gx, gy, 1);
    const o = (y * size + x) * 4;
    // Uphill along the picture's x tips the normal back; the picture's y runs down, the map's up.
    out[o] = texture.toSrgb(0.5 - 0.5 * gx / len);
    out[o + 1] = texture.toSrgb(0.5 + 0.5 * gy / len);
    out[o + 2] = texture.toSrgb(0.5 + 0.5 / len);
    out[o + 3] = 255;
  }
  return { normals: out, slope: Math.round(Math.sqrt(steep / (size * size)) * 10000) / 10000 };
}

// The middle of the tones the dark pictures are worn with, and as light as skin gets (linear colours).
const DARK_TONES = [0.183, 0.089, 0.057];
const LIGHTEST = [0.6, 0.42, 0.34];

/**
 * How far a picture's parts lighter than its middle keep their difference from it, in each colour: the
 * power their ratio to the middle is raised to. What would be as light as skin gets on the picture's own
 * tone is as light as that on `DARK_TONES` too. 1, all of it, for a picture no darker than those.
 */
function lightKept(mean) {
  return mean.map((m, k) => (m < DARK_TONES[k] ? Math.log(LIGHTEST[k] / DARK_TONES[k]) / Math.log(LIGHTEST[k] / m) : 1));
}

/**
 * Draw a dark picture's lighter parts nearer its middle, and its darker parts nearer the middle's hue, as dark
 * as they are. In place.
 */
function evenLights(colour, mean) {
  const lin = texture.TO_LINEAR, kept = lightKept(mean);
  if (kept.every((k) => k === 1)) return;
  // How much of the light each colour carries on the skins it is worn with.
  const light = [0.2126, 0.7152, 0.0722].map((w, k) => w * DARK_TONES[k]), all = light[0] + light[1] + light[2];
  const ratio = kept.map((p, k) => Float64Array.from({ length: 256 }, (_, v) => lin[v] / mean[k]));
  const power = kept.map((p, k) => ratio[k].map((r) => r ** p));
  for (let i = 0; i < colour.length; i += 4) {
    const shade = (light[0] * ratio[0][colour[i]] + light[1] * ratio[1][colour[i + 1]] + light[2] * ratio[2][colour[i + 2]]) / all;
    // (shade x (ratio / shade) ^ kept: the shade stays, the hue comes nearer.)
    for (let k = 0; k < 3; k++) colour[i + k] = texture.toSrgb(mean[k] * power[k][colour[i + k]] * (shade < 1 ? shade ** (1 - kept[k]) : 1));
  }
}

/**
 * Bring each limb's broad colour to the plain part's (`mean`): all its texels by the same share, so a knee stays
 * darker than the shin beside it, but the whole leg no longer begins darker where the plain part ends. In place.
 */
function matchLimbs(colour, mean, body, size) {
  const lin = texture.TO_LINEAR;
  for (const limb of LIMBS) {
    const on = raster(body.filter((t) => t.at.every(([x, y]) => limb.beside(x, y))).map((t) => ({ uv: t.uv, at: [1, 1, 1] })), size, new Float32Array(size * size));
    const sum = [0, 0, 0];
    let n = 0;
    for (let i = 0; i < on.length; i++) if (on[i] > 0) { n++; for (let k = 0; k < 3; k++) sum[k] += lin[colour[i * 4 + k]]; }
    if (!n) continue;
    const by = mean.map((m, k) => Math.log(m / Math.max(sum[k] / n, 1e-4)));
    const share = (of) => raster(body.map((t) => ({ uv: t.uv, at: t.at.map(([x, y]) => of(x, y)) })).filter((t) => Math.max(...t.at) > 0), size, new Float32Array(size * size));
    const [whole, lighter] = [share(limb.on), share(limb.lighter)];
    for (let i = 0; i < whole.length; i++) {
      if (whole[i] > 0) for (let k = 0; k < 3; k++) colour[i * 4 + k] = texture.toSrgb(Math.min(1, lin[colour[i * 4 + k]] * Math.exp(by[k] * (by[k] > 0 ? lighter : whole)[i])));
    }
  }
}

// The neck is brought to the plain colour from here up, wholly at first and not at all at the jaw, metres on the standing body.
// On the dark pictures it was photographed in the jaw's shade, a quarter darker and half as red again as the face, so a red neck stood on a
// yellower chest (measured 2027-01-01).
const NECK = { from: 1.30, whole: 1.46, jaw: 1.55, wide: 0.16 };

/** How far a place of the neck is brought to the plain colour: 0 from the jaw up, and on the chin, whose picture is the face's. */
function neckAt(x, y, z = 0) {
  if (y < NECK.from || y > NECK.jaw) return 0;
  return (1 - smooth(NECK.whole, NECK.jaw, y)) * (1 - smooth(1.43, 1.46, y) * smooth(0.04, 0.065, z)) * (1 - smooth(0.12, NECK.wide, Math.abs(x)));
}

/**
 * The parts whose own broad colour goes, all or some of the way (`share`), and how broad that is (millimetres on a face; the legs have half as many texels to the millimetre). The knees were
 * photographed with a dark red middle, on the pale pictures a third less green than the shin: where the plain part ends above them it
 * looked like a stain (seen 2027-01-01). Some of it stays: a knee is a little redder than a shin. `calm`: how much of the finer marks goes.
 */
const BROAD = [
  { broad: 20, share: neckAt },
  { broad: 4, calm: 0.45, share: (x, y) => (Math.abs(x) < 0.3 ? 0.8 * smooth(0.38, 0.45, y) * (1 - smooth(0.58, 0.62, y)) : 0) },
];

/** `from` blurred over about `r` texels where `there` is over 0 (three passes of a box each way), divided by the blurred `there` after. */
function blurred(from, w, h, r) {
  let a = from;
  for (let pass = 0; pass < 3; pass++) for (const [n, step, lines, next] of [[w, 1, h, w], [h, w, w, 1]]) {
    const out = new Float32Array(a.length);
    for (let l = 0; l < lines; l++) {
      let sum = 0;
      for (let i = -r; i < n; i++) {
        if (i + r < n) sum += a[l * next + (i + r) * step];
        if (i - r - 1 >= 0) sum -= a[l * next + (i - r - 1) * step];
        if (i >= 0) out[l * next + i * step] = sum / (2 * r + 1);
      }
    }
    a = out;
  }
  return a;
}

/** Bring the broad colour of a part (`BROAD`) to the plain part's (`mean`): creases, moles and veins stay as they are. In place. */
function matchBroad(colour, mean, body, size, part) {
  const near = body.filter((t) => !t.face && t.at.some(([x, y, z]) => part.share(x, y, z) > 0));
  if (!near.length) return;
  const map = (of) => raster(near.map((t) => ({ uv: t.uv, at: t.at.map(([x, y, z = 0]) => of(x, y, z)) })), size, new Float32Array(size * size));
  const [there, share] = [map(() => 1), map(part.share)], lin = texture.TO_LINEAR, r = Math.max(1, Math.round((part.broad / TEXEL_MM_2048) * (size / 2048)));
  // (Only the corner of the picture the part lies in, and as far round it as the blur reaches.)
  let [x0, y0, x1, y1] = [size, size, 0, 0];
  for (let i = 0; i < there.length; i++) if (there[i] > 0) { const x = i % size, y = (i - x) / size; x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y); }
  const [w, h] = [x1 - x0 + 1, y1 - y0 + 1], at = (i) => (y0 + Math.floor(i / w)) * size + x0 + (i % w), cut = (of) => Float32Array.from({ length: w * h }, (_, i) => of(at(i)));
  const mask = cut((i) => (there[i] > 0 ? 1 : 0)), all = blurred(mask, w, h, r), by = [0, 1, 2].map((k) => blurred(cut((i) => (there[i] > 0 ? lin[colour[i * 4 + k]] : 0)), w, h, r));
  for (let i = 0; i < mask.length; i++) {
    const t = at(i), on = share[t];
    if (!mask[i] || on <= 0) continue;
    for (let k = 0; k < 3; k++) {
      const c = Math.max(lin[colour[t * 4 + k]], 1e-4), broad = Math.max(by[k][i] / all[i], 1e-4);
      colour[t * 4 + k] = texture.toSrgb(Math.min(1, c * (mean[k] / broad) ** on * (broad / c) ** (on * (part.calm || 0))));
    }
  }
}

/** The skin as it is shipped, before it is encoded: { size, colour, normals, mean, slope }. `body`: triangles as { uv, at: [[x, y] x 3], face }. */
function prepare({ id, picture, body }) {
  const img = texture.decodePng(Buffer.from(picture));
  if (img.w !== img.h || img.w & (img.w - 1)) throw new Error(`${id}: ${img.w} by ${img.h} is not a square power of two`);
  const size = img.w;
  const colour = Uint8Array.from(img.rgba);
  for (let i = 3; i < colour.length; i += 4) colour[i] = 255;
  const face = raster(body.filter((t) => t.face).map((t) => ({ uv: t.uv, at: [1, 1, 1] })), size, new Float32Array(size * size));
  const mean = faceMean(colour, face);
  matchLimbs(colour, mean, body, size);
  for (const part of BROAD) matchBroad(colour, mean, body, size, part);
  const plain = raster(body.map((t) => ({ uv: t.uv, at: t.at.map(([x, y]) => plainAt(x, y)) })).filter((t) => Math.max(...t.at) > 0), size, new Float32Array(size * size));
  const lin = texture.TO_LINEAR;
  for (let i = 0; i < plain.length; i++) {
    if (plain[i] <= 0) continue;
    // Wholly plain well before the middle of the fade, so nothing of the picture is left there.
    const w = Math.min(1, plain[i] * 1.25);
    for (let k = 0; k < 3; k++) colour[i * 4 + k] = texture.toSrgb(lin[colour[i * 4 + k]] * (1 - w) + mean[k] * w);
  }
  fillGaps(colour, raster(body.map((t) => ({ uv: t.uv, at: [1, 1, 1] })), size, new Float32Array(size * size)), size);
  // The relief first: it reads the photograph's own shade.
  const deep = relief(colour, size);
  evenLights(colour, mean);
  return { size, colour, mean, ...deep };
}

function make(job) {
  const p = prepare(job);
  return { ...texture.encodeHalves(p.colour, p.normals, p.size, false), mean: p.mean, slope: p.slope };
}

/** Make every skin on up to `threads` worker threads; results in the jobs' order. */
async function makeAll(jobs, threads) {
  const { Worker } = require('worker_threads');
  const results = new Array(jobs.length);
  let next = 0;
  const run = () => new Promise((resolve, reject) => {
    const w = new Worker(__filename, { workerData: 'skin-texture' });
    const feed = () => {
      if (next >= jobs.length) { w.terminate(); resolve(); return; }
      const k = next++;
      w.once('message', (m) => {
        if (m.error) { w.terminate(); reject(new Error(m.error)); return; }
        results[k] = { ...m, dds: Buffer.from(m.dds.buffer, m.dds.byteOffset, m.dds.length) };
        feed();
      });
      w.postMessage(jobs[k]);
    };
    w.once('error', reject);
    feed();
  });
  await Promise.all(Array.from({ length: Math.max(1, Math.min(threads, jobs.length)) }, run));
  return results;
}

const { isMainThread, parentPort, workerData } = require('worker_threads');
if (!isMainThread && parentPort && workerData === 'skin-texture') {
  parentPort.on('message', (job) => {
    try {
      const r = make(job);
      const dds = new Uint8Array(r.dds);
      parentPort.postMessage({ ...r, dds }, [dds.buffer]);
    } catch (e) {
      parentPort.postMessage({ error: `${job.id}: ${e.message}` });
    }
  });
}

module.exports = { prepare, relief, makeAll, plainAt, lightKept, evenLights, matchLimbs, matchBroad, neckAt, fillGaps, AS_TALL, TEXEL_MM_2048 };
