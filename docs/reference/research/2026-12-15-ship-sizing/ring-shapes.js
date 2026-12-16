// Why drums are about as long as their radius: shield (and hull) per m2 of floor, by shape (2026-12-16).
const g = 9.80665, PI = Math.PI, FLOOR = 50000 * 950 / 0.94 * 0.94; // ~47.5 km2 of drum floor for 50,000 homes
const air = 1.2; // kg/m3 at sea level
function drum(R) { const L = FLOOR / (2 * PI * R); const shield = 2 * PI * R * L + 2 * PI * R * R;
  return { R, L, LR: L / R, ratio: shield / FLOOR, airT: PI * R * R * L * air / FLOOR / 1000, rpm: 60 / (2 * PI) * Math.sqrt(g / R), cap: 2 * R }; }
for (const R of [1000, 2465, 3500, 5000, 10000]) { const d = drum(R);
  console.log(`drum R ${R} m: L ${d.L.toFixed(0)} m (L/R ${d.LR.toFixed(2)}${d.LR > 1.3 ? ', TOO LONG to spin stably' : ''}), shield ${d.ratio.toFixed(2)} m2 a m2 of floor, air ${d.airT.toFixed(2)} t a m2, ${d.rpm.toFixed(2)} rpm, end caps ${d.cap/1000} km across`); }
// a roofed band (floor W wide, walls h high, roof at r = R - h) and tubes side by side
for (const h of [50, 100, 300]) { const R = 5000, W = FLOOR / (2 * PI * R); console.log(`roofed band R 5,000 m, ${W.toFixed(0)} m wide, ${h} m high: shield ${(2 + 2 * h / W).toFixed(2)} m2 a m2, air ${(h * air / 1000).toFixed(2)} t a m2`); }
console.log(`tubes side by side (floor across the diameter): shield ${PI.toFixed(2)} m2 a m2 or more`);
// hull self-stress at R: rho g R against working stress
for (const [n, s, rho] of [['steel P700 /2', 350e6, 7850], ['carbon T700S /2', 1275e6, 1560]]) for (const R of [2485, 5020, 10020]) {
  const q = 101.3e3 + 3.974e3 * g, qs = q + 10e3 * g, self = rho * g * R;
  const t = (qq) => qq * R / (s - self);
  console.log(`${n} at hull R ${R}: own spin stress ${(self/1e6).toFixed(0)} MPa of ${s/1e6}; wall ${self >= s ? 'IMPOSSIBLE' : (t(q)*rho/1000).toFixed(2) + ' t/m2 (shield still), ' + (t(qs)*rho/1000).toFixed(2) + ' t/m2 (shield on)'}`);
}
