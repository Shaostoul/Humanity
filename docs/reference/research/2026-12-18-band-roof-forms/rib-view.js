// rib-view.js: how much of the sky the roof's ribs hide, and what larger panes cost (2026-12-20).
//
// The operator, 2026-12-20, under the band roof at night: "Can we make the railings dark or
// something? While they're bright they make it almost impossible to see outside the roofs." Then:
// "Do they have to be 2m spacing or is there a way to have larger windows?"
//
// Run: node rib-view.js. S sourced, D derived (here or in the master plan), J judgement.

const PI = Math.PI, deg = (x) => x * 180 / PI, rad = (x) => x * PI / 180;

// ---- The roof as built (data/ship/gen_rules.ron; master plan 3.21.3) ----
const ribEvery = 2.0;        // D: ribs every 2 m along the vault (the axis)
const ribLoad = 39e6;        // D: N a rib at the steel ship's 225 m span, 36 m rise (gen_rules.ron)
const steelS = 355e6;        // D: S690QL's working stress under a load that never lets up
const iWidth = 0.4, iDepth = 0.9;   // D: the I section drawn (gen_rules.ron roof_rib_*)
const standOff = 0.06;       // D: the ribs stand this far off the glass (roof_panes_m)

// A line of sight leaving the glass between two members at an angle a to the glass clears the next
// member only if tan(a) > (its height above the glass) / (the clear gap). Straight on it loses the
// member's width over the pitch. Looking toward the ring's ends along the axis, a line crosses the
// barrel vault at no more than its elevation, so the angle to the glass is at most the elevation.
function member(name, width, height, pitch) {
  const clearAt = deg(Math.atan((height + standOff) / (pitch - width)));
  const straight = width / pitch;
  const at45 = Math.min(1, (width + height) / pitch);   // a deep section's flank shows at 45 degrees
  return { name, width, height, pitch, clearAt, straight, at45 };
}

const bar = (s, load) => Math.sqrt(4 * (load / s) / PI);     // a round bar in pure tension
// A round bar shows the same width from every side, so a line crossing a row of them at an angle a
// to the glass loses d / (pitch sin a), and none passes below asin(d / pitch). (Corrected
// 2026-12-20: this script first sized round bars as squares, which put the ends' first light at 15
// degrees for the 37 cm bar and called its 19% the same at any angle; open-view.js.)
function roundBar(name, d, pitch) {
  return { name, width: d, height: d, pitch, round: true, clearAt: deg(Math.asin(d / pitch)), straight: d / pitch, at45: d / (pitch * Math.sin(PI / 4)) };
}
const maragingS = 952e6;     // D: maraging T-250 steel's permanent-load working stress (fleet-train material-rings.js)
const rows = [
  member('the I section as drawn, every 2 m', iWidth, iDepth, 2),
  roundBar('a round S690QL bar, every 2 m', bar(steelS, ribLoad), 2),
  roundBar('a round maraging steel bar, every 2 m', bar(maragingS, ribLoad), 2),
  roundBar('a round S690QL bar, every 4 m', bar(steelS, 2 * ribLoad), 4),
];
console.log('=== 1. What the ribs hide ===');
for (const r of rows) {
  console.log(`${r.name}: ${(r.width * 100).toFixed(0)} cm across; hides ${(100 * r.straight).toFixed(0)}% looking straight through, ${(100 * r.at45).toFixed(0)}% at 45 degrees; toward the ends nothing shows below ${r.clearAt.toFixed(0)} degrees`);
}

// The glass itself at a grazing angle (the band roof research's view.js): Fresnel, unpolarised,
// n 1.46, four uncoated panes (8 surfaces).
function fresnel(n1, n2, ti) {
  const st = n1 / n2 * Math.sin(ti); if (st >= 1) return 1;
  const tt = Math.asin(st), ci = Math.cos(ti), ct = Math.cos(tt);
  const rs = ((n1 * ci - n2 * ct) / (n1 * ci + n2 * ct)) ** 2, rp = ((n2 * ci - n1 * ct) / (n2 * ci + n1 * ct)) ** 2;
  return (rs + rp) / 2;
}
console.log('the glass, four uncoated panes, looking toward the ends:');
for (const e of [10, 15, 20, 30, 45, 90]) {
  const pass = (1 - fresnel(1, 1.46, rad(90 - e))) ** 8;
  console.log(`  ${e} degrees up: ${(100 * pass).toFixed(0)}% passes`);
}

// ---- 2. Larger panes ----
// A pressure pane must be about 4 to 8% as thick as the gap it spans (master plan 3.21.3, F16);
// two pressure panes, either able to hold the air alone. Glass 2,500 kg/m3 (S), 2.0 kWh/kg (D,
// build-pace.js). The roof is 1.16 m2 a m2 of floor (3.21.3's table at a quarter-span rise).
// The steel ship's hull weighs what it carries (1.14: hull_to_load 1.0), so each tonne added to the
// rim adds about a tonne of hull, in steel at 2.0 kWh/kg.
const floorPerHome = 2 * PI * 2286 * 2670 / 17055;   // D: 2,249 m2 of floor a home, paths included
const tonnesPerHome = 0.72e12 / 1000 / 34110;        // D: the steel ship with one disc, t a home
const gwhPerHome = 1051e3 / 34110;                   // D: GWh a home
const glassKgM2Roof = (span, frac) => 2 * 2500 * frac * span;
console.log('\n=== 2. Larger panes ===');
console.log(`a home's share: ${floorPerHome.toFixed(0)} m2 of floor, ${tonnesPerHome.toFixed(0)} t, ${gwhPerHome.toFixed(1)} GWh`);
for (const span of [0.5, 1, 2, 4]) {
  const [lo, hi] = [0.04, 0.08].map((f) => glassKgM2Roof(span, f));
  const base = [0.04, 0.08].map((f) => glassKgM2Roof(0.5, f));
  const addT = [lo - base[0], hi - base[1]].map((kg) => kg * 1.16 * floorPerHome / 1000 * 2);  // x2: the hull follows
  const addGWh = addT.map((t) => t * 1000 * 2.0 / 1e6);
  console.log(`panes ${span} m across: each pressure pane ${(4 * span).toFixed(0)} to ${(8 * span).toFixed(0)} cm thick, the two ${lo.toFixed(0)} to ${hi.toFixed(0)} kg a m2 of roof; ` +
    (span === 0.5 ? 'as planned' : `a home +${addT[0].toFixed(0)} to ${addT[1].toFixed(0)} t with its hull (+${(100 * addT[0] / tonnesPerHome).toFixed(1)} to ${(100 * addT[1] / tonnesPerHome).toFixed(1)}%), +${addGWh[0].toFixed(1)} to ${addGWh[1].toFixed(1)} GWh (+${(100 * addGWh[0] / gwhPerHome).toFixed(1)} to ${(100 * addGWh[1] / gwhPerHome).toFixed(1)}%)`));
}
// The light mullions between the ribs, every 0.5 m today: J, about 5 cm of frame and seal showing.
for (const span of [0.5, 1, 2]) {
  console.log(span === 2 ? "  panes 2 m across need no mullions: the ribs hold them" : `  mullions every ${span} m hide about ${(100 * 0.05 / span).toFixed(0)}% looking straight through`);
}

// ---- 3. Without its air the roof must still stand ----
// The panes weigh 100 to 180 kg a m2 of roof (3.21.3), about 1 to 2 kPa under the ring's 1 g,
// against the air's 101.3 kPa: with the air in, every rib or bar is in tension (a round vault under
// pressure pulls evenly), so a bar needs no depth. With the air out (built before it is filled,
// or a breach), the vault must stand as arches under its own weight.
const g = 9.80665, vaultR = 194;   // D: the vault's radius of curvature (gen_rules.ron)
for (const kg of [100, 180]) {
  const w = kg * g * ribEvery;      // N a metre of rib
  console.log(`\nwith the air out, panes of ${kg} kg/m2 push each 2 m strip of arch with ${(w * vaultR / 1e6).toFixed(2)} MN`);
}
// A round S690QL bar as an arch: Euler's load for the arc between supports, taken as a column a
// quarter of the arc long (J: a deep arch's buckling length is about that).
{
  const d = bar(steelS, ribLoad), I = PI * d ** 4 / 64, E = 210e9;
  const arc = vaultR * 2 * Math.asin(112.5 / vaultR);
  const Ncr = PI ** 2 * E * I / (arc / 4) ** 2;
  console.log(`a ${(d * 100).toFixed(0)} cm bar as an arch of ${arc.toFixed(0)} m buckles at about ${(Ncr / 1e6).toFixed(2)} MN, about the load itself: it cannot be trusted to stand alone,`);
  console.log('so a deep arch every 21 m, over each pair of columns, holds the roof up without its air (J).');
}
// ---- 4. The front end wall: a view straight along the axis ----
const straight = (1 - fresnel(1, 1.46, 0)) ** 8;
console.log(`\na clear end wall looked through straight on: four uncoated panes pass ${(100 * straight).toFixed(0)}%`);
