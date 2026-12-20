// The train (2026-12-18, corrected the same day after an independent check): standard rings on a still
// spine between two still end discs. node train.js
//
// The ring is standard-ring.js's D: R 7,765 m, W 1,878 m (39 row pairs), 100,595 homes, 0.442 Gt, BARE
// since 2026-12-19 (no water shield on its hull: master plan question 31; the first version's shielded
// ring was 1.456 Gt). The discs, skirts and collars keep their 10 t/m2 of water.
// Since 2026-12-19 they hold none either (master plan 1.16), and the collars and skirts are gone: this
// script keeps design B's water as its record; shield-depth.js has the trains with no water (5.0 Gt for ten).
// Between rings an 80 m gap (a 60 m hub station and two 10 m bearing gaps, as colony-module.js);
// a still COLLAR of 10 t/m2 water over every gap; a still DISC at each end, 30 m off the end ring.
//
// The disc's own rim stands 49 m inside the roof's crown (7,650 m) so the yard can build a ring round it.
// The correction: that alone left an annulus open at each end (ends.js), so the disc's face carries a
// still annulus of clear water out to 7,820 m, joined to a SKIRT like a collar that reaches 120 m back
// over the end ring. Disc, annulus and skirt are one still cup, a tunnel-boring machine's shield; the yard
// builds each slice behind the face, inside the skirt. Collars are 120 m wide, 20 m over each ring: with the
// first version's shielded rings ends.js found lines slipping along the standoff past a 20 m overlap and
// widened them to 200 m, but with bare rings that leak is about 0.5 mSv a year against the floors' 30 to
// 110, not worth 39 Mt more water a collar (ends.js, 2026-12-19).
const g = 9.80665, PI = Math.PI, rnd = Math.random;
const R = 7765, W = 1878, STACK = 20, Rh = R + STACK, CROWN = 66, HOMES = 100595, RING_T = 0.4422e9; // t
const G = 80, D_GAP = 30, Rd = R - CROWN - 49, Rc = 1500;        // the disc's rim, its solid centre (judgement)
const COLLAR_R = Rh + 10 + 15, COLLAR_W = G + 2 * 20, SKIRT_W = 120; // 25 m outside the hull, where the first version's shield stood; 20 m over each ring (ends.js)
const R_FACE = COLLAR_R + 10;                                     // the disc's face with its closure, over the skirt's water
const DISC_T = 1.15 * 10 * PI * R_FACE ** 2;                      // water, plus a frame and machinery at 15% (judgement)
const ANNULUS_T = 10 * PI * (R_FACE ** 2 - Rd ** 2);
const collarT = 10 * 2 * PI * (COLLAR_R + 5) * COLLAR_W, skirtT = 10 * 2 * PI * (COLLAR_R + 5) * SKIRT_W;
const f0 = x => Math.round(x).toLocaleString('en-US'), f1 = x => x.toFixed(1), f2 = x => x.toFixed(2), f3 = x => x.toPrecision(3);
const floorRing = 2 * PI * R * W, hullRing = 2 * PI * Rh * W, collarA = collarT / 10, skirtA = skirtT / 10;
const trainT = n => n * RING_T + (n - 1) * collarT + 2 * skirtT + 2 * DISC_T;

console.log(`disc: rim ${f0(Rd)} m, face with its closure ${f0(R_FACE)} m (the annulus ${f1(ANNULUS_T / 1e6)} Mt of water), solid centre ${f0(Rc)} m ` +
  `(${((1 - (Rc / R_FACE) ** 2) * 100).toFixed(0)}% of its face clear water), ${f2(DISC_T / 1e9)} Gt; a collar ${f1(collarT / 1e6)} Mt, a skirt ${f1(skirtT / 1e6)} Mt`);
for (const N of [2, 10, 20]) {
  const len = N * W + (N - 1) * G + 2 * (D_GAP + 60);
  const shieldA = (N - 1) * collarA + 2 * skirtA + 2 * PI * R_FACE * R_FACE;   // the rings are bare
  const mass = trainT(N);
  console.log(`\ntrain of ${N} rings: ${f0(N * HOMES)} homes, ${f1(len / 1000)} km long, ${f1(mass / 1e9)} Gt; shield ${f2(shieldA / (N * floorRing))} m2 a m2 of floor` +
    ` (a lone drum 1.84, a lone band 2.18: master plan 3.20.4, 3.21.7); discs ${f1(2 * DISC_T / mass * 100)}% of the mass`);
}

// For comparison: the same million homes as today's two 9,318 m rings (standard-ring.js C, bare, 2.18 Gt each).
{ const Wc = 9318, floorC = 2 * PI * R * Wc, shieldA = collarA + 2 * skirtA + 2 * PI * R_FACE ** 2, mass = 2 * 2.18e9 + collarT + 2 * skirtT + 2 * DISC_T;
  console.log(`\nthe 1,000,000 module as two 9,318 m rings with the same discs: ${f1(mass / 1e9)} Gt, shield ${f2(shieldA / (2 * floorC))} m2 a m2 of floor`); }

// MANOEUVRING: what pulls the train, and why the push must be tiny.
const N = 10, M = trainT(N) * 1000;   // kg
console.log(`\n--- manoeuvring the 10-ring train, ${f1(M / 1e12)} Gt ---`);
for (const [lab, a] of [['0.02 g (3.14 routine)', 0.02 * g], ['0.001 g', 0.001 * g], ['1e-5 g', 1e-5 * g], ['1e-6 g', 1e-6 * g]]) {
  const F = M * a, spineA = F / 1275e6, ring = RING_T * 1000 * a;
  const row = [['electric, 30 km/s', 30e3], ['H2/O2, 4.4 km/s', 4.4e3]].map(([n, ve]) => `${n}: ${f3(F * ve / 2 / 1e12)} TW of jet power, ${f3(F / ve / 1000)} t/s`).join('; ');
  console.log(`${lab}: pull ${f3(F)} N; spine of carbon ${f0(spineA)} m2; each ring's bearing ${f3(ring / g / 1000)} t-force; drive ${row}`);
}
// What the fleet can power. The largest plant the fleet has is the yard: the bare ring D in a one-year leg
// averages 0.79 TW (build-pace.js; the shielded ring asked 2.58). The drive borrows it while the yard idles. Electric thrusters turn about 60% of
// their power into jet power (judgement); F = 2 eta P / ve.
const P_YARD = 0.79e12, ETA = 0.6, VE = 30e3;
for (const [lab, m] of [['the 10-ring train', M], ['a colony module (2 rings)', trainT(2) * 1000]]) {
  const F = 2 * ETA * P_YARD / VE, a = F / m;
  console.log(`${lab} on the yard's ${f2(P_YARD / 1e12)} TW at ${VE / 1000} km/s: ${f3(a / g)} g, ${f3(F / VE / 1000)} t/s of propellant (${f0(F / VE * 86400 / 1000)} t a day); ` +
    `each ring's bearing ${f3(RING_T * 1000 * a / g / 1000)} t-force; the floor leans ${f3(Math.atan(a / g) * 180 / PI)} degrees; a 10 m/s change takes ${f1(10 / a / 86400)} days`);
}
// The same thrust from chemical propellant made from water: H2 at about 55 kWh/kg (B F25), 1/9 of the water's mass.
{ const F = M * 1e-6 * g, mdot = F / 4.4e3; console.log(`1e-6 g chemical: ${f1(mdot / 1000)} t/s, ${f1(mdot * 86400 / 1e9)} Mt a day of water, and ${f2(mdot * (55 / 9) * 3.6e6 / 1e12)} TW to split it`); }
for (const ve of [30e3, 4.4e3]) { const dv = 10, mp = M * (1 - Math.exp(-dv / ve)); console.log(`10 m/s change at ${ve / 1000} km/s exhaust: ${f3(mp / 1000)} t of propellant, ${f3(0.5 * mp * ve * ve / 3.6e15)} TWh of jet energy`); }
// Drum 1 at 3.14's 0.02 g (three cars, six 250 x 300 m rings, shield on: 58 Mt of water, 3.18.8; floors; S690QL hull 6.9 t/m2)
{ const r = 270, l = 300, hull = 6 * (2 * PI * r * l + 2 * PI * r * r) * 6.9, floors = 6 * 2 * PI * 250 * l * 3.974, m1 = (58e6 + hull + floors) * 1000;
  const F = m1 * 0.02 * g; console.log(`Drum 1, about ${f0(m1 / 1e9)} Mt, at 0.02 g: ${f3(F)} N; electric drive ${f3(F * 30e3 / 2 / 1e12)} TW (${f3(F / 30e3 / 1000)} t/s); chemical ${f3(F * 4.4e3 / 2 / 1e12)} TW (${f3(F / 4.4e3 / 1000)} t/s)`); }
// the disc advancing for the yard by jacking off the new ring: no propellant, momentum stays in the train
{ const md = DISC_T * 1000, step = W + G, a = 1e-5 * g, F = md * a, vmax = Math.sqrt(a * step);
  console.log(`the disc steps ${f0(step)} m per ring; jacked off the spine at 1e-5 g it takes ${f1(2 * Math.sqrt(step / a) / 3600)} h, the jacks peaking at ${f0(F * vmax / 1e6)} MW, the train recoiling ${f1(step * md / M)} m`); }

// TURNING: tracking the star (1 degree a day at 1 AU) and spinning up through the spine.
const w = Math.sqrt(g / R);
const Iring = RING_T * 1000 * Rh * Rh * 0.98;        // nearly all near the hull's radius (floor, hull)
const Lring = Iring * w;
const wp = 2 * PI / (365.25 * 86400);
console.log(`\n--- turning ---\na ring's angular momentum ${f3(Lring)} kg m2/s; tracking the star ${f3(wp)} rad/s needs ${f3(Lring * wp)} N m a ring, carried by the spine to its counter-spinning neighbour`);
// The train turning end over end: the rings and collars as a thin shell (radius and length both count),
// the discs at the ends (corrected: the first version took a thin rod, M L^2 / 12).
{ const Lr = N * W + (N - 1) * G, mr = (N * RING_T + (N - 1) * collarT + 2 * skirtT) * 1000, md = DISC_T * 1000, zd = Lr / 2 + D_GAP;
  const Itrans = mr * (Rh * Rh / 2 + Lr * Lr / 12) + 2 * md * (R_FACE * R_FACE / 4 + zd * zd), Irod = M * Lr * Lr / 12, Lt = Itrans * wp;
  console.log(`the whole train turning once a year as a body: ${f3(Itrans)} kg m2 (a thin rod would give ${f3(Irod)}), ${f3(Lt)} N m s to start or stop it; at the disc rims (${f0(R_FACE)} m) that is ${f0(Lt / R_FACE / 30e3 / 1000)} t of propellant at 30 km/s`); }
// a thin tube in torsion: wall t = T / (2 pi r^2 tau); a spine 150 m in radius, carbon at 100 MPa in shear (judgement)
for (const days of [30, 90]) { const T = Lring / (days * 86400), t = T / (2 * PI * 150 * 150 * 100e6);
  console.log(`spinning one ring up in ${days} days against a counter-spinning one: ${f3(T)} N m through the spine; a spine tube 150 m in radius needs a ${f0(t * 1000)} mm carbon wall, ${f0(2 * PI * 150 * t * 1560 / 1000)} t a metre`); }

// THE VIEW down the train: what the floor at the middle of each ring sees (cosine-weighted share of its sky).
// Every line ends on something: the ring's own far side, another ring, a collar or skirt (clear water over a
// gap), or a disc's face (its clear water, its annulus, or its solid centre). The columns add to 100%.
function view(k, n = 2000000) {
  const z0 = (k - 0.5) * (W + G) - G / 2, zEnd = N * W + (N - 1) * G;   // ring k spans [(k-1)(W+G), (k-1)(W+G)+W]
  const zb = -D_GAP, zs = zEnd + D_GAP;
  const c = { own: 0, other: 0, collars: 0, bowClear: 0, bowSolid: 0, sternClear: 0, sternSolid: 0, open: 0 };
  for (let i = 0; i < n; i++) {
    const u = rnd(), ph = 2 * PI * rnd(), sr = Math.sqrt(u); const dx = -Math.sqrt(1 - u), dy = sr * Math.cos(ph), dz = sr * Math.sin(ph);
    const t = 2 * R * (-dx) / (dx * dx + dy * dy), z = z0 + t * dz;
    if (z >= zb && z <= zs) { const j = Math.floor(z / (W + G)), s = z - j * (W + G);
      if (z < 0 || z > zEnd || s > W) { c.collars++; continue; }        // a gap, or the end gap under a skirt
      if (j === k - 1) c.own++; else c.other++; continue; }
    const zp = z < zb ? zb : zs, tp = (zp - z0) / dz, r = Math.hypot(R + tp * dx, tp * dy);
    const end = z < zb ? 'bow' : 'stern';
    if (r <= Rc) c[end + 'Solid']++; else if (r <= R_FACE) c[end + 'Clear']++; else c.open++;
  }
  const pc = x => (x / n * 100).toFixed(1) + '%', sum = Object.values(c).reduce((a, b) => a + b, 0);
  const elev = dzz => (Math.atan(R / Math.abs(dzz)) * 180 / PI).toFixed(0);
  return `ring ${k}: own ${pc(c.own)}, other rings ${pc(c.other)}, collars and skirts ${pc(c.collars)}, bow disc ${pc(c.bowClear)} clear + ${pc(c.bowSolid)} solid, ` +
    `stern disc ${pc(c.sternClear)} clear + ${pc(c.sternSolid)} solid, open ${pc(c.open)} (sum ${pc(sum)}); bow disc centre ${elev(z0 - zb)} deg up, stern ${elev(zs - z0)} deg up`;
}
console.log(`\n--- the view from the middle of each ring's floor, in a train of ${N} ---`);
for (const k of [1, 3, 5, 10]) console.log(view(k));
