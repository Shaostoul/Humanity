// The largest ring, and which hull (2026-12-18, corrected the same day after an independent check): how
// far the standard ring's radius could go, which materials can hold its hull under a load that never lets
// up, and what a bigger ring costs. node max-radius.js
//
// The operator asked "What's the maximum radius ring we can build?" (relayed by the orchestrator).
// A spinning wall at 1 g pulls on itself with stress rho g R, so a wall that holds only itself (and
// nothing else) is possible out to R_max = s_w / (rho g), with s_w the working stress. Below R_max the wall
// with a load q is t = q R / (s_w - rho g R) (the drum-limits finding).
//
// Working stresses: gen_rules.ron's (NASA-STD-5001B's factors as the hull-materials scan applies them,
// composites at ultimate / 2.0). A spinning hull's load never lets up, so a fibre composite must also stay
// under its stress-rupture (creep-rupture) limit for the ring's life. The limits used, as fractions of the
// composite's strength:
//   - carbon 0.55: ACI 440.1R, "a design creep rupture stress limit of 55% of the design tensile strength
//     for CFRP bars" (as quoted by Phoeuk and others, Materials 2025). Half the strength is under it.
//   - glass 0.20: ACI 440.1R-15's creep knock-down for GFRP (FDOT's 2018 workshop slides).
//   - aramid 0.30: ACI 440.1R's limit for AFRP as a search summary of the 2003 edition gives it; the table
//     itself was not read (judgement until it is).
//   - basalt 0.13 to 0.18: Banibayat and Patnaik (2015), basalt FRP bars, "approximately 18% for 50 year
//     service life", and "one million hour creep coefficient was estimated to be 13%" (114 years). Bars
//     tested for concrete; a dry hull may do better, but no such data were found.
// Metals' working stresses stand (no creep at room temperature for these steels at these stresses); the
// maraging grades crack under stress in humid air (E F6), a separate warning.
//
// The rings are BARE since 2026-12-19 (master plan question 31): the hull carries the floor and the roof,
// not a water shield, so its load is about 42 kPa, not 140. RING_SHIELD_T = 10 gives the first version.
const g = 9.80665, PI = Math.PI;
const f0 = x => Math.round(x).toLocaleString('en-US'), f1 = x => x.toFixed(1), f2 = x => x.toFixed(2);
// name, working (MPa, gen_rules), density (kg/m3), the composite's strength (MPa, or 0 for metals),
// [low, high] stress-rupture fraction (or null), energy a kg of the hull material (kWh) [low, high], nitrogen share, source
const C_KWH = 0.692 * (148 + 70.7) + 0.308 * 40;   // build-pace.js: fibre 69.2% by mass with its precursor, resin 30.8%
const MATS = [
  ['aluminium 2219-T87', 213, 2840, 0, null, null, 0, 'gen_rules.ron, E F10'],
  ['S690QL steel', 355, 7850, 0, null, [2.0, 2.0], 0, 'gen_rules.ron, F-structure F2; energy a judgement'],
  ['Ti-6Al-4V', 448, 4470, 0, null, [17, 33], 0, 'gen_rules.ron, E F9; FFC titanium 17 to 33 kWh/kg, E F27'],
  ['maraging T-250', 952, 8027, 0, null, [2.0, 2.0], 0, 'gen_rules.ron, E F4; energy a judgement, as steel'],
  ['basalt fibre composite', 655, 2060, 1310, [0.13, 0.18], [0.766 * 4 + 0.234 * 40, 0.766 * 5 + 0.234 * 40], 0, 'gen_rules.ron, E F30; fibre 4 to 5 kWh/kg a judgement'],
  ['aramid fibre composite', 828, 1344, 1656, [0.30, 0.30], [0.643 * 69 + 0.357 * 40, 0.643 * 97 + 0.357 * 40], 0.643 * 0.118, 'gen_rules.ron, drum-limits F4; fibre 69 to 97 kWh/kg a judgement'],
  ['carbon T700S composite', 1275, 1560, 2550, [0.55, 0.55], [C_KWH, C_KWH], 0, 'gen_rules.ron, drum-limits F5; build-pace.js'],
  // Stronger carbon, in production since 2014 (T1100G) and announced 2023 (T1200). T1100G's composite
  // strength is Toray's own, 3,460 MPa at 60% fibre; T1200's fibre is 8.0 GPa and no composite figure is
  // published, so it takes T1100G's composite-to-fibre ratio, 3,460 / 7,000 (derived). Density: 60% fibre
  // at 1.79 g/cm3 and 40% epoxy at about 1.2 (judgement), as T700S's 1,560 works out. Energy a kg: as
  // T700S (judgement: T1100G's own energy was not found).
  ['carbon T1100G composite', 3460 / 2, 1554, 3460, [0.55, 0.55], [C_KWH, C_KWH], 0, 'Toray T1100G data sheet, 3,460 MPa at 60% fibre'],
  ['carbon T1200 composite (estimate)', 8000 * 3460 / 7000 / 2, 1554, 8000 * 3460 / 7000, [0.55, 0.55], null, 0, 'Toray 2023, fibre 8.0 GPa; composite derived'],
  // Carbon nanotube fibre: 8.2 GPa quasi-static, the best this scan found (Zhang and others, Science 2024).
  // As a composite it is a what-if: the same ratio, at 1,300 kg/m3 (judgement; no density was read).
  ['nanotube fibre composite (what-if)', 8200 * 3460 / 7000 / 2, 1300, 8200 * 3460 / 7000, null, null, 0, 'Zhang and others 2024, fibre 8.2 GPa; composite a what-if'],
];
// the working stress for a load that never lets up: the lower of gen_rules' and the stress-rupture limit
const perm = (m, which = 0) => m[4] ? Math.min(m[1], m[4][which] * m[3]) : m[1];
const byName = n => MATS.find(m => m[0] === n);

console.log('--- 1. the widest ring a wall can make at 1 g, holding only itself ---');
for (const m of MATS) { const [n, s, rho] = m, p0 = perm(m, 0), p1 = perm(m, 1);
  const permTxt = m[4] ? (p0 === p1 ? `${f0(p0)} MPa under a permanent load, ${f1(p0 * 1e6 / (rho * g) / 1000)} km` : `${f0(p0)} to ${f0(p1)} MPa under a permanent load, ${f1(p0 * 1e6 / (rho * g) / 1000)} to ${f1(p1 * 1e6 / (rho * g) / 1000)} km`) : 'the same under a permanent load';
  console.log(`${n}: working ${f0(s)} MPa, ${f0(rho)} kg/m3 -> ${f1(s * 1e6 / (rho * g) / 1000)} km; ${permTxt} (${m[7]})`); }

// The practical ceiling: where the hull weighs as much as everything it carries (the floor and the roof,
// and any shield), so it doubles the ring's shell. With load q and carried mass mc a square metre:
// m = q R / (s_w/rho - g R) = mc  ->  R = (s_w/rho) / (g + q/mc). With no air on the hull (the band) q/mc is g,
// so the ceiling is half the radius a wall holding only itself could reach. (Corrected 2026-12-19: a band's
// hull does carry the air, its weight and its push through the roof's ties, 101.3 x 68 / R, as glass-roof.js
// case 10 and the generator count it. material-rings.js keeps the ceiling at half the rope, where the hull
// weighs as much as its whole load, and counts the air; master plan 1.14's Checked line.)
const RING_SHIELD_T = 0;                                 // t/m2 on the ring's hull: bare since 2026-12-19
const MC_BAND = (3.974 + RING_SHIELD_T + 0.3) * 1000, MC_DRUM = (3.974 + RING_SHIELD_T) * 1000;   // kg/m2 carried
const Q_BAND = MC_BAND * g;                             // the train's band: floor, roof; the air through the roof's ties
const Q_DRUM = MC_DRUM * g + 101325;                    // a drum: floor and the air on the hull (3.20.3's load)
console.log(`\n--- 2. the practical ceiling: the hull as heavy as what it carries, under a permanent load (band ${f1(Q_BAND / 1000)} kPa, drum ${f1(Q_DRUM / 1000)} kPa) ---`);
for (const m of MATS.slice(4)) { const ceil = (q, w) => (perm(m, w) * 1e6 / m[2]) / (g + q / (q === Q_BAND ? MC_BAND : MC_DRUM)) / 1000;
  const band = m[4] && m[4][0] !== m[4][1] ? `${f1(ceil(Q_BAND, 0))} to ${f1(ceil(Q_BAND, 1))}` : f1(ceil(Q_BAND, 0));
  const drum = m[4] && m[4][0] !== m[4][1] ? `${f1(ceil(Q_DRUM, 0))} to ${f1(ceil(Q_DRUM, 1))}` : f1(ceil(Q_DRUM, 0));
  console.log(`${m[0]}: band ${band} km, drum ${drum} km`); }

// 3. The hull materials at the standard ring: R 7,765 m, hull 20 m under the floor, 1,878 m wide, band load.
const R0 = 7765, W = 1878, STACK = 20, Rh0 = R0 + STACK, HULL_A = 2 * PI * Rh0 * W;
function hull(mat, Rh, w = 0) { const m = byName(mat), s = perm(m, w) * 1e6, left = s - m[2] * g * Rh; return left <= 0 ? null : Q_BAND * Rh / left * m[2] / 1000; } // t/m2
console.log(`\n--- 3. the hull of the standard ring (7,765 m; ${f1(HULL_A / 1e6)} km2 of hull), under a permanent load ---`);
for (const mat of ['carbon T1100G composite', 'carbon T700S composite', 'aramid fibre composite', 'basalt fibre composite', 'maraging T-250', 'Ti-6Al-4V', 'S690QL steel']) {
  const m = byName(mat), ws = m[4] && m[4][0] !== m[4][1] ? [0, 1] : [0];
  const rows = ws.map(w => { const t = hull(mat, Rh0, w); if (t === null) return 'cannot hold itself';
    const Mt = t * HULL_A / 1e6, e = m[5] ? `, ${f0(Mt * m[5][0])}${m[5][1] !== m[5][0] ? ' to ' + f0(Mt * m[5][1]) : ''} TWh` : '';
    const nit = m[6] ? `, ${f0(Mt * m[6])} Mt of nitrogen in the fibre itself` : '';
    return `${f2(t)} t/m2, ${f0(Mt)} Mt${e}${nit}`; });
  console.log(`${mat} at ${ws.map(w => f0(perm(m, w))).join(' / ')} MPa: ${rows.join('; at the higher limit ')}`); }
console.log(`for scale: the rest of the bare ring D (floor, roof, air) is about 402 Mt; its carbon fibre's precursor passes about 15 Mt of nitrogen (build-pace.js)`);
console.log(`maraging's molybdenum: E F24 gives about 4,200 t of asteroid metal a tonne of T-250, so its hull would need about ${f0(hull('maraging T-250', Rh0) * HULL_A * 4200 / 1e9)} Gt of asteroid metal a ring for the molybdenum alone`);

// The Bishop ring: 1,000 km in radius (Bishop 1997, as Wikipedia describes it, not opened). Holding only
// itself at 1 g it needs a working specific strength of g R.
const need = g * 1e6;
console.log(`\n--- 4. a Bishop ring, 1,000 km ---\nholding only itself it needs ${f1(need / 1e6)} MJ/kg of working specific strength (${f1(need * 2 / 1e6)} at failure, at the factor of 2); T700S composite works at ${f2(1275e6 / 1560 / 1e6)}, ${f1(need / (1275e6 / 1560))} times short; T1100G composite ${f2(1730e6 / 1554 / 1e6)}, ${f1(need / (1730e6 / 1554))} times short`);
console.log(`even the nanotube fibre itself (8.2 GPa at an assumed 1,300 kg/m3) breaks at ${f1(8.2e9 / 1300 / 1e6)} MJ/kg, short of the ${f1(need * 2 / 1e6)} a factor of 2 asks`);

// 5. Rings of the standard width (1,878 m, 39 row pairs) at larger radii: mass, energy, and what people meet.
// Energy as build-pace.js (fibre by mass, with its precursor). Shown as multiples of ring D's energy, not
// as years at some yard: a yard's size is a choice, so years at "ring D's yard" would only restate the ratio.
const FLOOR_T = 3.974, ROOF_T = 0.3, AIR_T = 0.0836, CROWN = 66, END_SHIELD_T = 10;   // the rings bare; the discs keep 10 t/m2
const homes = (R, L) => Math.floor(Math.floor(2 * PI * R / 142) * 4 * Math.floor((L - 6) / 48) * 2 * 0.94);   // colony-any-size.js's grid
const KWH = { water: 0.2, soil: 0.05, steel: 2.0, glass: 2.0, oxygen: 6.0 };   // build-pace.js
function ring(R, mat, L = W) {
  const m = byName(mat), Rh = R + STACK, hull_m2 = hull(mat, Rh);
  if (hull_m2 === null) return null;
  const floor = 2 * PI * R * L, hullA = 2 * PI * Rh * L, walls = 2 * 2 * PI * Rh * (CROWN + STACK);
  const ms = { floor: FLOOR_T * floor, shield: RING_SHIELD_T * hullA, hull: hull_m2 * hullA, roof: ROOF_T * (floor + walls), air: AIR_T * floor };
  const kwh = ms.shield * KWH.water + 2.6 * floor * KWH.soil + 1.374 * floor * KWH.steel + ms.hull * m[5][0] + ms.roof * KWH.glass + 0.23 * ms.air * KWH.oxygen; // t * kWh/kg -> MWh
  const E = kwh / 1e6;   // TWh
  const tot = Object.values(ms).reduce((a, b) => a + b, 0), h = homes(R, L), disc = END_SHIELD_T * PI * (R - CROWN - 49) ** 2;
  return { R, h, hull_m2, tot, E, perHome: E * 1000 / h, turn: 2 * PI * Math.sqrt(R / g), rim: Math.sqrt(g * R), lift: R / 10 / 60, disc };
}
const D = ring(7765, 'carbon T700S composite');
console.log(`\n--- 5. a ring 1,878 m wide at larger radii, band loads (ring D: ${f0(D.E)} TWh) ---`);
for (const mat of ['carbon T700S composite', 'carbon T1100G composite']) {
  console.log(mat + ':');
  for (const R of [2465, 7765, 15000, 25000, 40000, 60000]) { const r = ring(R, mat); if (!r) { console.log(`  ${R / 1000} km: cannot hold itself`); continue; }
    console.log(`  ${f1(R / 1000)} km: ${f0(r.h)} homes; hull ${f2(r.hull_m2)} t/m2; ${f2(r.tot / 1e9)} Gt; ${f0(r.E)} TWh (${f0(r.perHome)} GWh a home), ${f1(r.E / D.E)} times ring D's energy; ` +
      `a turn in ${f1(r.turn / 60)} min, rim ${f0(r.rim)} m/s, a 10 m/s lift to the axis ${f0(r.lift)} min; each disc ${f1(r.disc / 1e9)} Gt of water`); }
}
// 6. The same energy as ring D at a bigger radius means a narrower ring: the width, and the homes on the grid.
console.log(`\n--- 6. a ring that costs ring D's energy (${f0(D.E)} TWh): how wide, and how many homes on the grid ---`);
for (const mat of ['carbon T700S composite', 'carbon T1100G composite']) for (const R of [7765, 15000, 25000]) {
  // the energy is linear in the width but for the edge walls' roof glass; solve by search
  let lo = 6, hi = 20000; for (let i = 0; i < 60; i++) { const mid = (lo + hi) / 2; (ring(R, mat, mid).E > D.E ? hi = mid : lo = mid); }
  const L = lo, rp = Math.floor((L - 6) / 48);
  console.log(`${mat}, ${f1(R / 1000)} km: ${f0(L)} m wide, ${rp} row pairs, ${f0(homes(R, L))} homes (scaled linearly it would read ${f0(ring(R, mat).h * L / W)})`); }
