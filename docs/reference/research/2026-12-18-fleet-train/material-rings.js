// One mothership per material (2026-12-19): a pair of rings and their two caps built of steel, of titanium,
// of carbon fibre and the rest, each ring as large and as wide as its material can reasonably make it, and
// the homes it holds as what follows. node material-rings.js
//
// The operator: "What if we design a mothership cap and ring our of the different materials. Like this one
// is steel. This one is titanium. This one is carbon fiber. Etc. Just aim for the reasonably largest they
// should be in diameter. Maybe the thickness could be variable to fit capacity numbers. That way everyone
// gets to learn the science behind it all."
// And later the same day: "I'm not concerned about hitting a specific number of homes per ring any more. I
// think the better way to measure it is, a max steel ring and the amount it can hold. A max carbon fiber.
// Etc. The various materials." (master plan question 34). So each ship here is its material's widest ring
// at its reasonably largest radius, and the homes are what it holds.
//
// THE SCIENCE, in four steps (each derived here, D):
// 1. A ring spinning at 1 g pulls on its own wall with a stress rho g R (density x gravity x radius). So a
//    wall holding nothing but itself reaches its working stress at R = s / (rho g). That is exactly the
//    length a rope of the material could hang in Earth's gravity before reaching that stress: a ring's
//    radius and a hanging rope's length are the same number.
// 2. A wall carrying a load q (here the floor and the roof) needs t = q R / (s - rho g R) (the drum-limits
//    finding). Its weight over the weight it carries is rho g R / (s - rho g R), whatever that load is, so
//    stacking more storeys thickens the hull but does not change these radii.
// 3. THE REASONABLY LARGEST: the radius where the hull weighs as much as everything it carries,
//    R = s / (2 rho g), half the rope. Past it the hull grows fast: twice the load at two thirds of the
//    rope, four times at four fifths. Every hull at its own ceiling weighs the same per square metre as
//    what it carries (4.27 t/m2 for the bare ring); the materials differ in how big that ring is and what a
//    kilogram of them takes to make.
// 4. THE WIDEST: each ring 1.2 radii long along its axis, the most that spins steadily (master plan 3.17.1,
//    3.21.5), in counter-turning pairs (3.22.4), so a mothership is two rings between two caps. The homes
//    are the 34 x 55 m plots of master plan 1.12 on colony-any-size.js's grid: four plots a block round the
//    ring (226 m with a 6 m lane), row pairs of 74 m along the axis (two plots and a lane), 94% of the
//    plots homes.
//
// THE CAPS are the still discs of master plan 3.22.5: clear water 10 t/m2 over the ring's whole end, out to
// 55 m past its floor (train.js's face with its closure), with a skirt 120 m back over each end ring. A
// still cap does not spin, so it carries almost no load and any material can make it as big as its ring;
// its size follows the ring, and its water grows with the radius squared. Its frame is 15% of its water by
// mass in steel (train.js, a judgement); built in another material for the same stiffness it scales by
// rho / E^(1/3) (a plate's stiffness grows with the cube of its thickness, so a light material used
// thicker is stiffer for its weight; Ashby's index for a stiff panel, J as applied here).
//
// The rings are bare (master plan question 31). Non-hull parts as build-pace.js's ring D, a square metre of
// floor: soil and homes 2.6 t, steel deck 1.374 t, roof and edge walls 0.33 t on the hull's area, air 84 kg.
const g = 9.80665, PI = Math.PI;
const f0 = x => Math.round(x).toLocaleString('en-US'), f1 = x => x.toFixed(1), f2 = x => x.toFixed(2), f3 = x => x.toPrecision(3);
const fe = x => x >= 100 ? f0(x) : x >= 10 ? f1(x) : f2(x);

const MC = 3974 + 300;                    // kg/m2 the bare band's hull carries: the floor and the roof (max-radius.js)
const Q = MC * g;                          // its load, 41.9 kPa
const STACK = 20;                          // the hull 20 m under the floor
const PLOT_ALONG = 34, PLOT_AROUND = 55, LANE = 6, BLOCK = 4, HOMES_SHARE = 0.94;   // master plan 1.12, the grid
const RP_W = 2 * PLOT_ALONG + LANE;        // a row pair along the axis, 74 m
const homesRound = R => Math.floor(2 * PI * R / (BLOCK * PLOT_AROUND + LANE)) * BLOCK;   // plots round one row
const W_MAX = 1.2;                         // the widest ring, in radii
const HULL_RATIO = 1.0;                    // the hull's weight over what it carries, at "the reasonably largest"
const GAP = 80, D_GAP = 30, COLLAR_W = 120, SKIRT_W = 120, CAP_PAST = 55, COLLAR_PAST = 45; // m (train.js)
const WATER_T = 10, FRAME_SHARE = 0.15;    // the caps' water (t/m2) and their frame in steel (share of the water)
const KWH = { water: 0.2, steel: 2.0, soil: 0.05, glass: 2.0, oxygen: 6.0 };   // build-pace.js
const C_KWH = 0.692 * (148 + 70.7) + 0.308 * 40;   // carbon composite with its precursor (build-pace.js)
const NONHULL_KWH_M2 = 2600 * KWH.soil + 1374 * KWH.steel + 0.23 * 83.6 * KWH.oxygen;   // a m2 of floor (roof below)
const ROOF_KG_M2 = 30e9 / (2 * PI * 7785 * 1878);  // roof and edge walls, a m2 of hull (ring D's 30 Mt)

// name; working stress for a load that never lets up (MPa); density (kg/m3); energy a kg [low, high] (kWh);
// stiffness for the cap's frame (GPa, a plate in every direction); what the figures stand on.
// (S sourced, D derived, J judgement; E is docs/reference/research/2026-12-15-ship-sizing/E-hull-materials.md)
const MATS = [
  { n: 'S690QL steel', s: 355, rho: 7850, kwh: [2.0, 2.0], E: 210, made: true,
    src: 'gen_rules.ron (F-structure F2, sold as 100 to 200 mm plate); energy J; E J (Eurocode 3)' },
  { n: 'aluminium 2219-T87', s: 213, rho: 2840, kwh: [15.1, 18.4], E: 73, made: true,
    src: 'gen_rules.ron (E F10, the ISS modules\' alloy); Hall-Heroult 15.1 kWh/kg (B F22), lunar 18.4 (E F28); E S (E F10)' },
  { n: 'Ti-6Al-4V titanium', s: 448, rho: 4470, kwh: [17, 33], E: 107, made: true,
    src: 'gen_rules.ron (E F9); FFC titanium 17 to 33 kWh/kg (E F27); E S, the low end (E F9)' },
  { n: 'maraging T-250 steel', s: 952, rho: 8027, kwh: [2.0, 2.0], E: 189.6, made: true,
    src: 'gen_rules.ron (E F4); energy J, as steel; E S (E F4); cracks under stress in humid air (E F6)' },
  { n: 'basalt fibre composite', s: 0.13 * 1310, rho: 2060, kwh: [0.766 * 4 + 0.234 * 40, 0.766 * 5 + 0.234 * 40], E: 24, made: true,
    src: '13% of 1,310 MPa for life (Banibayat and Patnaik; 18% for 50 years); E F30; fibre energy J; E D from E F30\'s 44.3 and 11.9 GPa' },
  { n: 'aramid fibre composite', s: 0.30 * 1656, rho: 1344, kwh: [0.643 * 69 + 0.357 * 40, 0.643 * 97 + 0.357 * 40], E: 30, made: true,
    src: '30% of 1,656 MPa for life (ACI 440.1R, J); drum-limits F4; fibre energy J; E J' },
  { n: 'carbon fibre composite, T700S', s: 1275, rho: 1560, kwh: [C_KWH, C_KWH], E: 50, made: true,
    src: 'gen_rules.ron (drum-limits F5), under its 55% limit for life; build-pace.js; E J' },
  { n: 'carbon fibre composite, T1100G', s: 1730, rho: 1554, kwh: [C_KWH, C_KWH], E: 60, made: true,
    src: 'Toray, 3,460 MPa at 60% fibre, halved (max-radius.js); energy J, as T700S; E J' },
  { n: 'carbon fibre composite, T1200 (announced)', s: 8000 * 3460 / 7000 / 2, rho: 1554, made: false,
    src: 'Toray 2023, fibre 8.0 GPa; composite D (max-radius.js)' },
  { n: 'nanotube fibre composite (a what-if)', s: 8200 * 3460 / 7000 / 2, rho: 1300, made: false,
    src: 'Zhang and others 2024, fibre 8.2 GPa; composite and density a what-if (max-radius.js)' },
];
const STEEL = MATS[0], panel = m => m.rho / Math.cbrt(m.E), FRAME_FACTOR = m => panel(m) / panel(STEEL);

// the reasonably largest: hull / carried = HULL_RATIO at the hull's radius
for (const m of MATS) {
  m.rope = m.s * 1e6 / (m.rho * g);                                   // m: also the widest ring holding only itself
  m.Rh = HULL_RATIO / (1 + HULL_RATIO) * m.rope; m.R = m.Rh - STACK;  // hull and floor radius
  const left = m.s * 1e6 - m.rho * g * m.Rh;
  m.hullKg = Q * m.Rh / left * m.rho;                                  // kg/m2, the general formula (checks HULL_RATIO x MC)
  m.thick = m.hullKg / m.rho;                                          // m
  m.w = Math.sqrt(g / m.R); m.turn = 2 * PI / m.w; m.rim = m.w * m.Rh; m.cor = 2 * m.w * 1.4 / g;
  m.homesRP = homesRound(m.R) * 2 * HOMES_SHARE;                       // homes a row pair
  m.rpMax = Math.floor((W_MAX * m.R - LANE) / RP_W);                   // row pairs in the widest steady ring
  m.Rcap = m.R + CAP_PAST; m.Rcol = m.R + COLLAR_PAST;
}

console.log('--- 1. how big each material can reasonably make a ring (1 g at the floor, bare, the hull as heavy as what it carries) ---');
for (const m of MATS) {
  console.log(`${m.n}: ${f0(m.s)} MPa for life, ${f0(m.rho)} kg/m3. A rope of it could hang ${f1(m.rope / 1000)} km, so a ring holding only itself could be ${f1(2 * m.rope / 1000)} km across. ` +
    `Reasonably largest: ${f1(2 * m.R / 1000)} km across (radius ${f0(m.R)} m), a turn every ${f0(m.turn)} s (${f2(60 / m.turn)} rpm), rim ${f0(m.rim)} m/s, ` +
    `${f2(m.cor * 100)}% of g sideways when walking; hull ${f2(m.hullKg / 1000)} t/m2, ${m.thick >= 1 ? f2(m.thick) + ' m' : f0(m.thick * 1000) + ' mm'} thick; ` +
    `caps ${f1(2 * m.Rcap / 1000)} km across. (${m.src})`);
}

// a mothership: n rings (even) of rp row pairs each between two caps
function ship(m, n, rp) {
  const W = rp * RP_W + LANE, floor = 2 * PI * m.R * W * n, hullA = 2 * PI * m.Rh * W * n, homes = Math.floor(n * rp * m.homesRP);
  const hull = m.hullKg * hullA / 1000, rest = (3974 + 83.6) * floor / 1000 + ROOF_KG_M2 * hullA / 1000;    // t
  const capWater = 2 * WATER_T * PI * m.Rcap ** 2, skirts = 2 * WATER_T * 2 * PI * m.Rcol * SKIRT_W;
  const collars = (n - 1) * WATER_T * 2 * PI * m.Rcol * COLLAR_W, frame = FRAME_SHARE * capWater * FRAME_FACTOR(m);
  const water = capWater + skirts + collars, mass = hull + rest + water + frame;                            // t
  // kWh: tonnes x 1,000 x kWh/kg, the floor's parts a square metre, the roof a square metre of hull; then TWh
  const kwhOf = (hullK, frameT, frameK) => hull * 1000 * hullK + frameT * 1000 * frameK + water * 1000 * KWH.water + NONHULL_KWH_M2 * floor + ROOF_KG_M2 * hullA * KWH.glass;
  const e = k => kwhOf(m.kwh[k], frame, m.kwh[k]) / 1e9;
  const eSteelFrame = kwhOf(m.kwh[0], FRAME_SHARE * capWater, KWH.steel) / 1e9;
  const len = n * W + (n - 1) * GAP + 2 * D_GAP;
  return { n, rp, W, homes, hull, rest, water, frame, mass, twh: [e(0), e(1)], eSteelFrame, len, ringsMass: hull + rest, capsMass: capWater + skirts + frame };
}
const range = (a, b, f) => Math.abs(a - b) / b < 0.005 ? f(a) : `${f(a)} to ${f(b)}`;
const line = (m, s) => {
  const per = range(s.twh[0] * 1000 / s.homes, s.twh[1] * 1000 / s.homes, fe);
  return `${m.n}: ${s.n} rings ${f0(s.W)} m wide (${s.rp} row pairs each), ${f1(s.len / 1000)} km long, ${f0(s.homes / s.n)} homes a ring, ${f0(s.homes)} the pair; ` +
    `${f3(s.mass / 1e9)} Gt (rings ${f3(s.ringsMass / 1e9)}, caps and collars ${f3((s.water + s.frame) / 1e9)}); ` +
    `${range(s.twh[0], s.twh[1], f0)} TWh, ${per} GWh a home` +
    (m.kwh[0] > KWH.steel * 1.5 ? `; with the caps' frames in steel ${f0(s.eSteelFrame)} TWh` : '');
};
console.log('\n--- 2. the largest mothership of each, and what it holds: one pair, each ring 1.2 radii wide ---');
for (const m of MATS.filter(m => m.made)) console.log(line(m, ship(m, 2, m.rpMax)));

console.log('\n--- 3. the caps: what a still cap of each takes ---');
for (const m of MATS.filter(m => m.made)) {
  const water = WATER_T * PI * m.Rcap ** 2, frame = FRAME_SHARE * water * FRAME_FACTOR(m);
  console.log(`${m.n}: ${f1(2 * m.Rcap / 1000)} km across, ${f3(water / 1e9)} Gt of water; a frame of ${f3(frame / 1e9)} Gt in its own material ` +
    `(${f2(FRAME_FACTOR(m))} times steel's for the same stiffness), ${range(frame * m.kwh[0] / 1e6, frame * m.kwh[1] / 1e6, f0)} TWh; ` +
    `in steel ${f0(FRAME_SHARE * water * KWH.steel / 1e6)} TWh; the water ${f0(water * KWH.water / 1e6)} TWh`);
}

console.log('\n--- checks ---');
for (const m of MATS) if (Math.abs(m.hullKg / (HULL_RATIO * MC) - 1) > 1e-9) console.log(`MISMATCH ${m.n}: hull ${m.hullKg} kg/m2`);
console.log(`every hull at its ceiling weighs ${f0(HULL_RATIO * MC)} kg/m2, as much as the floor and roof it carries (the general formula agrees for all ${MATS.length})`);
{ const c = MATS[6]; console.log(`carbon T700S ceiling ${f1(c.Rh / 1000)} km at the hull: max-radius.js section 2 gives 41.7 km for the bare band`); }
{ const n = Math.floor(homesRound(7765) * Math.floor((1878 - LANE) / RP_W) * 2 * HOMES_SHARE); console.log(`the grid on ring D (7,765 x 1,878 m): ${f0(n)} homes, as master plan 1.12's 40,420`); }
for (const k of [1, 2, 4]) console.log(`the hull weighs ${k} times what it carries at ${f2(k / (1 + k))} of the rope`);
