// The sums behind docs/design/ore-to-parts.md: what a home's refinery and printer do in a year,
// what a thing costs in rock, what a hauler can bring, and what the ship's yard has to lay.
//
//   node docs/reference/research/2026-12-22-ore-and-printing/chain-sums.js
//
// Grams of each metal in a tonne of common stony rock (H) and of a metallic asteroid: see
// rock-to-things.js, which names the sources. Everything marked ASSUMED is this plan's own number.
const H = { iron: 271500, nickel: 17100, aluminium: 11100, copper: 90, zinc: 47, tin: 0.39, platinum: 1.58, gold: 0.22, silver: 0.06, silicon: 170400 };
const M = { iron: 906000, nickel: 79000, copper: 150, platinum: 28.8, gold: 0.6 };
const kg = g => g >= 1e6 ? (g / 1e6).toFixed(1) + ' t' : g >= 1000 ? (g / 1000).toFixed(1) + ' kg' : g.toFixed(1) + ' g';

console.log('1. A home refinery. ASSUMED 1 MWh a tonne of stony rock for its metals, 10 kW:');
const perHour = 10 / 1000 * 1000; // kg of rock an hour
const yearT = perHour * 8766 / 1000;
console.log('   ' + perHour + ' kg of rock an hour, ' + yearT.toFixed(1) + ' t in a year of running');
for (const [m, g] of Object.entries(H)) console.log('   ' + m.padEnd(10), kg(g * yearT));
// A check that 1 MWh a tonne is not a wish: heat, hydrogen, carbonyl, beads.
const heat = 1.0 * 1100 / 3600 * 0.5;          // 1 kJ/kg K, 1,100 K, half the heat recovered (ASSUMED)
const metal = 0.2715 + 0.0171;                 // t of iron and nickel in a tonne
const hydrogen = 0.4 * 0.2715 * (16 / 56 / 8 * 50); // 40% of the iron as oxide and sulfide (ASSUMED), 50 kWh/kg H2
const carbonyl = metal * 0.81;                 // 755 to 871 kWh/t, 2026-12-15-ship-sizing/B-industry.md
const beads = metal * 0.6;                     // melting, 0.37 kWh/kg at the least
console.log('   MWh a tonne: heat', heat.toFixed(2), 'hydrogen', hydrogen.toFixed(2), 'carbonyl', carbonyl.toFixed(2), 'beads', beads.toFixed(2),
  'sum', (heat + hydrogen + carbonyl + beads).toFixed(2));

console.log('\n2. Rock for one thing (stony H; metallic beside it)');
for (const [name, m, g] of [['a 0.6 kg steel hammer head', 'iron', 600], ['100 m of 2.5 mm2 copper wire', 'copper', 2240], ['the same line in aluminium (4 mm2)', 'aluminium', 1080],
  ['a 20 g gold ring', 'gold', 20], ['a 30 g silver spoon', 'silver', 30], ['a 1 g platinum catalyst', 'platinum', 1]])
  console.log('   ' + name.padEnd(36), (g / H[m]).toPrecision(3) + ' t', M[m] ? (g / M[m]).toPrecision(3) + ' t' : '-');

console.log('\n3. Melting steel at the least: ' + ((0.7 * 1500 + 270) / 3600).toFixed(2) + ' kWh/kg (0.7 kJ/kg K over 1,500 K, and 270 kJ/kg to melt)');

console.log('\n4. Haulers: the most cargo home, 10% of the propellant kept back, 300 s engine (drone-mining.md section 4)');
const most = (dry, prop, dv) => { const v = 300 * 9.81, r = Math.exp(dv / v), spare = 0.1 * prop;
  const out = (dry + prop) * (1 - 1 / r); return (prop - out - spare) / (r - 1) - dry - spare; };
for (const [n, d, p] of [['drone', 60, 25], ['tug', 300, 200], ['hauler', 30000, 45000], ['harvester', 3e6, 4.5e6]])
  console.log('   ' + n.padEnd(10), [50, 100, 200].map(dv => dv + ' m/s: ' + Math.round(most(d, p, dv)) + ' kg').join('   '));

console.log('\n5. A bead pipe: 50 mm bore, 1 m/s, 30% full, 60% metal in the heap (ASSUMED)');
const a = Math.PI / 4 * 0.05 ** 2; console.log('   ' + (a * 1 * 0.3 * 0.6 * 7850 * 3.6).toFixed(1) + ' t of steel an hour');

console.log('\n6. The ship. A steel ring is 348 Mt and 500 TWh (master plan 1.14); the disc is 4.7 km across.');
const day = 348e6 / 365, hour = day / 24, rim = Math.PI * 4700;
console.log('   in a 365-day leg:', (day / 1e6).toFixed(2), 'Mt a day,', Math.round(hour), 't an hour,', (hour / rim).toFixed(1), 't an hour for each metre of the', (rim / 1000).toFixed(1), 'km rim');
console.log('   energy', (500e9 / 348e9).toFixed(2), 'kWh a kilogram, rock to ring');
console.log('   heads of 10 t an hour:', Math.round(hour / 10), ', one every', (rim / (hour / 10)).toFixed(1), 'm; against 18.14 kg an hour today', Math.round(10000 / 18.14), 'times');
const homes = 34110; console.log('   every home refinery of the steel ship together:', (homes * yearT / 1e6).toFixed(2), 'Mt of rock a year');
console.log('   a sector is 2.6 Mt:', Math.round(2.6e6 / 1000), 'hauler loads of 1,000 t, or', Math.round(2.6e6 / 1e5), 'harvester loads of 100,000 t');
