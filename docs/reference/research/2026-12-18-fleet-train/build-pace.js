// Build pace (2026-12-18, corrected the same day after an independent check): what one standard ring
// takes, the throughput "one ring a leg" implies, how long a leg is, and the jump's charge.
// node build-pace.js
//
// Rings from standard-ring.js: D (recommended, 7,765 x 1,878 m, 100,595 homes) and C (7,765 x 9,318 m,
// today's 1,000,000 module ring), B (2,465 x 2,958 m, carbon) and A (1 km, steel) for comparison.
// Floor contents 3.974 t/m2 are 17.5 cm of steel deck plate (1.374 t) and 2.6 t of soil, homes and the
// rest (the sizes research, section 6). Energy figures: each marked with its source or as a judgement.
//
// Corrections of 2026-12-18 (after the check):
// - The composite's fibre share is 60% by VOLUME; by mass it is 0.6 x 1,800 / 1,560 = 69.2% (T700S fibre
//   at 1.80 g/cm3, drum-limits F5; resin 1,200 kg/m3, judgement). The first version took 60% by mass.
// - E F29's 148 kWh/kg starts at polymerising acrylonitrile (DOE's table: polymerization, spinning,
//   oxidation and carbonization, finishing). The resin is costed from CO2 and water (B F25), so the fibre's
//   precursor is now costed the same way: acrylonitrile from CO2, water and nitrogen (below).
const PI = Math.PI;
const f0 = x => Math.round(x).toLocaleString('en-US'), f1 = x => x.toFixed(1), f2 = x => x.toFixed(2), f3 = x => x.toPrecision(3);

// THE PRECURSOR (derived from B F25's figures; each step's assumption marked):
// - PAN gives about half its mass as carbon fibre: 2.0 kg of acrylonitrile (AN) a kg of fibre (judgement;
//   PAN is 68% carbon by mass and the fibre about 95%, with losses in oxidation and carbonisation).
// - AN by ammoxidation, C3H6 + NH3 + 1.5 O2 -> C3H3N + 3 H2O, at 80% selectivity on propylene and 1.2 mol
//   of ammonia a mol (judgement): 0.991 kg of propylene and 0.385 kg of ammonia a kg of AN; the oxygen is
//   the electrolysers' by-product.
// - Propylene by methanol-to-olefins from CO2 and hydrogen: 30 to 33 kWh/kg (B F25, derived), 31.5 taken.
// - Ammonia from nitrogen and hydrogen: 0.178 kg of hydrogen a kg at 55 kWh/kg (B F25's hydrogen figure),
//   9.8 kWh, plus 1.0 for the synthesis loop and the nitrogen (judgement): 10.8 kWh/kg.
const AN_PER_FIBRE = 2.0, PROPYLENE_PER_AN = 1.25 * 42.08 / 53.06, NH3_PER_AN = 1.2 * 17.03 / 53.06;
const KWH_PROPYLENE = 31.5, KWH_NH3 = (3 * 1.008 / 17.03) * 55 + 1.0;
const KWH_AN = PROPYLENE_PER_AN * KWH_PROPYLENE + NH3_PER_AN * KWH_NH3;
const N_PER_FIBRE = AN_PER_FIBRE * 14.007 / 53.06;          // kg of nitrogen through the precursor a kg of fibre
const FIBRE_MASS_SHARE = 0.6 * 1800 / 1560;                 // 0.692
const KWH = { // kWh per kg
  water_ice: 0.2,    // derived: ice warmed from about 100 K (about 0.3 MJ/kg), melted (0.334 MJ/kg), warmed to 20 C (0.084): 0.72 MJ/kg
  water_clay: 2.9,   // derived in B (section 2's table): 2.0 to 3.8 kWh of heat a kg of water from clay-bearing rock at 600 C (the mid value)
  steel: 2.0,        // judgement: B gives only the carbonyl reaction's heat, 0.87 kWh/kg of iron; the plant, rolling and forming more
  soil: 0.05,        // judgement: crushing and mixing rock with compost
  fibre_on_site: 148, // E, F29: carbon fibre from acrylonitrile, on site (DOE)
  precursor: AN_PER_FIBRE * KWH_AN,                         // derived above, a kg of fibre
  resin: 40,         // judgement: B, F24 and F25: methanol 10.4 kWh/kg then olefins 30 to 33 (plastics from CO2 and water), plus polymerising
  glass: 2.0,        // judgement: melting silicate rock to glass
  oxygen: 6.0,       // judgement: water electrolysis, about 50 kWh a kg of hydrogen, 8 kg of oxygen with each
};
console.log(`--- the precursor ---\nacrylonitrile from CO2, water and nitrogen: ${f2(PROPYLENE_PER_AN)} kg of propylene at ${KWH_PROPYLENE} kWh/kg and ${f2(NH3_PER_AN)} kg of ammonia at ${f1(KWH_NH3)} kWh/kg a kg, ${f1(KWH_AN)} kWh/kg; ` +
  `${AN_PER_FIBRE} kg a kg of fibre adds ${f0(KWH.precursor)} kWh/kg to E F29's 148, ${f0(148 + KWH.precursor)} kWh/kg of fibre from scratch; ${f2(N_PER_FIBRE)} kg of nitrogen passes through the precursor a kg of fibre`);
console.log(`the composite: fibre ${f1(FIBRE_MASS_SHARE * 100)}% by mass (60% by volume), resin ${f1((1 - FIBRE_MASS_SHARE) * 100)}%: ` +
  `${f1(FIBRE_MASS_SHARE * 148 + (1 - FIBRE_MASS_SHARE) * KWH.resin)} kWh/kg on E F29's figure alone, ${f1(FIBRE_MASS_SHARE * (148 + KWH.precursor) + (1 - FIBRE_MASS_SHARE) * KWH.resin)} with the precursor (the first version: ${f1(0.6 * 148 + 0.4 * 40)})`);

// masses in Mt from standard-ring.js (floor, shield, hull, roof, air) and the floor area in km2. The rings
// are BARE since 2026-12-19 (master plan question 31): no shield, so a thinner hull. The first version's
// shielded ring D, for comparison: shield 919, hull 135 (22,624 TWh; shield-depth.js prints both).
const RINGS = {
  D: { name: 'D, 7,765 x 1,878 m (recommended)', homes: 100595, floor: 91.6, shield: 0, hull: 40.45, hullMat: 'carbon', roof: 30, air: 7.66 },
  C: { name: 'C, 7,765 x 9,318 m (the built 1,000,000 ring)', homes: 500395, floor: 454.6, shield: 0, hull: 200.7, hullMat: 'carbon', roof: 139, air: 38 },
  B: { name: 'B, 2,465 x 2,958 m, carbon', homes: 50000, floor: 45.8, shield: 0, hull: 6.1, hullMat: 'carbon', roof: 15, air: 4 },
  A: { name: 'A, 1,000 x 1,200 m, S690QL steel', homes: 7941, floor: 7.5, shield: 0, hull: 9.3, hullMat: 'steel', roof: 3, air: 1 },
};
const STEEL_DECK = 1.374, SOIL = 2.6;
function bill(r, { water = 'water_ice', precursor = true } = {}) {
  const fib = FIBRE_MASS_SHARE * r.hull;
  const parts = [
    ['shield water', r.shield, KWH[water]],
    ['soil, homes and the rest', SOIL * r.floor, KWH.soil],
    ['steel deck plate', STEEL_DECK * r.floor, KWH.steel],
    ...(r.hullMat === 'carbon' ? [
      ['hull fibre, made on site from acrylonitrile', fib, KWH.fibre_on_site],
      ...(precursor ? [['the fibre\'s precursor, acrylonitrile from CO2, water and nitrogen', fib, KWH.precursor]] : []),
      ['hull resin', r.hull - fib, KWH.resin]] : [['hull steel', r.hull, KWH.steel]]),
    ['roof and edge walls (glass, ribs)', r.roof, KWH.glass],
    ['air: oxygen (the nitrogen is question 22)', 0.23 * r.air, KWH.oxygen],
  ];
  const mt = parts.filter(p => !p[0].includes('precursor')).reduce((a, p) => a + p[1], 0), twh = parts.reduce((a, p) => a + p[1] * p[2], 0); // Mt * kWh/kg = TWh
  return { parts, mt, twh };
}
for (const k of ['D', 'C', 'B', 'A']) {
  const r = RINGS[k], b = bill(r), b0 = bill(r, { precursor: false });
  console.log(`\n${r.name}: ${f0(b.mt)} Mt, ${f0(b.twh)} TWh (${f0(b.twh * 1000 / r.homes)} GWh a home); without the precursor ${f0(b0.twh)} TWh (${f0(b0.twh * 1000 / r.homes)} GWh a home)`);
  for (const [n, m, e] of b.parts) console.log(`  ${n}: ${f0(m)} Mt at ${e < 1 ? f2(e) : f1(e)} kWh/kg = ${f0(m * e)} TWh (${f1(m * e / b.twh * 100)}%)`);
  if (k === 'D') {
    if (r.shield > 0) { const c = bill(r, { water: 'water_clay' }); console.log(`  with the water from clay-bearing rock instead of ice: ${f0(c.twh)} TWh`); }
    console.log(`  nitrogen through the fibre's precursor: ${f0(FIBRE_MASS_SHARE * r.hull * N_PER_FIBRE)} Mt a ring, against about ${f1(r.air * 0.755)} Mt in its air`);
  }
}

// An end disc with its closure (train.js, ends.js): 10 t/m2 of water to 7,820 m, a frame at 15% of it in steel.
{ const water = 10 * PI * 7820 ** 2 / 1e6, frame = 0.15 * water, D = bill(RINGS.D);   // Mt
  const e = water * KWH.water_ice + frame * KWH.steel;
  console.log(`\nan end disc with its closure: ${f0(water)} Mt of water at ${KWH.water_ice} and a ${f0(frame)} Mt steel frame at ${KWH.steel} kWh/kg: ${f0(e)} TWh, a ${f0(D.twh / e)}th of ring D`); }

// Throughput for "one ring a leg", for ring D, against Earth.
const STEEL_2024 = 1882.6e6 / 365.25, EXTRACT = 106e9 / 365.25;  // t a day: worldsteel 2024; UNEP IRP, 106 Gt a year (B F28)
const D = bill(RINGS.D), D0 = bill(RINGS.D, { precursor: false });
console.log(`\n--- one ring D a leg (${f0(D.mt)} Mt, ${f0(D.twh)} TWh with the precursor; ${f0(D0.twh)} without) ---`);
for (const days of [90, 365, 1826, 3652]) {
  const tpd = D.mt * 1e6 / days, P = D.twh * 1e12 / (days * 24), P0 = D0.twh * 1e12 / (days * 24);   // W
  const coll = P / (1361 * 0.25);    // m2 of collector at 1 AU if a quarter of the sunlight becomes useful work (judgement)
  console.log(`${days} days: ${f1(tpd / 1e6)} Mt a day (${f1(tpd / STEEL_2024)} times the world's steel, ${f1(tpd / EXTRACT * 100)}% of all it extracts); ` +
    `${f2(P / 1e12)} TW on average (${f2(P0 / 1e12)} without the precursor), ${f0(coll / 1e6)} km2 of collector at 1 AU (${f1(Math.sqrt(coll / PI) / 1000)} km radius)`);
}
// what each home's share is in Earth terms: the built stock a person and the extraction a person
console.log(`a home of ring D is ${f0(D.mt * 1e6 / RINGS.D.homes)} t of material; the industrial countries keep 335 t of built stock a person (B, F32), and the world uses 39 kg a person a day, 14.2 t a year (B, F28)`);

// The leg: stars and jumps. 339 systems within 10 pc (Reyle and others 2021): a Poisson mean nearest neighbour 0.554 n^-1/3.
const n = 339 / (4 / 3 * PI * 1000), nn = 0.554 * n ** (-1 / 3) * 3.2616;
console.log(`\n--- the leg ---\nneighbouring star systems near the Sun are about ${f1(nn)} light-years apart on average (derived); at the starting jump reach of 1 light-year a leg is about ${Math.ceil(nn)} jumps`);
// The jump's charge: c kWh per tonne per light-year, a data row. For a 10-ring train (train.js: bare rings, the discs with their closures, 120 m collars):
const TRAIN_T = 9.49e9;
for (const [days, gw] of [[7, 20], [3, 50], [1, 100]]) { const c = gw * 1e6 * days * 24 / (TRAIN_T * 1);
  console.log(`a 1 light-year jump charged in ${days} days at ${gw} GW: c = ${f3(c)} kWh a tonne a light-year; a 10 t drone hold jumping 3 AU then costs ${f3(c * 10 * 3 / 63241 * 1000)} Wh`); }
// a week's charge at 20 GW dumped into the discs' water, which they keep with bare rings
{ const E = 20e9 * 7 * 86400, waterKg = 2 * 1.92e12; console.log(`an aborted charge of ${f1(E / 3.6e15)} TWh dumped into both discs' water warms it ${f1(E / (waterKg * 4186))} K`); }

// Combat as a sink: the shares of output that arms take on Earth.
console.log(`\n--- combat ---\nthe world spent 2.5% of its GDP on arms in 2024 (SIPRI); the United States 35.8% at the peak of World War II, 1945 (CRS RS22926)`);
for (const share of [0.025, 0.10, 0.358]) console.log(`at ${f1(share * 100)}% of the fleet's output, a leg of 365 days building ring D would stretch to ${f0(365 / (1 - share))} days, or the yard must grow ${f2(1 / (1 - share))} times`);
// a ring's material is bulk; combat's is refined. Value per tonne is the measure, not mass.
console.log(`by mass a ring dwarfs combat: ring D is ${f0(D.mt * 1e6)} t; a million one-tonne missiles a leg would be ${f3(1e6 / (D.mt * 1e6) * 100)}% of it`);
