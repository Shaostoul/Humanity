// Food by sunlight inside the ring (2026-12-18): the collector, the beam down the axis, the sunline,
// the heat, and what changes with the star. node sunlight.js
//
// The ring is standard-ring.js's D (R 7,765 m, W 1,878 m, floor 91.6 km2, hull 91.9 km2). Crops need
// 28 mol of photons (400-700 nm) per m2 a day (decided 2026-11-07, master plan 3.18.1); a lawn 10.3 to
// 11.8, pasture 16 to 20 (3.18.1's table).
const PI = Math.PI, h = 6.62607015e-34, c = 2.99792458e8, kB = 1.380649e-23, NA = 6.02214076e23, SB = 5.670374e-8;
const S1AU = 1361;                         // W/m2 at 1 AU (Kopp and Lean 2011)
const R = 7765, W = 1878, Rh = R + 20, FLOOR = 2 * PI * R * W, HULL = 2 * PI * Rh * W, HOMES = 100595, N = 10;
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
//    staggered (the rings' days spread round the clock): sized for the daily mean.
function collector(dli, au, staggered) { const sunUmol = PAR_UMOL / au / au;
  const need = staggered ? dli * 1e6 / 86400 : dli * 1e6 / (16 * 3600); return FLOOR * need / (sunUmol * eta); }
console.log('\n--- 3. collector for one ring, whole floor lit, at a Sun-like star ---');
for (const dli of [28, 15]) for (const au of [1, 1.52, 2.5, 5.2]) {
  const a = collector(dli, au, false), b = collector(dli, au, true);
  console.log(`${dli} mol at ${au} AU: ${f1(a / 1e6)} km2 shared day (${f2(a / FLOOR)} of the floor; ${f1(Math.sqrt(a * N / PI) / 1000)} km radius for ${N} rings), ${f1(b / 1e6)} km2 staggered`);
}
const ppfd = dli => dli * 1e6 / (16 * 3600);
console.log(`a 16 h day at 28 mol is ${f0(ppfd(28))} umol/m2/s, at 15 mol ${f0(ppfd(15))}; full summer sun on Earth is about 2,000`);

// 4. Heat: all the light ends as heat in the ring. The hull's outer skin is its radiator.
console.log('\n--- 4. heat in one ring, and the hull skin that sheds it ---');
const Wm2 = dli => dli / sun.umolPerJ * 1e6 / 86400;     // daily mean W/m2 of PAR
for (const [lab, q] of [['sunlit 28 mol, homes at 1.0 kW average', Wm2(28) * FLOOR + HOMES * 1000], ['sunlit 15 mol', Wm2(15) * FLOOR + HOMES * 1000],
  ['lamps, whole floor 28 mol at 2.8 umol/J', 28 / 2.8 * 1e6 / 86400 * FLOOR + HOMES * 1000],
  ['lamps, gardens only (19% of floor) 28 mol, daylight elsewhere (2.5 W/m2 of LED, 3.18.1)', (0.19 * 28 / 2.8 * 1e6 / 86400 + 0.81 * 2.5) * FLOOR + HOMES * 1000],
  ['every home all-on, 21.9 kW (minimum-home rung 2), sunlit 28 mol', Wm2(28) * FLOOR + HOMES * 21900]]) {
  const T85 = (q / (HULL * 0.85 * SB)) ** 0.25, e280 = q / (HULL * SB * 280 ** 4);
  console.log(`${lab}: ${f2(q / 1e9)} GW (${f0(q / FLOOR)} W/m2 of floor); the skin at emissivity 0.85 settles at ${f0(T85)} K; to hold it at 280 K, emissivity ${f2(e280)}`);
}
console.log(`the old rule, 6.2 m2 of fin a kW (3.18.4): ${f0(Wm2(28) * FLOOR / 1000 * 6.2 / 1e6)} km2 of fins for the 28 mol case; the hull's own skin is ${f1(HULL / 1e6)} km2`);
// The heat must cross the 10 m water shield outside the hull. Heated from the floor side, which is 'up' in
// the spin's gravity, still water is stably layered and only conducts (0.6 W/m K): so it is pumped.
{ const q = Wm2(28), P = q * FLOOR; console.log(`across 10 m of still water ${f0(q)} W/m2 needs ${f0(q * 10 / 0.6)} K of difference by conduction alone; pumping the shield water (or a coolant loop through it) with a 10 K rise moves ${f0(P / (4186 * 10) / 1000)} t of water a second a ring`); }
// lamps' electricity for the same crop light, and the reactor heat behind it
{ const el = 28 / 2.8 * 1e6 / 86400 * FLOOR; console.log(`lamps for 28 mol on the whole floor: ${f2(el / 1e9)} GW of electricity a ring, about ${f2(el * 3 / 1e9)} GW at the reactors; ${f2(el * N / 1e9)} GW for ${N} rings`); }

// 5. The beam: etendue sets how narrow it can be (the Sun's half-angle 4.65 mrad at 1 AU).
console.log('\n--- 5. the beam down the axis, 10 rings at 28 mol, 1 AU, shared day ---');
{ const Ac = collector(28, 1, false) * N, Rcol = Math.sqrt(Ac / PI), th = 4.65e-3, Lt = 20000, spine = 150;
  for (const grow of [0.25, 0.5]) { const rb = Math.sqrt(Rcol * th * Lt / grow), area = PI * (rb * rb - spine * spine), P = FLOOR * N * Wm2(28) * 1.5 / (0.85 * 0.75);
    console.log(`collector ${f0(Ac / 1e6)} km2 (radius ${f1(Rcol / 1000)} km); beam growing ${grow * 100}% over ${Lt / 1000} km: radius ${f0(rb)} m, carrying ${f0(P / 1e9)} GW of light at ${f1(P / area / S1AU)} suns`); } }

// 6. What the sunline looks like: a diffusing cylinder of radius a on the axis lights the floor E (W/m2 PAR)
//    with luminance L = E R / (pi a). 1 W/m2 of sunlight's PAR is about 4.57 umol, and 1 umol/m2/s of
//    sunlight about 54 lux (Thimijan and Heins 1983), so about 247 lm a watt.
console.log('\n--- 6. the sunline\'s brightness ---');
{ const E = ppfd(28) / sun.umolPerJ; const sunL = PAR_W / (PI * (4.65e-3) ** 2);
  for (const a of [150, 300, 600]) { const L = E * R / (PI * a);
    console.log(`a ${a * 2} m wide diffusing line (${f1(2 * a / R * 180 / PI)} deg across from the floor): ${f0(L)} W/m2/sr of PAR, about ${f0(L * 247)} cd/m2; the Sun's disc is ${f0(sunL / L)} times brighter`); } }

// 7. The classic schemes put on this ring (derived from each scheme's own rule).
console.log('\n--- 7. the classic schemes on one ring ---');
console.log(`Stanford torus (SP-413): windows a third of the surface behind mirrored chevrons; on a band that is the roof, so the roof passes light but no view; farms got 1,000 W/m2, homes 200`);
console.log(`O'Neill cylinder (1974): window strips between the land strips, planar mirrors spinning with the ring; half the band's floor as windows loses ${f0(HOMES / 2)} homes a ring, and each window needs its own shield`);
console.log(`Bernal sphere / Island One: farms in thin rings outside the shielded sphere; in the train, farm rings beside home rings, each ring's light set apart`);
{ const el = 28 / 2.8 * 1e6 / 86400 * FLOOR; console.log(`lamps only: ${f2(el / 1e9)} GW a ring for crop light everywhere; between the stars the only choice`); }
