// The sums behind README.md in this folder: how long worm larvae live at a steady 20 C, how the
// parks' lawns and the flocks' rounds fit together, and how much of the ring is near a goat barn.
// Not game code. Run: node sums.js
const pc = (x, d = 1) => (100 * x).toFixed(d) + '%';

// ---- 1. Worm larvae (Haemonchus contortus) -------------------------------------------------
// Formulas: GLOWORM-FL (Rose et al. 2015), as printed in Table 1 of the 2018 J Appl Ecol paper in
// README source S5. T in C, rates per day.
const dev = T => -0.09746 + 0.01063 * T;                                   // egg to infective larva
const muHerb = T => Math.exp(-2.63080 - 0.14407 * T + 0.00463 * T * T);    // larva on the grass (and in dung)
const muSoil = T => Math.exp(-3.68423 - 0.25346 * T + 0.00740 * T * T);    // larva in the soil
const onHerb = T => Math.exp(-5.48240 + 0.45329 * T - 0.01252 * T * T);    // share of larvae up on the grass
const days = (mu, left) => -Math.log(left) / mu;
console.log('1. Worm larvae by the model');
console.log('T C | egg to infective, mean days | grass: a tenth left | grass: 1% left | grass and soil mixed: a tenth left');
for (const T of [15, 20, 25, 27]) {
  const mix = onHerb(T) * muHerb(T) + (1 - onHerb(T)) * muSoil(T);
  console.log(`${T} | ${(1 / dev(T)).toFixed(1)} | ${days(muHerb(T), .1).toFixed(0)} d | ${days(muHerb(T), .01).toFixed(0)} d | ${days(mix, .1).toFixed(0)} d`);
}
for (const d of [35, 65, 90, 120, 180]) console.log(`At 20 C after ${d} days' rest: ${pc(Math.exp(-muHerb(20) * d), 0)} of the larvae on the grass are left (at 27 C ${pc(Math.exp(-muHerb(27) * d), 0)}).`);
const ratio = muHerb(27) / muHerb(20);
console.log(`On the grass a larva lives ${ratio.toFixed(2)} times as long at 20 C as at 27 C.`);
console.log(`Tonga's 3 to 7 weeks become ${(3 * ratio).toFixed(0)} to ${(7 * ratio).toFixed(0)} weeks (${(21 * ratio).toFixed(0)} to ${(49 * ratio).toFixed(0)} days); Fiji's 9 weeks become ${(9 * ratio).toFixed(0)} weeks (${(63 * ratio).toFixed(0)} days).`);

// ---- 2. Parks, flocks and rest ------------------------------------------------------------
const growth = 20000 / 10000 / 365;       // kg dry matter per m2 a day (20 t/ha/yr, ship-life-support.md 12.4)
const eaten = 0.40;                       // share of the growth eaten (the same section, assumed)
const eats = 1.6;                         // kg dry matter a sheep a day (data/livestock/care.ron)
const parks = 436;                        // park cells a ring (home-grid.md 10.1)
const areas = {
  'whole park cell, 34 x 55 m': 34 * 55,
  'all but the allotments, 34 x 40 m': 34 * 40,
  'the open lawn between the trees, 24 x 36 m': 24 * 36,
};
const graze = 4;
console.log('\n2. Parks: sheep a ring if every park is grazed, and the flock that eats one park in 4 days');
for (const [name, a] of Object.entries(areas)) {
  const ring = a * parks * growth * eaten / eats;
  for (const rest of [35, 90]) {
    const cycle = graze + rest;
    const flock = a * growth * eaten * cycle / (graze * eats);
    console.log(`${name}: ${(a * parks / 1e4).toFixed(1)} ha, ${ring.toFixed(0)} sheep; rest ${rest} d: flock ${flock.toFixed(0)}, parks a flock ${(cycle / graze).toFixed(1)}, standing grass at the visit ${(growth * 1e4 * rest / 1000).toFixed(1)} t/ha`);
  }
}
console.log(`Closed to play: 4 days grazed + 21 days after = ${pc(25 / 94, 0)} of a 94-day round, ${pc(25 / 39, 0)} of a 39-day one.`);

// ---- 3. How much of the ring is near something --------------------------------------------
const L = 2670, R = 2286, C = 2 * Math.PI * R, homes = 17055, floor = L * C;
function near(d, x0) { // floor area within d of a point x0 along the axis, on the unrolled floor
  let a = 0; const n = 20000, dx = L / n;
  for (let i = 0; i < n; i++) { const x = (i + .5) * dx - x0; if (Math.abs(x) < d) a += 2 * Math.sqrt(d * d - x * x) * dx; }
  return a;
}
console.log(`\n3. Floor ${(floor / 1e6).toFixed(2)} km2, ${(homes / (floor / 1e6)).toFixed(0)} people a km2`);
for (const d of [70, 400, 500, 1000, 2000]) {
  const mid = near(d, L / 2), edge = near(d, 0);
  console.log(`within ${d} m: mid-ring ${pc(mid / floor)} = ${(homes * mid / floor).toFixed(0)} people; at the ring's edge ${pc(edge / floor)} = ${(homes * edge / floor).toFixed(0)}`);
}

// ---- 4. Space for one small group of each kind (standards in README section 5) ------------
console.log('\n4. Range and pasture from the standards');
console.log(`hen: ${10000 / 2500} m2 at any one time, ${10000 / 2000} m2 over the flock's life; the home's 30 m2 run gives ${30 / 3} each`);
console.log(`sow outdoors: ${(10000 / 25).toFixed(0)} to ${(10000 / 15).toFixed(0)} m2 at a time; clean ground a year ${4 * 100} to ${6 * 100} m2 a sow`);
console.log(`horse 5,000 to 10,000 m2; donkey 2,000 to 4,000 m2`);
const ha = kg => kg * 365 / (20000 * eaten);
console.log(`grass like the parks', 40% eaten: a sheep ${(ha(1.6) * 1e4).toFixed(0)} m2, a goat in milk ${(ha(2.1) * 1e4).toFixed(0)} m2, a dairy cow ${(ha(19.1) * 1e4).toFixed(0)} m2`);

// ---- 5. Boarding ---------------------------------------------------------------------------
console.log(`\n5. A dose of monensin that can kill half of a group: horse of 500 kg ${2 * 500 / 1000} to ${3 * 500 / 1000} g; cow of 700 kg ${20 * 700 / 1000} to ${80 * 700 / 1000} g`);
