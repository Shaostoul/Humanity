// Still homes and the hub on the discs' space-facing side (2026-12-18): the dose behind their windows,
// the window kinds, getting there from a ring, and weightlessness. node still-homes.js
const PI = Math.PI, g = 9.80665;
const f0 = x => Math.round(x).toLocaleString('en-US'), f1 = x => x.toFixed(1), f2 = x => x.toFixed(2), f3 = x => x.toPrecision(3);

// The open-sky dose: MSL's RAD measured 1.84 mSv a day in cruise (JPL), the band-roof research's figure.
const DAY = 1.84e-3, HOUR_FULL = DAY / 24, YEAR_FULL = DAY * 365.25;   // Sv
console.log(`open sky: ${f0(HOUR_FULL * 1e6)} uSv an hour from the whole sky, ${f0(HOUR_FULL / 2 * 1e6)} from half; ${f2(YEAR_FULL)} Sv a year`);

// A bare window: its dose is the open sky's times its share of the whole sphere as seen from where people
// spend their time. A rectangle a x b seen square-on from d metres, from its centre's normal, subtends
// 4 asin(a b / sqrt((a^2 + 4 d^2)(b^2 + 4 d^2))) steradians (exact; the first version used A / d^2, which
// overstates a large window seen close).
const rectSr = (a, b, d) => 4 * Math.asin(a * b / Math.sqrt((a * a + 4 * d * d) * (b * b + 4 * d * d)));
const budget = 1e-3;   // what the windows may add in a year: the public limit (ICRP 103), on top of the 10 t/m2 walls' own
console.log('\n--- a bare window in a home ---');
for (const d of [3, 5]) for (const occ of [16 / 24, 8 / 24]) {
  const frac = budget / (YEAR_FULL * occ); let lo = 0, hi = 10; for (let i = 0; i < 60; i++) { const m = (lo + hi) / 2; (rectSr(m, m, d) / (4 * PI) > frac ? hi = m : lo = m); }
  console.log(`seen from ${d} m, ${f0(occ * 24)} h a day: at most ${f2(lo * lo)} m2 of bare window (a square) for 1 mSv a year`); }
for (const [lab, A, d] of [['a 3 x 2 m picture window seen from 3 m', 6, 3], ['a 1 x 1 m window seen from 3 m', 1, 3]]) {
  const [a, b] = A === 6 ? [3, 2] : [1, 1], frac = rectSr(a, b, d) / (4 * PI); console.log(`${lab}: ${f1(frac * 100)}% of the sphere, ${f1(frac * YEAR_FULL * (16 / 24) * 1000)} mSv a year at 16 h a day`); }

// Mirror-relay ("periscope") windows: a front-surface mirror outside, behind a dog-leg through the wall,
// so no straight line runs from space to the room. Cosmic rays do not turn corners; light does.
console.log(`\n--- mirror-relay window: two front-surface mirrors at 0.95 each (judgement) pass ${f0(0.95 ** 2 * 100)}% of the light in true colour; no straight path for a cosmic ray ---`);
// Clear-water window: 10 m of the disc's own water (Pope and Fry, via the band-roof research)
const ab = { 450: 0.0092, 550: 0.057, 650: 0.34, 700: 0.60 };   // absorption, 1/m
console.log(`clear-water window through 10 m: ${Object.entries(ab).map(([w, a]) => `${w} nm ${f0(Math.exp(-a * 10) * 100)}%`).join(', ')}`);

// The hub's dome: bare glass to half the sky, shuttered in storms. Hours a year a person may sit under it.
console.log('\n--- the hub\'s bare dome (half the sky) ---');
for (const h of [1, 2, 4]) console.log(`${h} h a week under it: ${f1(h * 52 * HOUR_FULL / 2 * 1000)} mSv a year`);
console.log(`a year's public limit is ${f0(1e-3 / (HOUR_FULL / 2))} hours under it`);

// Getting there: a spoke lift up from the floor, the transfer at the axis, the spine's rail to the disc.
const R = 7765, w = Math.sqrt(g / R), W = 1878, G = 80, N = 10;
console.log('\n--- getting from a ring to the stern disc ---');
for (const v of [5, 10, 20]) console.log(`spoke lift at ${v} m/s: ${f1(R / v / 60)} min, ${f1(2 * w * v / g * 100)}% of g sideways (the car's floor tilts to it), weight falling from 1 g to 0 on the way`);
// the spine's rail: accelerate at 0.1 g to a top speed, cruise, slow (judgement)
for (const k of [1, 5, 10]) { const dist = (N - k + 0.5) * (W + G) + 90; const a = 0.1 * g, vmax = 100;
  const tAcc = vmax / a, dAcc = vmax * vmax / a; const t = dist > dAcc ? 2 * tAcc + (dist - dAcc) / vmax : 2 * Math.sqrt(dist / a);
  console.log(`ring ${k} to the stern disc along the spine: ${f1(dist / 1000)} km, ${f1(t / 60)} min at 0.1 g to ${vmax} m/s; door to door with a 10 m/s lift and 3 min at the transfer, ${f0((t + R / 10 + 180) / 60)} min`); }
// the transfer car: the ring turns once in 177 s; at the axis a car matching it spins down in 30 s
console.log(`the transfer car at the axis spins its riders down from ${f2(60 * w / (2 * PI))} rpm in 30 s: ${f3(w / 30)} rad/s2, nothing a seated rider notices`);

// Weightlessness: NASA, about 1% of weight-bearing bone a month without countermeasures; crews exercise about 2 h a day.
console.log('\n--- weightless living ---');
for (const months of [1, 6, 12]) console.log(`${months} months weightless with no countermeasures: about ${months}% of weight-bearing bone lost (NASA's rough rule)`);
