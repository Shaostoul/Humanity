// Build pace (2026-12-18): what one standard ring takes, the throughput "one ring a leg" implies, how
// long a leg is, and the jump's charge. node build-pace.js
//
// Rings from standard-ring.js: D (recommended, 7,765 x 1,878 m, 100,595 homes) and C (7,765 x 9,318 m,
// today's 1,000,000 module ring), B (2,465 x 2,958 m, carbon) and A (1 km, steel) for comparison.
// Floor contents 3.974 t/m2 are 17.5 cm of steel deck plate (1.374 t) and 2.6 t of soil, homes and the
// rest (the sizes research, section 6). Energy figures: each marked with its source or as a judgement.
const PI = Math.PI;
const f0 = x => Math.round(x).toLocaleString('en-US'), f1 = x => x.toFixed(1), f2 = x => x.toFixed(2), f3 = x => x.toPrecision(3);
const KWH = { // kWh per kg
  water_ice: 0.2,    // derived: ice warmed from about 100 K (about 0.3 MJ/kg), melted (0.334 MJ/kg), warmed to 20 C (0.084): 0.72 MJ/kg
  water_clay: 2.9,   // B, F6: 2.0 to 3.8 kWh of heat a kg of water from clay-bearing rock at 600 C (the mid value)
  steel: 2.0,        // judgement: B gives only the carbonyl reaction's heat, 0.87 kWh/kg of iron; the plant, rolling and forming more
  soil: 0.05,        // judgement: crushing and mixing rock with compost
  fibre: 148,        // E, F29: carbon fibre made on site
  resin: 40,         // B, F24 and F25: methanol 10.4 kWh/kg then olefins 30 to 33 (plastics from CO2 and water)
  glass: 2.0,        // judgement: melting silicate rock to glass
  oxygen: 6.0,       // judgement: water electrolysis, about 50 kWh a kg of hydrogen, 8 kg of oxygen with each
};
// masses in Mt from standard-ring.js (floor, shield, hull, roof, air) and the floor area in km2
const RINGS = {
  D: { name: 'D, 7,765 x 1,878 m (recommended)', homes: 100595, floor: 91.6, shield: 919, hull: 135, hullMat: 'carbon', roof: 30, air: 8 },
  C: { name: 'C, 7,765 x 9,318 m (the built 1,000,000 ring)', homes: 500395, floor: 454.6, shield: 4558, hull: 670, hullMat: 'carbon', roof: 139, air: 38 },
  B: { name: 'B, 2,465 x 2,958 m, carbon', homes: 50000, floor: 45.8, shield: 462, hull: 20, hullMat: 'carbon', roof: 15, air: 4 },
  A: { name: 'A, 1,000 x 1,200 m, S690QL steel', homes: 7941, floor: 7.5, shield: 77, hull: 31, hullMat: 'steel', roof: 3, air: 1 },
};
const STEEL_DECK = 1.374, SOIL = 2.6;
function bill(r, water = 'water_ice') {
  const parts = [
    ['shield water', r.shield, KWH[water]],
    ['soil, homes and the rest', SOIL * r.floor, KWH.soil],
    ['steel deck plate', STEEL_DECK * r.floor, KWH.steel],
    r.hullMat === 'carbon' ? ['hull fibre (60%)', 0.6 * r.hull, KWH.fibre] : ['hull steel', r.hull, KWH.steel],
    r.hullMat === 'carbon' ? ['hull resin (40%)', 0.4 * r.hull, KWH.resin] : null,
    ['roof and edge walls (glass, ribs)', r.roof, KWH.glass],
    ['air: oxygen (the nitrogen is question 22)', 0.23 * r.air, KWH.oxygen],
  ].filter(Boolean);
  const mt = parts.reduce((a, p) => a + p[1], 0), twh = parts.reduce((a, p) => a + p[1] * 1e9 * p[2] / 1e9, 0); // Mt * 1e9 kg * kWh/kg -> kWh; /1e9 -> TWh
  return { parts, mt, twh };
}
for (const k of ['D', 'C', 'B', 'A']) {
  const r = RINGS[k], b = bill(r);
  console.log(`\n${r.name}: ${f0(b.mt)} Mt, ${f0(b.twh)} TWh (${f1(b.twh * 1000 / r.homes)} GWh a home)`);
  for (const [n, m, e] of b.parts) console.log(`  ${n}: ${f0(m)} Mt at ${e} kWh/kg = ${f0(m * e)} TWh (${f1(m * e / b.twh * 100)}%)`);
  if (k === 'D') { const c = bill(r, 'water_clay'); console.log(`  with the water from clay-bearing rock instead of ice: ${f0(c.twh)} TWh`); }
}

// Throughput for "one ring a leg", for ring D, against Earth.
const STEEL_2024 = 1882.6e6 / 365.25, EXTRACT_2020 = 100e9 / 365.25;  // t a day: worldsteel 2024; UNEP GRO 2024 (about 100 Gt in 2020)
const D = bill(RINGS.D);
console.log(`\n--- one ring D a leg (${f0(D.mt)} Mt, ${f0(D.twh)} TWh) ---`);
for (const days of [90, 365, 1826, 3652]) {
  const tpd = D.mt * 1e6 / days, P = D.twh * 1e12 / (days * 24);   // W
  const coll = P / (1361 * 0.25);    // m2 of collector at 1 AU if a quarter of the sunlight becomes useful work (judgement)
  console.log(`${days} days: ${f1(tpd / 1e6)} Mt a day (${f1(tpd / STEEL_2024)} times the world's steel, ${f1(tpd / EXTRACT_2020 * 100)}% of all it extracts); ` +
    `${f2(P / 1e12)} TW on average (${f0(P / 1e9 / (8.766 / 8.766))} reactors of 1 GW), ${f0(coll / 1e6)} km2 of collector at 1 AU (${f1(Math.sqrt(coll / PI) / 1000)} km radius)`);
}
// what each home's share is in Earth terms: the built stock a person and the extraction a person
console.log(`a home of ring D is ${f0(D.mt * 1e6 / RINGS.D.homes)} t of material; the industrial countries keep 335 t of built stock a person (B, F28), and the world extracts about ${f1(100e9 / 8.0e9)} t a person a year (UNEP, about 8 billion people)`);

// The leg: stars and jumps. 339 systems within 10 pc (Reyle and others 2021): a Poisson mean nearest neighbour 0.554 n^-1/3.
const n = 339 / (4 / 3 * PI * 1000), nn = 0.554 * n ** (-1 / 3) * 3.2616;
console.log(`\n--- the leg ---\nneighbouring star systems near the Sun are about ${f1(nn)} light-years apart on average (derived); at the starting jump reach of 1 light-year a leg is about ${Math.ceil(nn)} jumps`);
// The jump's charge: c kWh per tonne per light-year, a data row. For a 10-ring train (19.4 Gt, train.js):
const TRAIN_T = 19.4e9;
for (const [days, gw] of [[7, 20], [3, 50], [1, 100]]) { const c = gw * 1e6 * days * 24 / (TRAIN_T * 1);
  console.log(`a 1 light-year jump charged in ${days} days at ${gw} GW: c = ${f3(c)} kWh a tonne a light-year; a 10 t drone hold jumping 3 AU then costs ${f3(c * 10 * 3 / 63241 * 1000)} Wh`); }
{ const E = 20e9 * 7 * 86400, waterKg = 2 * 1.84e12; console.log(`an aborted charge of ${f0(E / 3.6e15)} TWh dumped into both discs' water warms it ${f1(E / (waterKg * 4186))} K`); }

// Combat as a sink: the shares of output that arms take on Earth.
console.log(`\n--- combat ---\nthe world spent 2.5% of its GDP on arms in 2024 (SIPRI); the United States 35.8% at the peak of World War II, 1945 (CRS RS22926)`);
for (const share of [0.025, 0.10, 0.358]) console.log(`at ${f1(share * 100)}% of the fleet's output, a leg of 365 days building ring D would stretch to ${f0(365 / (1 - share))} days, or the yard must grow ${f1(1 / (1 - share))} times`);
// a ring's material is bulk; combat's is refined. Value per tonne is the measure, not mass.
console.log(`by mass a ring dwarfs combat: ring D is ${f0(D.mt * 1e6)} t; a million one-tonne missiles a leg would be ${f3(1e6 / (D.mt * 1e6) * 100)}% of it`);
