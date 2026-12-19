// Food by sunlight inside the ring (2026-12-18, corrected the same day after an independent check): the
// collector, the beam down the axis, the sunline, the heat, where lamps take over, and what changes with
// the star. node sunlight.js
//
// The ring is standard-ring.js's D (R 7,765 m, W 1,878 m, floor 91.6 km2, hull 91.9 km2). Crops need
// 28 mol of photons (400-700 nm) per m2 a day (decided 2026-11-07, master plan 3.18.1); a lawn 10.3 to
// 11.8, pasture 16 to 20 (3.18.1's table).
//
// Corrections of 2026-12-18 (after the check): the heat now counts the light the roof and the extractors
// lose inside the ring; the beam is sized to pass the bow disc's labyrinth; the sunline is AIMED at its own
// ring's floor (a Lambertian line, the first version, spills most of its light onto other rings and out of
// the ends: section 6); and where lamps beat a collector is computed, not judged (section 7).
const PI = Math.PI, h = 6.62607015e-34, c = 2.99792458e8, kB = 1.380649e-23, NA = 6.02214076e23, SB = 5.670374e-8;
const S1AU = 1361;                         // W/m2 at 1 AU (Kopp and Lean 2011)
const R = 7765, W = 1878, G = 80, Rh = R + 20, FLOOR = 2 * PI * R * W, HULL = 2 * PI * Rh * W, HOMES = 100595, N = 10;
const f0 = x => Math.round(x).toLocaleString('en-US'), f1 = x => x.toFixed(1), f2 = x => x.toFixed(2), f3 = x => x.toPrecision(3);

// 1. A star as a blackbody (derived): the share of its light in 400-700 nm, and photons per joule there.
function planck(lam, T) { return 2 * h * c * c / lam ** 5 / (Math.exp(h * c / (lam * kB * T)) - 1); }
function par(T) { let e = 0, p = 0; const n = 3000;
  for (let i = 0; i < n; i++) { const lam = (400 + (i + 0.5) * 300 / n) * 1e-9, b = planck(lam, T) * 300e-9 / n; e += b; p += b * lam / (h * c); }
  const tot = SB * T ** 4 / PI; return { frac: e / tot, umolPerJ: p / e / NA * 1e6 }; }
console.log('--- 1. the star\'s light, as a blackbody at the flux Earth gets (1361 W/m2) ---');
for (const [n, T] of [['M dwarf', 3200], ['K star', 4400], ['the Sun', 5772], ['F star', 6500]]) {
  const p = par(T), umol = S1AU * p.frac * p.umolPerJ;
  console.log(`${n} ${T} K: ${f1(p.frac * 100)}% of its energy in 400-700 nm, ${f2(p.umolPerJ)} umol/J there; ${f0(umol)} umol/m2/s, ${f0(umol * 86400 / 1e6)} mol/m2 a day of unbroken light`);
}
const sun = par(5772), PAR_W = S1AU * sun.frac, PAR_UMOL = PAR_W * sun.umolPerJ;   // at 1 AU

// 2. The light's path and its losses (each a judgement unless named).
const chain = [['collector mirror, aluminised film, aged', 0.90], ['cold mirror: 400-700 nm on, infrared off to space or cells', 0.95],
  ['the labyrinth at the bow disc\'s centre, 3 dielectric reflections at 0.98', 0.98 ** 3], ['relay mirrors down the axis', 0.97],
  ['the sunline\'s extractors and diffusers', 0.85], ['the roof, four panes straight on (band-roof research)', 0.75]];
const eta = chain.reduce((a, [, x]) => a * x, 1);
console.log(`\n--- 2. collector to crop: ${chain.map(([n, x]) => `${n} ${x.toFixed(3)}`).join('; ')}; in all ${f2(eta)} (Nakamura and others measured 0.405 for a fibre system, 2002) ---`);

// 3. Collector area: whole floor lit to a DLI over a 16 h day. Shared day: sized for the day's rate;
//    staggered (the rings' days spread round the clock, each ring's extractors turning out of the beam in
//    its night so the light passes on): sized for the daily mean.
function collector(dli, au, staggered) { const sunUmol = PAR_UMOL / au / au;
  const need = staggered ? dli * 1e6 / 86400 : dli * 1e6 / (16 * 3600); return FLOOR * need / (sunUmol * eta); }
console.log('\n--- 3. collector for one ring, whole floor lit, at a Sun-like star ---');
for (const dli of [28, 15]) for (const au of [1, 1.52, 2.5, 5.2]) {
  const a = collector(dli, au, false), b = collector(dli, au, true);
  console.log(`${dli} mol at ${au} AU: ${f1(a / 1e6)} km2 shared day (${f2(a / FLOOR)} of the floor; ${f1(Math.sqrt(a * N / PI) / 1000)} km radius for ${N} rings), ${f1(b / 1e6)} km2 staggered`);
}
const ppfd = dli => dli * 1e6 / (16 * 3600);
console.log(`a 16 h day at 28 mol is ${f0(ppfd(28))} umol/m2/s, at 15 mol ${f0(ppfd(15))}; full summer sun on Earth is about 2,000`);

// 4. Heat: all the light that enters a ring ends as heat in it, including what the roof turns back and the
//    extractors lose (the bore is closed by water, opaque to heat, so that light and heat stay in the rings).
//    The hull's outer skin is the radiator.
console.log('\n--- 4. heat in one ring, and the hull skin that sheds it ---');
const Wm2 = dli => dli / sun.umolPerJ * 1e6 / 86400;     // daily mean W/m2 of PAR on the floor
const inRing = (dli, both) => Wm2(dli) / (both ? 0.85 * 0.75 : 0.75);   // W/m2 of floor entering the ring
for (const [lab, q] of [['sunlit 28 mol, the roof\'s loss counted, homes at 1.0 kW average', inRing(28, false) * FLOOR + HOMES * 1000],
  ['sunlit 28 mol, the roof\'s and the extractors\' losses counted', inRing(28, true) * FLOOR + HOMES * 1000],
  ['sunlit 15 mol, both losses', inRing(15, true) * FLOOR + HOMES * 1000],
  ['lamps, whole floor 28 mol at 2.8 umol/J', 28 / 2.8 * 1e6 / 86400 * FLOOR + HOMES * 1000],
  ['lamps, gardens only (19% of floor) 28 mol, daylight elsewhere (2.5 W/m2 of LED, 3.18.1)', (0.19 * 28 / 2.8 * 1e6 / 86400 + 0.81 * 2.5) * FLOOR + HOMES * 1000],
  ['every home all-on, 21.9 kW (minimum-home rung 2), sunlit 28 mol, both losses', inRing(28, true) * FLOOR + HOMES * 21900]]) {
  const T85 = (q / (HULL * 0.85 * SB)) ** 0.25, e280 = q / (HULL * SB * 280 ** 4);
  console.log(`${lab}: ${f2(q / 1e9)} GW (${f0(q / FLOOR)} W/m2 of floor); the skin at emissivity 0.85 settles at ${f0(T85)} K; to hold it at 280 K, emissivity ${f2(e280)}`);
}
console.log(`the old rule, 6.2 m2 of fin a kW (3.18.4): ${f0(inRing(28, true) * FLOOR / 1000 * 6.2 / 1e6)} km2 of fins for the 28 mol case; the hull's own skin is ${f1(HULL / 1e6)} km2`);
// Since 2026-12-19 the rings are bare (master plan question 31): no water shield stands outside the hull,
// so the heat needs no pump through 10 m of still water. A coolant loop under the floor carries it to the
// hull's skin and its fins. (The first version's shielded ring had to pump its shield: still water heated
// from the side that is 'up' in the spin's gravity is stably layered and only conducts.)
{ const q = inRing(28, true), P = q * FLOOR + HOMES * 1000; console.log(`the coolant loop under the floor, with a 10 K rise, moves ${f0(P / (4186 * 10) / 1000)} t of water a second a ring to the skin and its fins (${f0(q)} W/m2 of floor)`); }
// lamps' electricity for the same crop light, and the reactor heat behind it
const LAMP_W = 28 / 2.8 * 1e6 / 86400 * FLOOR;
console.log(`lamps for 28 mol on the whole floor: ${f2(LAMP_W / 1e9)} GW of electricity a ring (${f1(LAMP_W * 8766 / 1e12)} TWh a year), about ${f2(LAMP_W * 3 / 1e9)} GW at the reactors; ${f2(LAMP_W * N / 1e9)} GW for ${N} rings`);

// 5. The beam: etendue sets how narrow it can be (the Sun's half-angle 4.65 mrad at 1 AU). It enters the
//    train through the labyrinth in the bow disc's solid centre (1,500 m in radius, train.js), so at the bow
//    it must be narrower than that: the case where the beam may grow by half over the train's 20 km.
console.log('\n--- 5. the beam down the axis, 10 rings at 28 mol, 1 AU, shared day ---');
const BEAM = {};
{ const Ac = collector(28, 1, false) * N, Rcol = Math.sqrt(Ac / PI), th = 4.65e-3, Lt = 20000, spine = 150, Rc = 1500;
  for (const grow of [0.25, 0.5]) { const rb = Math.sqrt(Rcol * th * Lt / grow), area = PI * (rb * rb - spine * spine), P = FLOOR * N * Wm2(28) * 1.5 / (0.85 * 0.75);
    if (grow === 0.5) Object.assign(BEAM, { rb, area, suns: P / area / S1AU });
    console.log(`collector ${f0(Ac / 1e6)} km2 (radius ${f1(Rcol / 1000)} km); beam growing ${grow * 100}% over ${Lt / 1000} km: ${f0(rb)} m in radius at the bow (${rb < Rc ? 'inside' : 'wider than'} the labyrinth's ${f0(Rc)} m), ` +
      `${f0(rb * (1 + grow))} m at the stern; ${f0(P / 1e9)} GW of light at ${f1(P / area / S1AU)} suns at the bow`); }
  // The ring's spokes and lifts stand in its edge planes, from the floor to the spine, so they cross the
  // beam. The spokes only centre the ring and pass torques (it holds itself in hoop tension): carbon cables.
  // The lifts are shafts. Judgements: 8 lifts a ring edge, 6 m wide (gen_rules.ron's lift width), each
  // with a mirror knife-edge cover facing the bow, its faces 2 degrees off the beam, reflecting 97% at that
  // grazing angle.
  const T30 = 3.07e18 / (30 * 86400), cable = T30 / R / 1275e6;   // m2 of carbon for a 30-day spin-up (train.js)
  const lifts = 16 * 6 * (BEAM.rb - spine), shade = lifts / BEAM.area, half = 2 * PI / 180, faceFlux = BEAM.suns * S1AU * Math.sin(half);
  console.log(`spokes: the 30-day spin-up's torque (${f3(T30)} N m) needs ${f2(cable)} m2 of carbon cable at the rim, a ring: their shadow is negligible`);
  console.log(`lifts: 16 a ring, 6 m wide, shade ${f2(shade * 100)}% of the beam a ring (light for ring 10 crosses 9 rings' lifts: ${f0((1 - (1 - shade) ** 9) * 100)}% if absorbed); ` +
    `with knife-edge mirror covers the light glances off, turned ${f0(4)} degrees, and ${f2(shade * 0.03 * 100)}% of the beam a ring is absorbed; a cover's face takes ${f0(faceFlux)} W/m2 and absorbs ${f0(faceFlux * 0.03)}`); }

// 6. What the sunline looks like, and where its light lands. A diffusing line of radius a on the axis.
//    1 W/m2 of sunlight's PAR is about 4.57 umol, and 1 umol/m2/s of sunlight about 54 lux (Thimijan and
//    Heins 1983), so about 247 lm a watt.
console.log('\n--- 6. the sunline: where its light lands, and how bright it looks ---');
// (a) Lambertian, the first version: each point emits with the axial angle psi distributed as cos^2 psi
//     (a Lambertian cylinder), so a point at z lights the floor at z + R tan psi. Fraction of cos^2 between
//     two angles: (F(b) - F(a)) / pi with F(x) = x + sin x cos x. Integrated over each ring's span (derived).
{ const F = x => x + Math.sin(x) * Math.cos(x), frac = (z0, z1, z2) => (F(Math.atan((z2 - z0) / R)) - F(Math.atan((z1 - z0) / R))) / PI;
  const zEnd = N * W + (N - 1) * G, K = 400, land = new Array(N).fill(0); let ends = 0, gaps = 0, own = new Array(N).fill(0);
  for (let k = 0; k < N; k++) for (let i = 0; i < K; i++) { const z0 = k * (W + G) + (i + 0.5) * W / K;
    ends += (frac(z0, -1e9, 0) + frac(z0, zEnd, 1e9)) / (N * K);
    for (let j = 0; j < N; j++) { const a = j * (W + G), f = frac(z0, a, a + W); land[j] += f / K; if (j === k) own[k] += f / K; if (j < N - 1) gaps += frac(z0, a + W, a + W + G) / (N * K); } }
  console.log(`Lambertian, 10 rings: ${f1(ends * 100)}% leaves through the ends, ${f1(gaps * 100)}% falls in the gaps; light landing on each ring as a share of what one ring emits: ` +
    `${land.map(x => f0(x * 100) + '%').join(' ')}; a ring's own light on its own floor ${f0(own[0] * 100)} to ${f0(Math.max(...own) * 100)}%`); }
// (b) Aimed: each point's diffuser spreads light all round the axis but only over its own ring's floor, so
//     the line's radiance is its exitance M over the projected solid angle of that fan, 2 (F(b) - F(a)),
//     against pi for a Lambertian line. E on the floor = M a / R, so L = E R / (a Omega).
{ const F = x => x + Math.sin(x) * Math.cos(x), Om = 2 * F(Math.atan(W / 2 / R)), E = ppfd(28) / sun.umolPerJ, sunL = PAR_W / (PI * (4.65e-3) ** 2);
  console.log(`aimed: the fan's projected solid angle ${f3(Om)} sr against pi, so the line is ${f2(PI / Om)} times as bright as a Lambertian one; no light leaves the ends or falls in the gaps, and each ring's day is its own`);
  for (const a of [150, 300, 600]) { const Ll = E * R / (PI * a), La = E * R / (a * Om);
    console.log(`a ${a * 2} m wide line (${f1(2 * a / R * 180 / PI)} deg across from the floor, ${f1(2 * Math.atan(W / 2 / R) * 180 / PI)} deg along): aimed ${f0(La)} W/m2/sr of PAR, about ${f0(La * 247 / 1e3)} thousand cd/m2, the Sun's disc ${f0(sunL / La)} times brighter` +
      ` (Lambertian ${f0(Ll * 247 / 1e3)} thousand cd/m2, the Sun ${f0(sunL / Ll)} times)`); } }

// 7. Where lamps beat the collector. The collector is film, built once and furled for each jump; lamps
//    cost their electricity every day. Film at 10 to 100 g/m2 and 40 kWh/kg (judgement: a polymer made from
//    CO2, like the resin). The collector grows as d^2, but etendue does not (the star's disc shrinks as 1/d),
//    so the beam stays the same size.
console.log('\n--- 7. collector or lamps, by distance, one ring at 28 mol ---');
for (const au of [1, 5.2, 10, 30]) { const A = collector(28, au, false);
  console.log(`${au} AU: collector ${f0(A / 1e6)} km2 a ring (${f0(Math.sqrt(A * N / PI) / 1000)} km in radius for ${N}); film ${f3(A * 0.01 * 40 / 1e9)} to ${f3(A * 0.1 * 40 / 1e9)} TWh once (m2 x kg/m2 x kWh/kg), against the lamps' ${f0(LAMP_W * 8766 / 1e12)} TWh a year: the film pays for itself in ${f1(A * 0.01 * 40 * 1000 / LAMP_W / 24)} to ${f1(A * 0.1 * 40 * 1000 / LAMP_W / 24)} days of lamp electricity`); }
for (const [lab, days] of [['a 90-day stay', 90], ['a year\'s stay', 365.25]]) for (const gm2 of [10, 100]) {
  const lampE = LAMP_W * days * 24, perAu2 = collector(28, 1, false) * gm2 / 1000 * 40 * 1000;   // Wh: lamps; film Wh per AU^2
  console.log(`${lab}, film at ${gm2} g/m2: the film costs as much as the lamps at ${f0(Math.sqrt(lampE / perAu2))} AU`); }
console.log(`so on energy, sunlight wins across a star's planets for any stay of more than a few weeks (out to Jupiter) or months (the outer planets); lamps are for the jumps between stars, and the collector's size (a data row) is the practical limit`);

// 8. The classic schemes put on this ring (derived from each scheme's own rule).
console.log('\n--- 8. the classic schemes on one ring ---');
console.log(`Stanford torus (SP-413): windows a third of the surface behind mirrored chevrons; on a band that is the roof, so the roof passes light but no view; farms got 1,000 W/m2, homes 200`);
console.log(`O'Neill cylinder (1974): window strips between the land strips, planar mirrors spinning with the ring; half the band's floor as windows loses ${f0(HOMES / 2)} homes a ring, and each window needs its own shield`);
console.log(`Bernal sphere / Island One: farms in thin rings outside the shielded sphere; in the train, farm rings beside home rings, each ring's light set apart`);
console.log(`lamps only: ${f2(LAMP_W / 1e9)} GW a ring for crop light everywhere; between the stars the only choice`);
