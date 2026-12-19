// How much the shield buys, and what it costs (2026-12-19): the operator asked whether the fleet could
// stop caring about space radiation, other than strong local sources, now that a person who dies wakes
// in a new body. node shield-depth.js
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
// Part 3, the dose on a floor for three designs, from the view shares train.js prints (README section
// 10): each direction's share of the sphere times the dose behind what that direction crosses. Floors,
// their soil and the hull are counted as water (about 4.7 t/m2), which is a LOWER bound: soil and steel
// shield less per tonne than water (the Globus and Strout regolith column is about three times the water
// one at 4.5 t/m2), so lines through floors may give up to about three times what is printed.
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
// View shares (percent of the sphere) from train.js, 10-ring train: floors (own + other rings), collars,
// discs (bow + stern, clear and solid).
const VIEW = { 'ring 1 (an end)': { floors: 11.6 + 38.1, collars: 2.0, discs: 43.6 + 0.5 + 4.0 + 0.2 },
               'ring 5 (mid-train)': { floors: 11.6 + 59.4, collars: 2.9, discs: 14.0 + 0.8 + 10.7 + 0.6 } };
const FLOOR_STACK = FLOOR_T + ROOF_T + 0.44;          // floor and contents, roof, the thinnest hull: about 4.7 t/m2
const DISC_FRAME = 0.288e9, DISC_WATER = 1.921e9;   // train.js: a disc at 10 t/m2 is 2.21 Gt, 15% of it frame
const COLLAR_200 = 98.2e6, COLLAR_120 = 58.9e6;      // a collar at 10 t/m2, 200 m wide (the first version) or 120 m (bare rings: ends.js)
const P = 2.58e12, ETA = 0.6, VE = 30e3;              // the yard's power, the drive's efficiency and exhaust speed (train.js)
const DESIGNS = [   // name, t/m2 on the rings, t/m2 on discs, skirts and collars, a collar's mass at 10 t/m2
  ['A. the first version: 10 t/m2 on rings, discs and collars (collars 200 m)', 10, 10, COLLAR_200],
  ['B. DECIDED 2026-12-19: bare rings; discs, skirts and collars keep 10 t/m2 (collars 120 m)', 0, 10, COLLAR_120],
  ['C. storm-proof only: bare rings; discs and collars with 20 cm of water', 0, 0.2, COLLAR_120],
];
console.log('\n--- three designs: a 10-ring train, and the dose on a floor near a star (floors as water, then at three times) ---');
for (const [name, ringSh, endSh, collar] of DESIGNS) {
  const r = ringAt(ringSh);
  const train = 10 * r.tot + 2 * (DISC_FRAME + DISC_WATER * endSh / 10) + 11 * collar * endSh / 10;   // nine collars and two skirts
  const push = 2 * ETA * P / (VE * train * 1000) / g, yard = r.twh * 1e12 / 8766, pushOwn = 2 * ETA * yard / (VE * train * 1000) / g;
  const parts = Object.entries(VIEW).map(([where, v]) => {
    const ends = (v.collars + v.discs) * behind(endSh) / 100, floors = v.floors * behind(FLOOR_STACK + ringSh) / 100;
    // lower bound: floors as water; upper: lines through floors at three times (soil and steel, not water)
    const lo = f0(floors + ends), hi = f0(3 * floors + ends);
    return `${where} ${lo === hi ? lo : lo + ' to ' + hi} mSv`;
  });
  console.log(`  ${name}\n    ring ${f0(r.tot / 1e6)} Mt, train ${f2(train / 1e9)} Gt; push ${push.toExponential(2)} g on 2.58 TW, ${pushOwn.toExponential(2)} g on its own year-leg yard of ${f2(yard / 1e12)} TW; a year: ${parts.join(', ')}`);
}
console.log(`\nsolar storms: a storm shelter needs 10 to 20 cm of water (0.1 to 0.2 t/m2); every line through a floor crosses about ${f2(FLOOR_STACK)} t/m2`);
