// The train (2026-12-18): standard rings on a still spine between two still end discs.
// node train.js
//
// The ring is standard-ring.js's D: R 7,765 m, W 1,878 m (39 row pairs), 100,595 homes, 1.456 Gt.
// Between rings an 80 m gap (a 60 m hub station and two 10 m bearing gaps, as colony-module.js);
// a still COLLAR of 10 t/m2 water over every gap; a still DISC at each end, 30 m off the end ring,
// its rim 49 m inside the roof's crown so it can pass through a ring (the yard, below), with a SKIRT
// like a collar on its rim covering the end ring's outer edge wall.
const g = 9.80665, PI = Math.PI, rnd = Math.random;
const R = 7765, W = 1878, STACK = 20, Rh = R + STACK, CROWN = 66, HOMES = 100595, RING_T = 1.456e9; // t
const G = 80, D_GAP = 30, Rd = R - CROWN - 49, Rc = 1500;       // disc radius, its solid centre (judgement)
const DISC_T = 10 * PI * Rd * Rd + 0.15 * 10 * PI * Rd * Rd;     // water, plus a frame and machinery at 15% (judgement)
const COLLAR_W = G + 40, COLLAR_R = Rh + 10 + 15;                // over the gap with 20 m each side, 15 m outside the shield
const collarT = 10 * 2 * PI * COLLAR_R * COLLAR_W;
const f0 = x => Math.round(x).toLocaleString('en-US'), f1 = x => x.toFixed(1), f2 = x => x.toFixed(2), f3 = x => x.toPrecision(3);
const floorRing = 2 * PI * R * W, hullRing = 2 * PI * Rh * W, collarA = 2 * PI * COLLAR_R * COLLAR_W;

console.log(`disc: radius ${f0(Rd)} m, solid centre ${f0(Rc)} m (${((1 - (Rc / Rd) ** 2) * 100).toFixed(0)}% of its face clear water), ${f2(DISC_T / 1e9)} Gt; collar (and each disc's skirt) ${f1(collarT / 1e6)} Mt`);
for (const N of [2, 10, 20]) {
  const len = N * W + (N - 1) * G + 2 * (D_GAP + 60);
  const shieldA = N * hullRing + (N + 1) * collarA + 2 * PI * Rd * Rd;   // the hulls, N-1 collars and 2 skirts, 2 discs
  const mass = N * RING_T + (N + 1) * collarT + 2 * DISC_T;
  console.log(`\ntrain of ${N} rings: ${f0(N * HOMES)} homes, ${f1(len / 1000)} km long, ${f1(mass / 1e9)} Gt; shield ${f2(shieldA / (N * floorRing))} m2 a m2 of floor` +
    ` (a lone drum 1.84, a lone band 2.18: master plan 3.20.4, 3.21.7); discs ${f1(2 * DISC_T / mass * 100)}% of the mass`);
}

// For comparison: the same million homes as today's two 9,318 m rings (standard-ring.js C, 7.21 Gt each).
{ const Wc = 9318, hullC = 2 * PI * Rh * Wc, floorC = 2 * PI * R * Wc, shieldA = 2 * hullC + 3 * collarA + 2 * PI * Rd * Rd, mass = 2 * 7.21e9 + 3 * collarT + 2 * DISC_T;
  console.log(`\nthe 1,000,000 module as two 9,318 m rings with the same discs: ${f1(mass / 1e9)} Gt, shield ${f2(shieldA / (2 * floorC))} m2 a m2 of floor`); }

// MANOEUVRING: what pulls the train, and why the push must be tiny.
const N = 10, M = (N * RING_T + (N + 1) * collarT + 2 * DISC_T) * 1000;   // kg
console.log(`\n--- manoeuvring the 10-ring train, ${f1(M / 1e12)} Gt ---`);
for (const [lab, a] of [['0.02 g (3.14 routine)', 0.02 * g], ['0.001 g', 0.001 * g], ['1e-5 g', 1e-5 * g], ['1e-6 g', 1e-6 * g]]) {
  const F = M * a, spineA = F / 1275e6, ring = RING_T * 1000 * a;
  const row = [['electric, 30 km/s', 30e3], ['H2/O2, 4.4 km/s', 4.4e3]].map(([n, ve]) => `${n}: ${f3(F * ve / 2 / 1e12)} TW, ${f3(F / ve / 1000)} t/s`).join('; ');
  console.log(`${lab}: pull ${f3(F)} N; spine of carbon ${f0(spineA)} m2; each ring's bearing ${f3(ring / g / 1000)} t-force; drive ${row}`);
}
for (const ve of [30e3, 4.4e3]) { const dv = 10, mp = M * (1 - Math.exp(-dv / ve)); console.log(`10 m/s change at ${ve / 1000} km/s exhaust: ${f3(mp / 1000)} t of propellant, ${f3(0.5 * mp * ve * ve / 3.6e15)} TWh`); }
// Drum 1 at 3.14's 0.02 g (three cars, six 250 x 300 m rings, shield on: 58 Mt of water, 3.18.8; floors; S690QL hull 6.9 t/m2)
{ const r = 270, l = 300, hull = 6 * (2 * PI * r * l + 2 * PI * r * r) * 6.9, floors = 6 * 2 * PI * 250 * l * 3.974, m1 = (58e6 + hull + floors) * 1000;
  const F = m1 * 0.02 * g; console.log(`Drum 1, about ${f0(m1 / 1e9)} Mt, at 0.02 g: ${f3(F)} N; electric drive ${f3(F * 30e3 / 2 / 1e12)} TW (${f3(F / 30e3 / 1000)} t/s); chemical ${f3(F * 4.4e3 / 2 / 1e12)} TW (${f3(F / 4.4e3 / 1000)} t/s)`); }
// the disc advancing for the yard by jacking off the new ring: no propellant, momentum stays in the train
{ const md = DISC_T * 1000, step = W + G; console.log(`the disc steps ${f0(step)} m per ring; jacked off the spine at 1e-5 g it takes ${f1(2 * Math.sqrt(step / (1e-5 * g)) / 3600)} h, the train recoiling ${f1(step * md / (md + M - md))} m`); }

// TURNING: tracking the star (1 degree a day at 1 AU) and spinning up through the spine.
const w = Math.sqrt(g / R);
const Iring = RING_T * 1000 * Rh * Rh * 0.98;        // nearly all at the hull's radius (floor, shield, hull)
const Lring = Iring * w;
const wp = 2 * PI / (365.25 * 86400);
console.log(`\n--- turning ---\na ring's angular momentum ${f3(Lring)} kg m2/s; tracking the star ${f3(wp)} rad/s needs ${f3(Lring * wp)} N m a ring, carried by the spine to its counter-spinning neighbour`);
const Itrans = M * ((N * W + (N - 1) * G) ** 2) / 12, Lt = Itrans * wp;
console.log(`the whole train turning once a year as a body: ${f3(Itrans)} kg m2, ${f3(Lt)} N m s to start or stop it; at the disc rims (${f0(Rd)} m) that is ${f3(Lt / Rd / 30e3 / 1000)} t of propellant at 30 km/s`);
// a thin tube in torsion: wall t = T / (2 pi r^2 tau); a spine 150 m in radius, carbon at 100 MPa in shear (judgement)
for (const days of [30, 90]) { const T = Lring / (days * 86400), t = T / (2 * PI * 150 * 150 * 100e6);
  console.log(`spinning one ring up in ${days} days against a counter-spinning one: ${f3(T)} N m through the spine; a spine tube 150 m in radius needs a ${f0(t * 1000)} mm carbon wall, ${f0(2 * PI * 150 * t * 1560 / 1000)} t a metre`); }

// THE VIEW down the train: what the floor at the middle of each ring sees (cosine-weighted share of its sky).
function view(k, n = 2000000) {
  const z0 = (k - 0.5) * (W + G) - G / 2, zEnd = N * W + (N - 1) * G;   // ring k spans [(k-1)(W+G), (k-1)(W+G)+W]
  const zb = -D_GAP, zs = zEnd + D_GAP;
  const c = { own: 0, other: 0, gap: 0, bowClear: 0, bowSolid: 0, sternClear: 0, sternSolid: 0, rim: 0 };
  for (let i = 0; i < n; i++) {
    const u = rnd(), ph = 2 * PI * rnd(), sr = Math.sqrt(u); const dx = -Math.sqrt(1 - u), dy = sr * Math.cos(ph), dz = sr * Math.sin(ph);
    const t = 2 * R * (-dx) / (dx * dx + dy * dy), z = z0 + t * dz;
    if (z >= zb && z <= zs) { const j = Math.floor(z / (W + G)), s = z - j * (W + G);
      if (s > W && j < N - 1) { c.gap++; continue; } if (z < 0 || z > zEnd) { c.rim++; continue; }
      if (j === k - 1) c.own++; else c.other++; continue; }
    const zp = z < zb ? zb : zs, tp = (zp - z0) / dz, r = Math.hypot(R + tp * dx, tp * dy);
    const end = z < zb ? 'bow' : 'stern';
    if (r <= Rc) c[end + 'Solid']++; else if (r <= Rd) c[end + 'Clear']++; else c.rim++;
  }
  const out = Object.fromEntries(Object.entries(c).map(([a, b]) => [a, (b / n * 100).toFixed(1) + '%']));
  const elev = dzz => (Math.atan(R / Math.abs(dzz)) * 180 / PI).toFixed(0);
  return `ring ${k}: ${JSON.stringify(out)}; bow disc centre ${elev(z0 - zb)} deg up, stern ${elev(zs - z0)} deg up`;
}
console.log(`\n--- the view from the middle of each ring's floor, in a train of ${N} ---`);
for (const k of [1, 3, 5, 10]) console.log(view(k));
