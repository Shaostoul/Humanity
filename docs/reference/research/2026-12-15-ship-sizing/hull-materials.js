// Hull wall per material at the three colony sizes (2026-12-16), for master plan 3.20.3.
// Formula: the drum-limits finding's t = q R / (s_w - rho g R), R the hull's radius.
// Working stress s_w: NASA-STD-5001B's habitable-module factors as the materials scan E applies them,
// the lesser of yield / 1.65 and ultimate / 2.0 (fibre composites: ultimate / 2.0). Strengths and
// densities from E's findings and the repo's findings named in each row.
// Load: air, 101.3 kPa, plus the floor, soil, homes and deck, 3.974 t/m2 (as ring-sizes.js and
// colony-module.js, so the 10,000 row matches 3.19.2's load); "shield on the ring" adds 10 t/m2 of water.
const g = 9.80665;
const mats = [ // name, s_w MPa, density kg/m3, source
  ['Maraging C-250 (typical)', 897, 8000, 'E F1'],
  ['Maraging T-250, cobalt-free (typical)', 952, 8027, 'E F4'],
  ['Ti-6Al-4V plate (minimum)', 448, 4470, 'E F9'],
  ['Al-Li 2195-T8 (minimum, thin plate only)', 283, 2700, 'E F11'],
  ['Aluminium 2219-T87 (minimum)', 213, 2840, 'E F10'],
  ['High-strength steel S690QL (100-200 mm)', 355, 7850, 'F-structure F2'],
  ['Basalt/epoxy, fibre direction only', 655, 2060, 'E F30'],
  ['Aramid composite', 828, 1344, 'drum-limits F4'],
  ['Carbon T700S composite', 1275, 1560, 'drum-limits F5'],
];
const sizes = [['10,000', 1020], ['100,000', 2485], ['1,000,000', 7785]];
const qStill = 101.3e3 + 3.974e3 * g, qOn = qStill + 10e3 * g;
function wall(s, rho, R, q) { const left = s * 1e6 - rho * g * R; if (left <= 0) return 'cannot hold itself';
  const t = q * R / left; return `${t < 1 ? (t * 100).toFixed(0) + ' cm' : t.toFixed(1) + ' m'}, ${(t * rho / 1000).toFixed(1)} t/m2`; }
for (const [n, s, rho, src] of mats) {
  console.log(`${n} [${src}]: widest drum ${(s * 1e6 / (rho * g) / 1000).toFixed(1)} km`);
  for (const [lab, R] of sizes) console.log(`  ${lab} (hull ${R} m): shield still ${wall(s, rho, R, qStill)}; shield on the ring ${wall(s, rho, R, qOn)}`);
}
// what the hull of the 100,000 module would weigh in each material, shield on the rings
const R = 2485, L = 2958, area = 2 * (2 * Math.PI * R * L + 2 * Math.PI * R * R);
console.log(`100,000 module hull area (two rings, caps included): ${(area / 1e6).toFixed(1)} km2`);
for (const [n, s, rho] of mats) { const left = s * 1e6 - rho * g * R; if (left <= 0) continue;
  console.log(`  ${n}: about ${(qOn * R / left * rho * area / 1e9).toFixed(0)} million t`); }
