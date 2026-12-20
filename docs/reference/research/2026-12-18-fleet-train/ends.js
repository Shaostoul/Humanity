// The ends of the train (2026-12-18, a correction after an independent check): how much shield every line
// out of a floor crosses, at the end rings and mid-train, with and without a closure at each disc's rim.
// node ends.js
//
// Why: the disc stands 49 m inside the roof's crown (radius 7,650 m) so the yard can build a ring round
// its rim (train.js), and the end ring's edge walls are pressure walls only. So at each end an annulus
// from the disc's rim (7,650 m) out past the floor (7,765 m) is covered by neither the disc nor its skirt
// (which stands outside the shield, at 7,810 m). The band-roof research's 0.01 to 0.3% leak assumed a
// disc wider than the floor; the yard's smaller disc opens the slot.
//
// The closure tested here: a still annulus of 10 t/m2 clear water on the disc's own plane, from its rim
// out to the skirt (7,650 to 7,820 m, overlapping the skirt's 10 m of water). Disc, annulus and skirt make
// one still cup, like a tunnel-boring machine's shield: its face (the disc) and its tail skin (the skirt)
// joined at the rim. The yard builds each slice behind the disc's face, inside the tail skin, so the
// annulus is never in the slice's way (3.22.5).
//
// Method (derived): Monte Carlo over the whole sphere of directions from a person's chest, 1.5 m above the
// floor. Each line's path length through every shielding volume is summed, in metres of water, which is
// tonnes a square metre at water's density:
//   - each ring's floor, 3.974 t/m2, taken as a 4 m slab just under the floor (judgement: deck and soil);
//   - each ring's water shield, 10 m outside the hull (hull 20 m under the floor), over the ring's span;
//   - each collar, 10 m of water from 15 m outside the shield, over its gap and 20 m each side;
//   - each disc's skirt, the same radius, 120 m along the axis from the disc's plane toward the ring;
//   - each disc, a 10 m slab of water (its solid centre counted as water too), 30 m off the end ring.
// The roof (0.3 t/m2) and the pressure walls are not counted. Each line's sum stops at 10 t/m2 (enough), so
// 'at least 10' below means no line seen was thinner.
//
// A second leak this check found: between a ring's shield (outer face 7,795 m) and its collar (from 7,810 m)
// is a 15 m standoff. A line that crosses the far side's floor radius in a gap at a slant rises through
// the gap, runs along the standoff over the next ring's shield and passes the collar's edge if the collar
// overlaps each ring by only 20 m. Overlaps of 20 and 60 m are tested: 60 m (a collar 200 m wide)
// leaves no line under 10 t/m2. A line under 1 t/m2 is open sky; the dose
// from open sky is MSL's 1.84 mSv a day (JPL), 0.672 Sv a year, as still-homes.js uses.
//
// Since 2026-12-19 the rings are BARE (master plan question 31): no water shield on the hull, so a line
// through a floor crosses its 3.974 t/m2 and the hull's 0.44, about 4.4 t/m2, and lines through floors give
// most of a home's dose (shield-depth.js estimates it). This script then asks what is still OPEN or thin:
// whether a slanting line can slip through a gap, under the collar and out through a bare hull, and
// whether the closures and the wider collars still earn their water. They do not both: the closures stop
// about 81 mSv a year at the end rings' first homes; 200 m collars would stop about 0.5 mSv a year, so the
// collars go back to 120 m. The first version's shielded rings
// are kept as the first three runs, the record of the correction.
// And since 2026-12-19 the discs, skirts and collars hold no water either (master plan 1.16), so the
// ends are open and nothing here closes them: these runs are the record of design B, and
// shield-depth.js gives the doses with the ends open.
const PI = Math.PI;
const R = 7765, W = 1878, G = 80, N = 10, STACK = 20, CROWN = 66;
const Rh = R + STACK, SH = 10, D_GAP = 30, Rd = R - CROWN - 49;
const COLLAR_R = Rh + SH + 15, SKIRT_W = 120, FLOOR_SLAB = 4.0, HULL_BARE = 0.44;   // the bare ring's carbon hull, t/m2 (standard-ring.js)
const zEnd = N * W + (N - 1) * G, OPEN_SKY = 1.84e-3 * 365.25;   // Sv a year
const f0 = x => Math.round(x).toLocaleString('en-US'), f1 = x => x.toFixed(1), f2 = x => x.toFixed(2), f3 = x => x.toFixed(3);

// t where the line's distance from the axis is at most rho: [t0, t1], or null
function inside(p, d, rho) {
  const a = d[0] * d[0] + d[1] * d[1], b = 2 * (p[0] * d[0] + p[1] * d[1]), c = p[0] * p[0] + p[1] * p[1] - rho * rho;
  if (a < 1e-15) return c <= 0 ? [-Infinity, Infinity] : null;
  const D = b * b - 4 * a * c; if (D < 0) return null; const s = Math.sqrt(D);
  return [(-b - s) / (2 * a), (-b + s) / (2 * a)];
}
// path length (m) for t >= 0 inside r1 <= r <= r2, z1 <= z <= z2
function path(p, d, r1, r2, z1, z2) {
  const out = inside(p, d, r2); if (!out) return 0;
  const inn = r1 > 0 ? inside(p, d, r1) : null;
  const segs = inn ? [[out[0], inn[0]], [inn[1], out[1]]] : [out];
  let tz;
  if (Math.abs(d[2]) < 1e-15) { if (p[2] < z1 || p[2] > z2) return 0; tz = [-Infinity, Infinity]; }
  else { const a = (z1 - p[2]) / d[2], b = (z2 - p[2]) / d[2]; tz = a < b ? [a, b] : [b, a]; }
  let L = 0;
  for (const [a, b] of segs) { const lo = Math.max(a, tz[0], 0), hi = Math.min(b, tz[1]); if (hi > lo) L += hi - lo; }
  return L;
}
function volumes(closure, overlap, bare) {
  const v = [];
  for (let k = 0; k < N; k++) { const z0 = k * (W + G), z1 = z0 + W;
    v.push([R, R + FLOOR_SLAB, z0, z1, FLOOR_SLAB > 0 ? 3.974 / FLOOR_SLAB : 0]);   // floor, scaled to 3.974 t/m2 straight through
    if (bare) v.push([Rh - 1, Rh, z0, z1, HULL_BARE]);                              // the bare ring's hull, a 1 m layer at 0.44 t/m2
    else v.push([Rh, Rh + SH, z0, z1, 1]); }                                        // the first version: the ring's 10 m shield
  for (let k = 0; k < N - 1; k++) { const g0 = k * (W + G) + W; v.push([COLLAR_R, COLLAR_R + SH, g0 - overlap, g0 + G + overlap, 1]); }
  v.push([COLLAR_R, COLLAR_R + SH, -D_GAP, -D_GAP + SKIRT_W, 1]);                 // bow skirt
  v.push([COLLAR_R, COLLAR_R + SH, zEnd + D_GAP - SKIRT_W, zEnd + D_GAP, 1]);      // stern skirt
  const discR = closure ? COLLAR_R + SH : Rd;                                       // the annulus reaches over the skirt's water
  v.push([0, discR, -D_GAP - SH, -D_GAP, 1]);                                       // bow disc (and annulus)
  v.push([0, discR, zEnd + D_GAP, zEnd + D_GAP + SH, 1]);                           // stern disc (and annulus)
  return v;
}
function sky(z, closure, overlap, bare, n = 600000, h = 1.5) {
  const vol = volumes(closure, overlap, bare), p = [R - h, 0, z];
  let open = 0, thin = 0, under4 = 0, minSeen = Infinity;
  for (let i = 0; i < n; i++) {
    const u = 2 * Math.random() - 1, ph = 2 * PI * Math.random(), s = Math.sqrt(1 - u * u);
    const d = [u, s * Math.cos(ph), s * Math.sin(ph)];
    let t = 0; for (const [r1, r2, z1, z2, rho] of vol) { t += rho * path(p, d, r1, r2, z1, z2); if (t >= 10) break; }
    if (t < 1) open++; else if (t < 10) thin++;
    if (t >= 1 && t < 4) under4++;
    if (t < minSeen) minSeen = t;
  }
  return { open: open / n, thin: thin / n, under4: under4 / n, minSeen };
}
const spots = [[24, 'ring 1, its first row pair, 24 m from the bow edge'], [100, 'ring 1, 100 m in'], [300, 'ring 1, 300 m in'],
  [W / 2, 'ring 1, mid-floor'], [W - 24, 'ring 1, 24 m from its gap to ring 2'], [4 * (W + G) + W / 2, 'ring 5, mid-floor'], [4 * (W + G) + 24, 'ring 5, 24 m from a gap']];
const annulusT = 10 * PI * ((COLLAR_R + SH) ** 2 - Rd ** 2), collarT = ov => 10 * 2 * PI * (COLLAR_R + SH / 2) * (G + 2 * ov);
for (const [closure, overlap, bare, title] of [
  [false, 20, false, `FIRST VERSION, shielded rings, as 3.22 was written: disc rim at ${f0(Rd)} m, skirts and collars from ${f0(COLLAR_R)} m, collars 120 m wide (20 m over each ring)`],
  [true, 20, false, `first version, with the closure, a still annulus of clear water from the disc's rim to the skirt (${f0(Rd)} to ${f0(COLLAR_R + SH)} m, ${f1(annulusT / 1e6)} Mt an end); collars as written`],
  [true, 60, false, `first version, with the closure and collars 200 m wide (60 m over each ring, ${f1(collarT(60) / 1e6)} Mt each against ${f1(collarT(20) / 1e6)})`],
  [true, 20, true, `BARE RINGS (decided 2026-12-19), with the closures and collars 120 m wide (the design)`],
  [true, 60, true, `bare rings, with the closures and collars 200 m wide: what the wider collars would add`],
  [false, 20, true, `bare rings, collars 120 m wide, no closures: what the closures still do`]]) {
  console.log(`\n--- ${title} ---`);
  for (const [z, lab] of spots) { const r = sky(z, closure, overlap, bare);
    const mid = bare ? `1 to 4 t/m2 (less than a floor) ${f3(r.under4 * 100)}%` : `1 to 10 t/m2 ${f3(r.thin * 100)}%`;
    console.log(`${lab}: open sky (under 1 t/m2) ${f3(r.open * 100)}% of the sphere, ${f1(r.open * OPEN_SKY * 1000 * 16 / 24)} mSv a year at 16 h a day; ` +
      `${mid}; the thinnest line seen ${r.minSeen >= 10 ? 'at least 10' : f1(r.minSeen)} t/m2`); }
}
console.log(`\nfor scale: the public limit is 1 mSv a year (ICRP 103); open sky all round is ${f0(OPEN_SKY * 1000)} mSv a year`);
