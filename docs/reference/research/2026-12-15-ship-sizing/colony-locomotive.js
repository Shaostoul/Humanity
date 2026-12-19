// The colony module's locomotive: the space program's bow rows for N people, on decks of a cylinder of
// diameter D at 70% usable, decks 15 m apart (the bow's own model, master plan 3.12).
//
// Corrected 2026-12-17 (the ship generator, ship-generator.md rung 0): the allowances (x1.4 circulation,
// x1.1 structure) apply only to a row data/ship/space_program.toml marks `net = true`, which of the bow
// rows is the bridge alone. Every bay row and the parking row is `net = false`: its area is already the
// whole deck the craft and its clearances take. This script applied x1.54 to every row until then, which
// made the 10,000 module's locomotive 322,500 m2 and about 220 m long instead of 209,800 m2 and 143 m.
// The generator (crates/humanity-ship/src/ship_gen/sizing.rs, `locomotive`) reads the rows from the
// TOML itself; this script is its check by hand.
//
// Run: node colony-locomotive.js [people] [diameter m ...]
const N = +process.argv[2] || 15882;
const diameters = process.argv.slice(3).map(Number).filter(Boolean);
const unit = (m2, per, min = 1) => m2 * Math.max(min, Math.ceil(N / per));
const k = 1.4 * 1.1;
// [area, net]: net rows take the allowances.
const rows = {
  bridge: [800, true], arrivals: [1500, false], shuttle_bays: [unit(1140, 2000), false], ferry_bays: [unit(1520, 5000), false],
  freighter_bays: [unit(3290, 10000), false], heavy_bays: [unit(5950, 10000), false], mech_bays: [unit(600, 2000), false],
  drone_bay: [unit(300, 500), false],
};
const parking = unit(200, 20, 0);
const bare = Object.values(rows).reduce((a, [m2]) => a + m2, 0);
const gross = Object.values(rows).reduce((a, [m2, net]) => a + (net ? m2 * k : m2), 0);
console.log(Object.fromEntries(Object.entries(rows).map(([id, [m2, net]]) => [id, net ? `${m2} net, ${Math.round(m2 * k)} gross` : m2])));
console.log(`N ${N}: bays and halls ${bare.toLocaleString()} m2 as listed, ${Math.round(gross).toLocaleString()} gross; private craft parking ${parking.toLocaleString()} m2 (${parking / 200} spots); total ${Math.round(gross + parking).toLocaleString()}`);
for (const D of diameters.length ? diameters : [120, 200, 300]) {
  const deck = Math.PI * (D / 2) ** 2 * 0.7;
  const n = (gross + parking) / deck;
  const bays_only = gross / deck;
  console.log(`  ${D} m across: ${Math.round(deck).toLocaleString()} m2 a deck usable, ${n.toFixed(1)} decks, ${(n * 15).toFixed(0)} m long (the bays alone, parking elsewhere: ${(bays_only * 15).toFixed(0)} m)`);
}
