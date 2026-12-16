// A colony module of N homes a ring, drum shape L = 1.2 R (2026-12-16). node colony-any-size.js 500000
// (50000 for the 100,000 module; 7941 for the 1 km drum of 3.19). The radius steps by 5 m.
const g = 9.80665, PI = Math.PI, N = +process.argv[2] || 500000;
const CELL_AROUND = 34, CELL_ALONG = 21, PATH = 6, SHARED = 0.06;
const homes = (R, L) => Math.floor(Math.floor(2 * PI * R / (4 * CELL_AROUND + PATH)) * 4 * Math.floor((L - PATH) / (2 * CELL_ALONG + PATH)) * 2 * (1 - SHARED));
let R = 1000; while (homes(R, 1.2 * R) < N) R += 5;
const L = Math.ceil(1.2 * R), h = homes(R, L), w = Math.sqrt(g / R), Rh = R + 20, v = w * Rh;
console.log(`ring: R ${R} m, L ${L} m (${(2*R/1000).toFixed(1)} km across), ${h} homes, ${(60*w/(2*PI)).toFixed(2)} rpm, hull ${v.toFixed(0)} m/s, floor ${(2*PI*R*L/1e6).toFixed(0)} km2, circumference ${(2*PI*R/1000).toFixed(1)} km`);
console.log(`  walking Coriolis ${(2*w*1.4/g*100).toFixed(1)}% g; pair ${((2*L+80)/1000).toFixed(1)} km long`);
// air in a spinning drum: p(r) = p0 exp(-(w^2/2)(R^2 - r^2)/(Rs T)), Rs T = 287 x 288
const RsT = 287 * 288; const pAxis = Math.exp(-(w * w / 2) * R * R / RsT);
let airKg = 0; const n = 2000; for (let i = 0; i < n; i++) { const r = (i + 0.5) * R / n; airKg += 1.225 * Math.exp(-(w * w / 2) * (R * R - r * r) / RsT) * 2 * PI * r * (R / n) * L; }
console.log(`  air: pressure at the axis ${(pAxis*100).toFixed(0)}% of the floor's; air ${(airKg/1e12).toFixed(2)} Gt a ring, ${(airKg/1000/h).toFixed(0)} t a person`);
const q = 101.3e3 + 3.974e3 * g, qs = q + 10e3 * g;
for (const [n2, s, rho] of [['steel P700 /2', 350e6, 7850], ['aramid /2', 828e6, 1344], ['carbon T700S /2', 1275e6, 1560]]) {
  const self = rho * g * Rh, t = qq => qq * Rh / (s - self);
  console.log(`  ${n2}: own spin stress ${(self/1e6).toFixed(0)} of ${s/1e6} MPa; ${self >= s ? 'IMPOSSIBLE' : `wall ${(t(q)).toFixed(2)} m, ${(t(q)*rho/1000).toFixed(2)} t/m2 (shield still); ${(t(qs)).toFixed(2)} m, ${(t(qs)*rho/1000).toFixed(2)} t/m2 (shield on)`}`);
}
const cyl = 2 * PI * Rh * L, cap = PI * Rh * Rh, shieldOn = (cyl + 2 * cap) * 10 / 1e9; // Gt a ring
const pairLen = 2 * L + 80, Rs = Rh + 10, shieldStill = (2 * PI * Rs * pairLen + 2 * PI * Rs * Rs) * 10 / 1e9;
const floorGt = 2 * PI * R * L * 3.974 / 1e9;
console.log(`  module: floor+contents ${(2*floorGt).toFixed(1)} Gt; shield on rings ${(2*shieldOn).toFixed(1)} Gt (${(shieldOn*1e9/h).toFixed(0)} t a person), still shell ${shieldStill.toFixed(1)} Gt (${(shieldStill*1e9/(2*h)).toFixed(0)} t a person)`);
const E = m => 0.5 * m * 1e12 * v * v / 3.6e15; // TWh, m in Gt
console.log(`  spin energy a ring: bare ${E(floorGt).toFixed(1)} TWh, with shield ${E(floorGt + shieldOn).toFixed(0)} TWh`);
const k = 2 * h / 496;
const near = 11.4 * k / 1000, food = (10.9 + 15.6 + 0.5 + 0.57) * k / 1000;
console.log(`  power: near the star all-on ${near.toFixed(1)} GW, average ${(1.0*k/1000).toFixed(1)} GW; food under lamps ${food.toFixed(1)} GW (${Math.ceil(food*1000/77)} NuScale modules); radiators ${(food*1e6*6.2/1e6).toFixed(0)} km2`);
console.log(`  spin-up of both rings with shields at the near-star all-on power: ${(2*E(floorGt+shieldOn)*1000/near/24/30.4).toFixed(1)} months`);
const P = 2 * h; console.log(`  works: water ${(0.62*P/1e3).toFixed(0)}k t/yr from ${(5.5*P/1e6).toFixed(1)} to ${(10*P/1e6).toFixed(1)} Mt of rock; heat ${(0.14*P/1e3).toFixed(0)} to ${(0.27*P/1e3).toFixed(0)} MW; plastics ${(52.5*P/1e6).toFixed(0)}k t/yr`);
