// How much the shield buys, and what it costs (2026-12-19): the operator asked whether the fleet could
// stop caring about space radiation, other than strong local sources, now that a person who dies wakes
// in a new body. node shield-depth.js
// Decided the same day, in two steps: bare rings ("Yes, bare rings", master plan 1.11), then no shield
// water anywhere ("Let's go ahead and get rid of it. Since we got rid of the main shields.", 1.16).
//
// Part 1, the dose anchors (README section 13 gives the sources):
// - Mewaldt et al. 2005 (ICRC Pune), Table 1, unshielded dose equivalent at 1 AU: solar maximum
//   39 cSv a year (modulation 925 MV), solar minimum 88 (325 MV), the estimated 1890 minimum 147
//   (100 MV). Outside the heliosphere the modulation is about 0, so the dose is above 147; how far
//   above depends on the interstellar spectrum, "possibly by as much as a factor of ~2" (their words).
// - Globus and Strout 2017 (OLTARIS, deep space, 1977-78 solar minimum), effective dose behind water,
//   already used by the sizes research (2026-11-13) section 7. Past 7 t/m2 it is extended at the last
//   row's ratio, which gives about 4 mSv at 10 t/m2 (the sizes research: 5 mSv at 9 to 10).
//
// Part 2, ring D with its hull's water shield at several depths, as standard-ring.js and build-pace.js
// count it: the hull carries the shield spinning, so a thinner shield also thins the hull.
//
// Part 3, the dose on a floor for four designs of the 10-ring train: rays spread evenly over the sphere,
// each direction's share times the dose behind what that direction crosses. Floors, their soil, the roof
// and the hull are counted as water (about 4.7 t/m2 on ring D), which is a LOWER bound: soil and steel
// shield less per tonne than water (the Globus and Strout regolith column is about three times the water
// one at 4.5 t/m2), so lines through floors may give up to about three times what is printed.
//
// Part 4, the same for the steel ship of master plan 1.14, whose steel hull makes a floor about 8.9 t/m2.
// Part 5, the storm refuge under each floor.
const g = 9.80665, PI = Math.PI;
const f0 = x => Math.round(x).toLocaleString('en-US'), f2 = x => x.toFixed(2);

// --- Part 1 ---
const MEWALDT = [['solar maximum', 925, 39], ['solar minimum', 325, 88], ['estimated 1890 minimum', 100, 147]];
console.log('--- unshielded dose at 1 AU (Mewaldt et al. 2005, Table 1) ---');
for (const [n, phi, cSv] of MEWALDT) console.log(`  ${n} (${phi} MV): ${cSv} cSv a year, ${f2(cSv * 10 / 365.25)} mSv a day`);
console.log(`  outside the heliosphere (about 0 MV): above ${MEWALDT[2][2]} cSv; ${f2(147 / 88)} times solar minimum at 100 MV, up to about twice that with a higher interstellar spectrum`);

const GLOBUS = [462, 200, 147, 101, 67, 43, 26.5, 16.1]; // mSv a year behind 0..7 t/m2 of water
const behind = d => { // mSv a year behind d t/m2 of water, deep space, solar minimum
  if (d >= 7) return GLOBUS[7] * Math.pow(GLOBUS[7] / GLOBUS[6], d - 7);
  const i = Math.floor(d), t = d - i; return GLOBUS[i] + t * (GLOBUS[i + 1] - GLOBUS[i]);
};
console.log(`behind water: 10 t/m2 ${f2(behind(10))} mSv a year (extended), 0.2 t/m2 (a storm shelter's 20 cm) ${f0(behind(0.2))}`);

// --- Part 2 ---
const R = 7765, L = 39 * 48 + 6, STACK = 20, CROWN = 66, WALL_H = CROWN + STACK;
const FLOOR_T = 3.974, ROOF_T = 0.3, AIR_T = 0.068 + 0.0156, HOMES = 100595;
const [S_W, RHO] = [1275e6, 1560];                 // carbon T700S composite, gen_rules.ron
const Rh = R + STACK, floor = 2 * PI * R * L, hullA = 2 * PI * Rh * L, walls = 2 * 2 * PI * Rh * WALL_H;
const FIBRE = 0.692, KWH_FIBRE = 148 + 70.7, KWH_RESIN = 40; // build-pace.js: fibre from scratch, resin
function ringAt(sh) { // tonnes, TWh
  const q = (FLOOR_T + sh + ROOF_T) * 1000 * g;
  const wallT = q * Rh / (S_W - RHO * g * Rh) * RHO / 1000;
  const m = { floor: FLOOR_T * floor, shield: sh * hullA, hull: wallT * hullA, roof: ROOF_T * (floor + walls), air: AIR_T * floor };
  const tot = Object.values(m).reduce((a, b) => a + b, 0);
  // build-pace.js's bill: soil and homes 238 Mt at 0.05 kWh/kg, deck steel 126 Mt at 2.0, the roof at 2.0,
  // 2 Mt of oxygen at 6.0, shield water at 0.2; tonnes x kWh/kg x 1000 kg/t / 1e9 = TWh
  const twh = (m.shield * 0.2 + 238e6 * 0.05 + 126e6 * 2.0 + m.hull * (FIBRE * KWH_FIBRE + (1 - FIBRE) * KWH_RESIN) + m.roof * 2.0 + 2e6 * 6) / 1e6;
  return { sh, wallT, tot, twh };
}
console.log('\n--- ring D (7,765 x 1,878 m) with its hull\'s water shield at several depths ---');
for (const sh of [0, 1, 3, 5, 7, 10]) {
  const r = ringAt(sh);
  console.log(`  shield ${sh} t/m2: hull ${f2(r.wallT)} t/m2, ring ${f0(r.tot / 1e6)} Mt, ${f0(r.twh)} TWh (${f0(r.twh * 1000 / HOMES)} GWh a home), a year's leg ${f2(r.twh / 8766)} TW`);
}

// --- Part 3 ---
// The dose on a floor: rays spread evenly over the whole sphere from a point 1.5 m above the floor. Cosmic
// rays come from every direction alike, so every direction weighs the same, and the half of them that come
// up through the floor count too. Each ray is followed out to the cylinder of the floors: if it meets a
// ring's floor there it has crossed a floor (FLOOR_STACK, plus the ring's own shield if it has one); if it
// meets the cylinder in a gap between rings, or leaves past the last floor at either end, it has crossed
// only a collar, a skirt or a disc (their shield, or nothing). The rings' edge walls are counted as
// nothing, so a first row's figure is an upper bound.
// Corrected 2026-12-19: this part first took train.js's view shares, which are a floor's cosine-weighted
// sky (the half above the floor, weighted as light falls on it), as shares of the whole sphere. That left
// out the floor under a person and gave the train's ends twice their weight: design B read 27 to 107 mSv a
// year, C 154 to 280 and D 169 to 307.
const FLOOR_STACK = FLOOR_T + ROOF_T + 0.44;          // floor and contents, roof, the thinnest hull: about 4.7 t/m2
const DISC_FRAME = 0.288e9, DISC_WATER = 1.921e9;   // train.js: a disc at 10 t/m2 is 2.21 Gt, 15% of it frame
const COLLAR_200 = 98.2e6, COLLAR_120 = 58.9e6;      // a collar at 10 t/m2, 200 m wide (the first version) or 120 m (bare rings: ends.js)
const P = 2.58e12, ETA = 0.6, VE = 30e3;              // the yard's power, the drive's efficiency and exhaust speed (train.js)
function mulberry32(a) { return () => { a |= 0; a = a + 0x6D2B79F5 | 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; }; }
// the share of the sphere that meets a floor, seen from z_in metres into ring k (0 first) of n rings,
// each w long with gaps of gap, floors at radius r
function floorShare(r, w, gap, n, k, zIn, rays = 400000, h = 1.5) {
  const rnd = mulberry32(20261219), z0 = k * (w + gap) + zIn, px = r - h, span = w + gap;
  let hit = 0;
  for (let i = 0; i < rays; i++) {
    const dx = 2 * rnd() - 1, ph = 2 * PI * rnd(), s = Math.sqrt(1 - dx * dx), dy = s * Math.cos(ph), dz = s * Math.sin(ph);
    const a = dx * dx + dy * dy; if (a < 1e-12) continue;   // along the axis: out through an end
    const b = 2 * px * dx, c = px * px - r * r, t = (-b + Math.sqrt(b * b - 4 * a * c)) / (2 * a), z = z0 + t * dz;
    const j = Math.floor(z / span); if (j >= 0 && j < n && z - j * span <= w) hit++;
  }
  return hit / rays;
}
// mSv a year: lines through floors counted as water (the low figure), then at three times (the high one)
const dose = (fl, stack, endSh) => { const f = fl * behind(stack), e = (1 - fl) * behind(endSh); return [f + e, 3 * f + e]; };
const span = ([lo, hi]) => f0(lo) === f0(hi) ? f0(lo) : `${f0(lo)} to ${f0(hi)}`;
const SPOTS = [[0, 24, 'ring 1 (an end), its first row'], [0, L / 2, 'ring 1, mid-floor'], [4, L / 2, 'ring 5 (mid-train), mid-floor']];
const SHARES = SPOTS.map(([k, z]) => floorShare(R, L, 80, 10, k, z));
const DESIGNS = [   // name, t/m2 on the rings, t/m2 on discs, skirts and collars, a collar's mass at 10 t/m2
  ['A. the first version: 10 t/m2 on rings, discs and collars (collars 200 m)', 10, 10, COLLAR_200],
  ['B. decided first, 2026-12-19: bare rings; discs, skirts and collars keep 10 t/m2 (collars 120 m)', 0, 10, COLLAR_120],
  ['C. storm-proof only: bare rings; discs and collars with 20 cm of water', 0, 0.2, COLLAR_120],
  ['D. DECIDED 2026-12-19 (master plan 1.16): no shield water anywhere; the discs their frames; storms in a refuge under each floor', 0, 0, COLLAR_120],
];
const trainOf = (n, ring, endSh, collar) => n * ring + 2 * (DISC_FRAME + DISC_WATER * endSh / 10) + (n + 1) * collar * endSh / 10;   // collars between rings, a skirt at each end
console.log(`\n--- four designs: a 10-ring train, and the dose on a floor near a star (floors as water, then at three times) ---`);
console.log(`  share of the sphere that meets a floor: ${SPOTS.map(([, , l], i) => `${l} ${(SHARES[i] * 100).toFixed(1)}%`).join(', ')}`);
for (const [name, ringSh, endSh, collar] of DESIGNS) {
  const r = ringAt(ringSh), train = trainOf(10, r.tot, endSh, collar);
  const push = 2 * ETA * P / (VE * train * 1000) / g, yard = r.twh * 1e12 / 8766, pushOwn = 2 * ETA * yard / (VE * train * 1000) / g;
  const stack = FLOOR_STACK - 0.44 + r.wallT + ringSh;   // the floor, the roof, this design's hull and its shield
  const parts = SPOTS.map(([, , l], i) => `${l} ${span(dose(SHARES[i], stack, endSh))} mSv`);
  console.log(`  ${name}\n    ring ${f0(r.tot / 1e6)} Mt, train ${f2(train / 1e9)} Gt; push ${push.toExponential(2)} g on 2.58 TW, ${pushOwn.toExponential(2)} g on its own year-leg yard of ${f2(yard / 1e12)} TW; a year: ${parts.join(', ')}`);
}
{ const r = ringAt(0), yard = r.twh * 1e12 / 8766;
  console.log(`  D's trains: ${[2, 10, 20].map(n => { const t = trainOf(n, r.tot, 0, 0); return `${n} rings ${f2(t / 1e9)} Gt (push ${(2 * ETA * yard / (VE * t * 1000) / g).toExponential(1)} g on ${f2(yard / 1e12)} TW)`; }).join(', ')}; ` +
    `the discs' frames are kept at their size for 10 t/m2 of water, an upper bound until their own pass`); }
console.log(`  between the stars every figure rises: by ${f2(147 / 88)} times at Mewaldt's 100 MV, and up to about twice that (Part 1)`);

// --- Part 4 ---
// The steel ship of master plan 1.14 (material-rings.js): two rings 2,286 m in radius and 2,670 m long with
// an 80 m gap, a 4.65 t/m2 steel hull, so a line through a floor crosses about 8.9 t/m2. Its caps held
// 10 t/m2 of water before 1.16; since then, nothing.
const STEEL = { r: 2286, w: 2670, hull: 4.65 };
const STEEL_SPOTS = [[24, 'its first row, by an open end'], [STEEL.w / 2, 'mid-floor'], [STEEL.w - 24, 'its last row, by the gap']];
const steelShares = STEEL_SPOTS.map(([z]) => floorShare(STEEL.r, STEEL.w, 80, 2, 0, z));
const steelStack = FLOOR_T + ROOF_T + STEEL.hull;
console.log(`\n--- the steel ship (master plan 1.14): the dose on a floor near a star; a line through a floor crosses ${f2(steelStack)} t/m2 ---`);
console.log(`  share of the sphere that meets a floor: ${STEEL_SPOTS.map(([, l], i) => `${l} ${(steelShares[i] * 100).toFixed(1)}%`).join(', ')}`);
for (const [name, endSh] of [['with 10 t/m2 of water in its caps (before 1.16)', 10], ['no shield water (decided, 1.16)', 0]])
  console.log(`  ${name}: ${STEEL_SPOTS.map(([, l], i) => `${l} ${span(dose(steelShares[i], steelStack, endSh))} mSv`).join(', ')}`);

// --- Part 5 ---
// The storm refuge: the deck below each home (the underside), with the floor overhead and the hull beneath.
console.log(`\n--- solar storms ---`);
console.log(`  a storm shelter needs 10 to 20 cm of water (0.1 to 0.2 t/m2). Under a floor: overhead the floor and the roof, ${f2(FLOOR_T + ROOF_T)} t/m2; ` +
  `beneath, the hull, ${f2(STEEL.hull)} t/m2 on the steel ship and 0.44 on ring D's carbon. Every line out of the refuge crosses one or the other, ` +
  `except lines along the deck toward an open end, which leave through the ring's edge wall; those are a sliver of the sphere, since the deck is 13 m tall and curves away`);
console.log(`  on an open floor the share of a storm that comes in through the open ends is the share that misses the floors: ` +
  `${STEEL_SPOTS.map(([, l], i) => `${((1 - steelShares[i]) * 100).toFixed(0)}% at ${l}`).join(', ')} on the steel ship`);
