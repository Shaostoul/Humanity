// The sums behind docs/design/ship-life-support.md section 13 (sealing the ship), 2026-12-22.
// Run: node docs/reference/research/2026-12-22-ship-sealing/sealing.js
// Air is taken as an ideal gas at 20 C that stays at 20 C. Holes and openings have rough edges (0.6).
"use strict";
const g = 1.4, R = 287.05, T = 293.15, P0 = 101325, CD = 0.6;
const rho = P0 / (R * T);
// Air leaving to a vacuum as fast as it can (choked flow, the NASA Glenn equation), kg/s a m2.
const choked = CD * P0 * Math.sqrt(g / (R * T)) * Math.pow(2 / (g + 1), (g + 1) / (2 * (g - 1)));
const q = choked / rho; // m3/s a m2 at the space's own density: does not change as it empties
const secs = (V, A, toKpa) => (V / (q * A)) * Math.log(P0 / 1000 / toKpa);
const say = (s) => (s < 100 ? `${s.toFixed(1)} s` : s < 7200 ? `${(s / 60).toFixed(1)} min` : s < 172800 ? `${(s / 3600).toFixed(1)} h` : s < 86400 * 730 ? `${(s / 86400).toFixed(1)} days` : `${(s / 86400 / 365.25).toFixed(1)} years`);
console.log(`air ${rho.toFixed(3)} kg/m3; ${choked.toFixed(0)} kg/s and ${q.toFixed(0)} m3/s leave through each m2\n`);

// 1. The spaces. The ring's own sizes are the generator's, as section 12.2 gives them.
const RING = 2.089e9, ROUND = 14363, ALONG = 2670, UNDER = 13;
const spaces = {
  "the ring": RING,
  "the whole underside": ROUND * ALONG * UNDER,
  "one hangar hall, right round": 55 * ROUND * UNDER,
  "one works strip, right round": 19 * ROUND * UNDER,
  "one 228 m block of a hall": 55 * 228 * UNDER,
  "one 55 x 55 m hangar": 55 * 55 * UNDER,
  "a home's pod, 8 x 8 x 3": 192,
  "a refuge, 4 x 2.5 x 2.5": 25,
};
// 70 kPa = 10,000 ft; 37.6 = 25,000 ft; 18.8 = 40,000 ft (standard atmosphere).
for (const [n, V] of Object.entries(spaces)) for (const A of [0.01, 1, 16, 100])
  console.log(`${n} (${V.toLocaleString("en")} m3), ${A} m2: 70 kPa ${say(secs(V, A, 70))}, 37.6 ${say(secs(V, A, 37.6))}, 18.8 ${say(secs(V, A, 18.8))}`);

// 2. Feeding a holed space from the ring: the drop in pressure left when openings of k times the hole's area feed it.
console.log("");
const drop = (k) => Math.pow(choked / (CD * k), 2) / (2 * rho);
for (const k of [1.5, 2, 2.2, 3, 4.3, 5, 10, 50]) console.log(`openings ${k} times the hole: ${(drop(k) / 1000).toFixed(2)} kPa lower, about ${((drop(k) / P0) * 8430).toFixed(0)} m of height; ${(q / k).toFixed(0)} m/s through them`);
const kFor = (dp) => choked / (CD * Math.sqrt(2 * rho * dp));
console.log(`to stay within 5 kPa: ${kFor(5000).toFixed(2)} times the hole; within 1 kPa: ${kFor(1000).toFixed(2)}`);

// 3. The wind at a distance from a hole in a floor (air from a half sphere), and along a hall 55 x 13 m from both ends.
console.log("");
for (const A of [1, 16, 100, 1575]) console.log(`hole ${A} m2: ${[1.5, 3, 5, 10, 20].map((r) => `${((q * A) / (2 * Math.PI * r * r)).toFixed(1)} m/s at ${r} m`).join(", ")}; along the hall ${((q * A) / (2 * 55 * 13)).toFixed(1)} m/s; within 15 m/s from ${Math.sqrt((q * A) / (2 * Math.PI * 15)).toFixed(1)} m; the ring to 70 kPa in ${say(secs(RING, A, 70))}`);

// 4. The deck between topside and the underside.
console.log("");
console.log(`one atmosphere on the deck: ${(P0 / 1000).toFixed(0)} kN/m2 beside the 31 it carries: ${((P0 / 1000 + 31) / 31).toFixed(1)} times its load`);
const ramp = 2 * 4.57 * 2.5, ramps = 109;
console.log(`a helix ramp's two lanes: ${ramp.toFixed(1)} m2; ${ramps} a ring: ${(ramp * ramps).toFixed(0)} m2, enough for a ${((ramp * ramps) / kFor(5000)).toFixed(0)} m2 hole within 5 kPa`);

// 5. Doors.
console.log("");
console.log(`a 0.9 x 2.0 m door against one atmosphere: ${((P0 * 1.8) / 9806.65).toFixed(1)} t; a 133 N push at its edge opens it against ${((133 * 2) / 1.8).toFixed(0)} Pa`);
console.log(`a 45 x 35 m lock door: ${((P0 * 1575) / 9.80665e6).toFixed(1)} thousand t; both doors open: ${(q * 1575).toFixed(0)} m3/s`);

// 6. Patches: a square steel plate over a hole, edges resting (b = 0.287), 167 MPa (S235-355 class with a factor of 1.5).
console.log("");
for (const b of [0.1, 0.5, 1, 1.5, 4]) { const t = Math.sqrt((0.287 * P0 * b * b) / 167e6), side = b + 0.2; console.log(`hole ${b} x ${b} m: plate ${(t * 1000).toFixed(1)} mm, ${(side * side * t * 7850).toFixed(1)} kg, held down by ${((P0 * b * b) / 9806.65).toFixed(2)} t`); }

// 7. What is lost, t of air: a hole mended after so long.
console.log("");
for (const [A, h] of [[0.01, 24], [1, 1], [1, 24], [16, 1], [16, 6]]) console.log(`${A} m2 for ${h} h: ${((q * A * h * 3600 * rho) / 1000).toFixed(0)} t, ${((q * A * h * 3600) / RING * 100).toFixed(3)}% of the ring`);
console.log(`the ring holds ${((RING * rho) / 1e9).toFixed(2)} Mt`);

// 8. A person shut in: CO2 0.78 kg a day (section 12.3), 1.839 g/m3 for each 1,000 ppm; oxygen by the same table's breath.
console.log("");
const co2 = 780, o2 = 780 * 32 / 44 / 0.87;
for (const V of [25, 192]) console.log(`${V} m3: 3,700 ppm after ${say((V * 3.3 * 1.839) / co2 * 86400)}, 30,000 ppm after ${say((V * 29.6 * 1.839) / co2 * 86400)}, oxygen at 16% after ${say((V * rho * 1000 * 0.232 * (20.9 - 16) / 20.9) / o2 * 86400)}`);

// 9. Simple rules for any part, and a few cases the plan quotes.
console.log("");
console.log(`seconds to 70 kPa = ${(Math.log(P0 / 70000) / q).toFixed(5)} x volume / hole; to 37.6 kPa = ${(Math.log(P0 / 37600) / q).toFixed(5)} x volume / hole`);
const a10 = (RING * Math.log(P0 / 70000)) / (q * 600);
console.log(`a hole that thins the whole ring in 10 minutes: ${a10.toFixed(0)} m2, ${Math.sqrt((4 * a10) / Math.PI).toFixed(0)} m across`);
console.log(`a lost 2 x 2 m roof pane: ${say(secs(RING, 4, 70))}; under it on the grass, 54.5 m below: ${((q * 4) / (2 * Math.PI * 54.5 * 54.5)).toFixed(3)} m/s; on the roof walk 1.5 m away ${((q * 4) / (2 * Math.PI * 2.25)).toFixed(0)} m/s, 5 m away ${((q * 4) / (2 * Math.PI * 25)).toFixed(1)} m/s`);
const halls = ALONG / 74, homes = 17055 / halls, flap = 0.25;
console.log(`${halls.toFixed(0)} halls, ${homes.toFixed(0)} homes over each; a 0.5 x 0.5 m flap a home: ${(homes * flap).toFixed(0)} m2 a hall, enough for a ${((homes * flap) / kFor(5000)).toFixed(0)} m2 hole within 5 kPa`);
const both = homes * flap + (ramp * ramps) / halls;
console.log(`with the hall's own ${(ramps / halls).toFixed(1)} ramps: ${both.toFixed(0)} m2; a 100 m2 hole then costs ${(drop(both / 100) / 1000).toFixed(1)} kPa`);
console.log(`a wall across topside, 54.5 m high, with a vacuum on one side: ${((P0 * 54.5) / 1e6).toFixed(1)} MN on each metre`);
console.log(`one atmosphere is the push of ${(P0 / 9806.65).toFixed(1)} m of water`);
console.log(`5 kPa on a 1.3 x 2.1 m lift door: ${((5000 * 1.3 * 2.1) / 9.80665).toFixed(0)} kg; on the deck: ${((5 / 31) * 100).toFixed(0)}% more than it carries`);
const spare = 0.01 * RING * rho / 1000;
console.log(`1% of the ring's air: ${spare.toFixed(0)} t, ${(spare * 0.768 / 0.807 + spare * 0.232 / 1.141).toFixed(0)} m3 as liquid nitrogen and oxygen; mends a 1 m2 hole left ${((spare * 1000) / (choked * 86400)).toFixed(1)} days`);
