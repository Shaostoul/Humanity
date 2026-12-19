// The largest ring (2026-12-18): how far the standard ring's radius could go, with today's fibres and
// with stronger ones, and what a bigger ring does to the build time per ring. node max-radius.js
//
// The operator asked "What's the maximum radius ring we can build?" (relayed by the orchestrator).
// A spinning wall at 1 g pulls on itself with stress rho g R, so a wall that holds only itself (and
// nothing else) is possible out to R_max = s_w / (rho g), with s_w the working stress (gen_rules.ron:
// NASA-STD-5001B's factors as the hull-materials scan applies them, composites at ultimate / 2.0).
// Below R_max the wall with a load q is t = q R / (s_w - rho g R) (the drum-limits finding).
const g = 9.80665, PI = Math.PI;
const f0 = x => Math.round(x).toLocaleString('en-US'), f1 = x => x.toFixed(1), f2 = x => x.toFixed(2);
// working stress (MPa), density (kg/m3), where from
const MATS = [
  ['aluminium 2219-T87', 213, 2840, 'gen_rules.ron, E F10'],
  ['S690QL steel', 355, 7850, 'gen_rules.ron, F-structure F2'],
  ['Ti-6Al-4V', 448, 4470, 'gen_rules.ron, E F9'],
  ['maraging T-250', 952, 8027, 'gen_rules.ron, E F4'],
  ['basalt fibre composite', 655, 2060, 'gen_rules.ron, E F30'],
  ['aramid fibre composite', 828, 1344, 'gen_rules.ron, drum-limits F4'],
  ['carbon T700S composite', 1275, 1560, 'gen_rules.ron, drum-limits F5'],
  // Stronger carbon, in production since 2014 (T1100G) and announced 2023 (T1200). T1100G's composite
  // strength is Toray's own, 3,460 MPa at 60% fibre; T1200's fibre is 8.0 GPa and no composite figure is
  // published, so it takes T1100G's composite-to-fibre ratio, 3,460 / 7,000 (derived). Density: 60% fibre
  // at 1.79 g/cm3 and 40% epoxy at about 1.2 (judgement), as T700S's 1,560 works out.
  ['carbon T1100G composite', 3460 / 2, 1554, 'Toray T1100G data sheet, 3,460 MPa at 60% fibre'],
  ['carbon T1200 composite (estimate)', 8000 * 3460 / 7000 / 2, 1554, 'Toray 2023, fibre 8.0 GPa; composite derived'],
  // Carbon nanotube fibre: 8.2 GPa quasi-static, the best this scan found (Zhang and others, Science 2024).
  // As a composite it is a what-if: the same ratio, at 1,300 kg/m3 (judgement; no density was read).
  ['nanotube fibre composite (what-if)', 8200 * 3460 / 7000 / 2, 1300, 'Zhang and others 2024, fibre 8.2 GPa; composite a what-if'],
];
console.log('--- 1. the widest ring a wall can make at 1 g, holding only itself ---');
for (const [n, s, rho, src] of MATS) console.log(`${n}: working ${f0(s)} MPa, ${f0(rho)} kg/m3 -> ${f1(s * 1e6 / (rho * g) / 1000)} km (${src})`);

// The practical ceiling: where the hull weighs as much as the 10 t/m2 shield it carries, so it doubles
// the ring's shell. With load q: m = q R / (s_w/rho - g R) = 10,000 kg/m2  ->  R = (s_w/rho) / (g + q/m).
const Q_BAND = (3.974 + 10 + 0.3) * 1000 * g;           // the train's band: floor, shield, roof; the air through the roof's ties
const Q_DRUM = Q_BAND - 0.3 * 1000 * g + 101325;        // a drum: floor, shield and the air on the hull (3.20.3's load)
console.log(`\n--- 2. the practical ceiling: the hull as heavy as the shield (band load ${f1(Q_BAND / 1000)} kPa, drum load ${f1(Q_DRUM / 1000)} kPa) ---`);
for (const [n, s, rho] of MATS.slice(4)) { const sr = s * 1e6 / rho;
  console.log(`${n}: band ${f1(sr / (g + Q_BAND / 1e4) / 1000)} km, drum ${f1(sr / (g + Q_DRUM / 1e4) / 1000)} km`); }

// The Bishop ring: 1,000 km in radius (Bishop 1997, as Wikipedia describes it, not opened). Holding only
// itself at 1 g it needs a working specific strength of g R.
const need = g * 1e6;
console.log(`\n--- 3. a Bishop ring, 1,000 km ---\nholding only itself it needs ${f1(need / 1e6)} MJ/kg of working specific strength (${f1(need * 2 / 1e6)} at failure, at the factor of 2); T700S composite works at ${f2(1275e6 / 1560 / 1e6)}, ${f1(need / (1275e6 / 1560))} times short; T1100G composite ${f2(1730e6 / 1554 / 1e6)}, ${f1(need / (1730e6 / 1554))} times short`);
console.log(`even the nanotube fibre itself (8.2 GPa at an assumed 1,300 kg/m3) breaks at ${f1(8.2e9 / 1300 / 1e6)} MJ/kg, short of the ${f1(need * 2 / 1e6)} a factor of 2 asks`);

// 4. Rings of the standard width (1,878 m, 39 row pairs) at larger radii: mass, energy, build time at
// ring D's yard (sized to build ring D in a year, 1.67 TW: build-pace.js), and what people meet.
const W = 1878, STACK = 20, FLOOR_T = 3.974, SHIELD_T = 10, ROOF_T = 0.3, AIR_T = 0.0836, CROWN = 66;
const homes = R => Math.floor(Math.floor(2 * PI * R / 142) * 4 * Math.floor((W - 6) / 48) * 2 * 0.94);
const KWH = { water: 0.2, soil: 0.05, steel: 2.0, fibre: 148, resin: 40, glass: 2.0, oxygen: 6.0 };   // build-pace.js
const YARD_W = 14666e12 / (365.25 * 24);   // W: ring D in one year
function ring(R, mat) {
  const [, s, rho] = MATS.find(m => m[0] === mat), Rh = R + STACK, left = s * 1e6 - rho * g * Rh;
  if (left <= 0) return null;
  const hull_m2 = Q_BAND * Rh / left * rho / 1000, floor = 2 * PI * R * W, hullA = 2 * PI * Rh * W, walls = 2 * 2 * PI * Rh * (CROWN + STACK);
  const m = { floor: FLOOR_T * floor, shield: SHIELD_T * hullA, hull: hull_m2 * hullA, roof: ROOF_T * (floor + walls), air: AIR_T * floor };
  const kwh = m.shield * KWH.water + 2.6 * floor * KWH.soil + 1.374 * floor * KWH.steel + m.hull * (0.6 * KWH.fibre + 0.4 * KWH.resin) + m.roof * KWH.glass + 0.23 * m.air * KWH.oxygen; // t * kWh/kg -> MWh
  const E = kwh * 1000 / 1e9;   // TWh
  const tot = Object.values(m).reduce((a, b) => a + b, 0), h = homes(R), disc = SHIELD_T * PI * (R - CROWN - 49) ** 2;
  return { R, h, hull_m2, tot, E, perHome: E * 1000 / h, years: E * 1e12 / YARD_W / 8766, turn: 2 * PI * Math.sqrt(R / g), rim: Math.sqrt(g * R), lift: R / 10 / 60, disc, discE: disc * KWH.water * 1.15 * 1000 / 1e9 };
}
console.log(`\n--- 4. a ring 1,878 m wide at larger radii, band loads; built by ring D's yard (1.67 TW, a ring D a year) ---`);
for (const mat of ['carbon T700S composite', 'carbon T1100G composite']) {
  console.log(mat + ':');
  for (const R of [2465, 7765, 15000, 25000, 40000, 60000]) { const r = ring(R, mat); if (!r) { console.log(`  ${R / 1000} km: cannot hold itself`); continue; }
    console.log(`  ${f1(R / 1000)} km: ${f0(r.h)} homes; hull ${f2(r.hull_m2)} t/m2; ${f2(r.tot / 1e9)} Gt; ${f0(r.E)} TWh (${f0(r.perHome)} GWh a home); ${f1(r.years)} years at ring D's yard; ` +
      `a turn in ${f1(r.turn / 60)} min, rim ${f0(r.rim)} m/s, a 10 m/s lift to the axis ${f0(r.lift)} min; each disc ${f1(r.disc / 1e9)} Gt of water, ${f0(r.discE)} TWh`); }
}
// 5. Keeping "one ring a leg" with a bigger radius means a narrower ring: the width that costs ring D's energy.
console.log(`\n--- 5. one ring a leg at ring D's energy (14,666 TWh): how wide, and how many homes ---`);
for (const mat of ['carbon T700S composite', 'carbon T1100G composite']) for (const R of [7765, 15000, 25000]) {
  const r = ring(R, mat); if (!r) continue; const frac = 14666 / r.E;
  console.log(`${mat}, ${f1(R / 1000)} km: ${f0(W * frac)} m wide, about ${f0(r.h * frac)} homes`); }
