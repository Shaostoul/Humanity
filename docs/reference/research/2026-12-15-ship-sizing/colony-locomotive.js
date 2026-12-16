// The colony module's locomotive: the space program's bow rows for N people, x1.4 circulation x1.1 structure,
// on decks of a cylinder of diameter D at 70% usable, decks 15 m apart (the bow's own model, master plan 3.12).
const N = +process.argv[2] || 15882;
const unit = (m2, per, min = 1) => m2 * Math.max(min, Math.ceil(N / per));
const rows = { bridge: 800, arrivals: 1500, shuttle_bays: unit(1140, 2000), ferry_bays: unit(1520, 5000),
  freighter_bays: unit(3290, 10000), heavy_bays: unit(5950, 10000), mech_bays: unit(600, 2000), drone_bay: unit(300, 500) };
const parking = unit(200, 20);
const bare = Object.values(rows).reduce((a, b) => a + b, 0), k = 1.4 * 1.1;
console.log(rows);
console.log(`N ${N}: bays and halls ${bare.toLocaleString()} m2 bare, ${Math.round(bare*k).toLocaleString()} gross; private craft parking ${parking.toLocaleString()} bare (${parking/200} spots), ${Math.round(parking*k).toLocaleString()} gross; total gross ${Math.round((bare+parking)*k).toLocaleString()}`);
for (const D of [120, 200, 300]) {
  const deck = Math.PI * (D/2) ** 2 * 0.7;
  const n = (bare + parking) * k / deck;
  console.log(`  ${D} m across: ${Math.round(deck).toLocaleString()} m2 a deck usable, ${n.toFixed(1)} decks, ${(n*15).toFixed(0)} m long`);
}
