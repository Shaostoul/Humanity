// The standard ring (2026-12-18): candidate fixed sizes for a ring any train can couple.
// node standard-ring.js
//
// Every ring is a BAND (master plan 3.21: a clear glass roof close to the floor, the ends open), in a
// TRAIN whose two end discs shield the open ends (band-roof research, option (e)). Since 2026-12-19 the
// ring is BARE: no water shield on its hull (master plan question 31, the operator: "Yes, bare rings").
// Its floor, soil and hull still stand in every line from a home (about 4.7 t/m2); the discs, skirts and
// collars keep their 10 t/m2 (shield-depth.js, design B). RING_SHIELD_T is the data row; 10 gives the
// first version's ring.
//
// The grid is home-grid.md's, exactly as colony-any-size.js counts it: blocks of four 34 m cells and a
// 6 m path round the ring (142 m), row pairs of two 21 m rows and a 6 m path along it (48 m), 6% of
// cells shared. The stack is the master plan's (3.20.2): the hull 20 m under the floor.
//
// The hull's load in a band (derived): the floor and its contents (3.974 t/m2) and any shield on the hull
// spinning at 1 g, plus the roof's weight (0.3 t/m2 of floor, gen_rules.ron). The air pushes the floor
// out and the roof in, and the roof's ties pass that pull to the hull, so the air nets out of the hull's
// hoop (the band-roof research gives "about 142 kPa" for this case). Corrected 2026-12-19: on a curved
// band it does not net out. Cut the ring along its axis and the air over the 68 m from the hull to the
// roof's ties pushes the halves apart, 101.3 x 68 / R on the hull (0.9 kPa on ring D), and the air's
// weight adds about 0.65 kPa, so ring D's carbon hull is about 4% heavier than below (glass-roof.js case
// 10, the generator's hull load; material-rings.js counts both; master plan 1.14's Checked line). Wall: the drum-limits finding's
// t = q R / (s_w - rho g R) at the hull's radius, with the working stresses of gen_rules.ron.
const g = 9.80665, PI = Math.PI;
const CELL_AROUND = 34, CELL_ALONG = 21, PATH = 6, SHARED = 0.06, ROWPAIR = 2 * CELL_ALONG + PATH;
const homes = (R, L) => Math.floor(Math.floor(2 * PI * R / (4 * CELL_AROUND + PATH)) * 4 * Math.floor((L - PATH) / ROWPAIR) * 2 * (1 - SHARED));
const FLOOR_T = 3.974, ROOF_T = 0.3, STACK = 20, CROWN = 66, WALL_H = CROWN + STACK;
const RING_SHIELD_T = 0, END_SHIELD_T = 10;   // t/m2 of water: on each ring's hull (bare, 2026-12-19); on the discs, skirts and collars
const AIR_T = 0.068 + 0.0156;            // t/m2 of floor: 55 m of air under the roof (3.21.7) and the 13 m underside
const q = (FLOOR_T + RING_SHIELD_T + ROOF_T) * 1000 * g;   // Pa
const MATS = { // working stress (Pa), density (kg/m3): gen_rules.ron hull_materials
  steel_s690ql: [355e6, 7850], maraging_t250: [952e6, 8027], carbon_t700s: [1275e6, 1560] };
function wall(mat, Rh) { const [s, rho] = MATS[mat]; const left = s - rho * g * Rh; return left <= 0 ? null : q * Rh / left * rho / 1000; } // t/m2

const DISC_CLEAR = 49;   // the disc's rim stands this far inside the roof's crown, so a disc passes through a ring (the yard)
function ring(name, R, L, mat) {
  const w = Math.sqrt(g / R), Rh = R + STACK, h = homes(R, L), floor = 2 * PI * R * L, hullA = 2 * PI * Rh * L;
  const wallT = wall(mat, Rh);
  // The two edge walls close the roof's air at the ring's ends: pressure walls only, 0.3 t/m2 like the roof
  // (judgement). They need no shield: a collar covers every gap between rings, and each end disc's face
  // reaches past its rim to a skirt over the end ring (the closure, ends.js and train.js), so any ring can
  // stand anywhere in a train.
  const walls = 2 * 2 * PI * Rh * WALL_H;
  const m = { floor: FLOOR_T * floor, shield: RING_SHIELD_T * hullA, hull: wallT * hullA, roof: ROOF_T * (floor + walls), air: AIR_T * floor };
  const tot = Object.values(m).reduce((a, b) => a + b, 0);
  // spin energy: each layer at its own radius
  const v = r => w * r, E = 0.5 * 1000 * (m.floor * v(R) ** 2 + m.roof * v(R) ** 2 + m.air * v(R) ** 2 + m.hull * v(Rh) ** 2 + m.shield * v(Rh + 5) ** 2) / 3.6e15; // TWh
  // the disc's own rim passes inside the crown; its face, with the closure annulus, reaches over the skirt's
  // water, 35 m outside the hull (where the first version's 10 m shield stood, a 15 m standoff and the
  // skirt's 10 m; the collars and skirts keep that radius): train.js
  const Rd = R - CROWN - DISC_CLEAR, Rface = R + STACK + 35, disc = END_SHIELD_T * PI * Rface * Rface;
  return { name, R, L, Rh, h, rpm: 60 * w / (2 * PI), turn: 2 * PI / w, hull_v: w * Rh, cor_walk: 2 * w * 1.4 / g, cor_lift: 2 * w * 10 / g,
    lift_min: R / 10 / 60, head: 1.8 / R, floor, hullA, wallT, mat, m, tot, perHome: tot / h, floorPerHome: floor / h, E, Rd, disc,
    perMillion: Math.ceil(1e6 / h), perBillion: Math.ceil(1e9 / h) };
}
const R1 = 1000, R2 = 2465, R3 = 7765;
const cands = [
  ring('A. 1 km band, 1.2 radii (the 10,000 module\'s ring)', R1, Math.ceil(1.2 * R1), 'steel_s690ql'),
  ring('B. 2.465 km band, 1.2 radii (the 100,000 module\'s)', R2, Math.ceil(1.2 * R2), 'carbon_t700s'),
  ring('B\'. the same, maraging T-250 hull', R2, Math.ceil(1.2 * R2), 'maraging_t250'),
  ring('C. 7.765 km band, 1.2 radii (the 1,000,000 module\'s, built)', R3, Math.ceil(1.2 * R3), 'carbon_t700s'),
  ring('D. 7.765 km band, 39 row pairs (recommended)', R3, 39 * ROWPAIR + PATH, 'carbon_t700s'),
  ring('E. 7.765 km band, 97 row pairs', R3, 97 * ROWPAIR + PATH, 'carbon_t700s'),
];
const f0 = x => Math.round(x).toLocaleString('en-US'), f1 = x => x.toFixed(1), f2 = x => x.toFixed(2), pc = x => (x * 100).toFixed(1) + '%';
console.log(`hull load in a band of a train: ${f1(q / 1000)} kPa`);
for (const c of cands) {
  console.log(`\n${c.name}: R ${f0(c.R)} m x W ${f0(c.L)} m, ${f0(c.h)} homes, floor ${f1(c.floor / 1e6)} km2 (${f0(c.floorPerHome)} m2 a home)`);
  console.log(`  spin ${f2(c.rpm)} rpm (a turn in ${f0(c.turn)} s), hull ${f0(c.hull_v)} m/s; walking Coriolis ${pc(c.cor_walk)} of g; a 10 m/s spoke lift ${f0(c.lift_min)} min, ${pc(c.cor_lift)} of g sideways; head ${(c.head * 100).toFixed(3)}% lighter`);
  console.log(`  hull ${c.mat}: ${c.wallT ? f2(c.wallT) + ' t/m2' : 'cannot hold itself'}; masses (Mt): floor ${f0(c.m.floor / 1e6)}, shield ${f0(c.m.shield / 1e6)}, hull ${f0(c.m.hull / 1e6)}, roof ${f0(c.m.roof / 1e6)}, air ${f0(c.m.air / 1e6)}; total ${f2(c.tot / 1e9)} Gt, ${f0(c.perHome)} t a home`);
  console.log(`  spin-up ${f1(c.E)} TWh; rings per million homes ${c.perMillion}, per billion ${f0(c.perBillion)}; its disc's rim ${f0(c.Rd)} m, its face with the closure ${f0(c.R + STACK + 35)} m, ${f2(c.disc / 1e9)} Gt of water`);
}
// steel at the big radii, for the record
for (const R of [R2, R3]) { const w2 = wall('steel_s690ql', R + STACK), w3 = wall('maraging_t250', R + STACK);
  console.log(`\nat ${R} m: S690QL ${w2 ? f2(w2) + ' t/m2' : 'cannot hold itself'}, maraging T-250 ${w3 ? f2(w3) + ' t/m2' : 'cannot hold itself'}`); }
// hull per home rises with the radius: carbon hull t per m2 of floor, and per home
for (const R of [1000, 2465, 4000, 5000, 7765]) { const t = wall('carbon_t700s', R + STACK) * (R + STACK) / R;
  console.log(`carbon hull at R ${R}: ${f2(t)} t per m2 of floor, ${f0(t * 2 * PI * R * 9318 / homes(R, 9318))} t a home`); }
