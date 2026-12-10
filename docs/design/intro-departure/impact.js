// The departure intro's strike numbers, for docs/design/intro-departure.md (section 4, Appendix A).
//
// Usage (from the repo root), no dependencies:
//   node docs/design/intro-departure/impact.js > docs/design/intro-departure/impact-output.txt
//
// What this implements, so a reader can trust it:
// - Collins, G. S., Melosh, H. J. and Marcus, R. A. (2005), "Earth Impact Effects Program",
//   Meteoritics & Planetary Science 40(6):817-840: the equation numbers below are the paper's.
// - Collins and Melosh, "Errata and Improvements in Earth Impact Effects Program" (13 May 2013,
//   bound into the same PDF on the program's site): the corrected equation 20 (the pancake's drag
//   integral), the new complex-crater depth (0.294 Dfr^0.301 km) and the rim-wave rule (section 2.3).
// - Written from the paper, not ported from the program's code. Where the live program
//   (github.com/ImperialCollegeLondon/impact, impact.py, read 2026-12-09) differs, this script
//   follows the PAPER and prints the program's value beside it, so the difference is visible:
//     1. the fireball: no fireball (no heat pulse) unless the speed at the ground is at least
//        15 km/s (the paper, equation 32's paragraph; impact.py: `if velocity < 15`). Both agree;
//        it is listed because an earlier draft of the design missed it.
//     2. shaking within 60 km: the paper's eq 41a is Meff = M - 0.0238 r; the live code computes
//        M - 0.00238 r + 0.0658 (a dropped zero). The paper is followed.
//     3. air-blast arrival: the paper's eqs 62-63 integrate the shock speed; its eq 64 (and the
//        program) use r / 330 m/s, which runs late near a big source (at 250 m, about 60 s late at
//        the pad and 43 s late at Seattle: section 4 prints both). Eqs 62-63 are followed.
//     4. the rim wave: the 2013 errata put the largest wave at R_rw = 3 D_tc / 4; the live code
//        uses the whole diameter (4/3 too high). The errata are followed.
//     5. window damage: the paper's Table 4 says windows shatter at 6.9 kPa; the live program now
//        labels 1 kPa "Glass window damage" and 5 kPa "Glass windows shatter". Both are printed;
//        the design uses the live labels (the more cautious).
//     6. "dB": the program's 20 log10(p) is referenced to 1 Pa. Everyday decibels are referenced to
//        20 micropascals, so this script prints that (SPL), never the program's figure.
//     7. two entry constants (eq 8's 3/4 and eq 12's 4.07) are written as the paper prints them; the
//        code's forms are twice as large. Above the breakup height the difference moves the result
//        by less than one part in ten thousand for these bodies (printed as a check).
// - Global dust is NOT in the paper ("well beyond the scope of our simple program"). It follows
//   Dai and Timmermann 2025 (Science Advances 11, eadq5399): their dust is 1000 Tg for a 1 km body
//   on land, scaled by the cube of the diameter (their 100-400 Tg cases are 465, 586, 671 and 739 m),
//   and their peak global cooling of 1.6, 2.7, 3.4 and 4.0 C, fitted here as a power law.
// - Section 11, the fragments (added 2026-12-09): the pieces the main body sheds and the companions
//   travelling with it, through the same entry model (eqs 8 to 20). Checked against Chelyabinsk
//   (Popova and others, Science 342:1069, 2013: 19.8 m, 19.16 km/s, 18.3 degrees, fragmentation
//   "accelerated at 54 km", peak at 29.7 km; 90 kt radiated of about 590 kt). Lateral speeds from
//   Passey and Melosh 1980's dispersion equation as Foschini and others (arXiv:1810.07427, 2018)
//   quote it, with its factor C from 0.02 to 1.52, and Laurence and others 2007's rule (same
//   source) that only a piece under 0.16 of its parent's size leaves the parent's shock.
//   Ground pressure from a piece's airburst: the paper's eqs 55 to 58 (printed for the record) and
//   the live program's airburst fit (impact.py's air_blast, where eqs 55 and 56 stand commented out),
//   which the program links to Collins and others 2017 (MAPS 52:1542-1560); printed as "2017 fit".
//   That paper's full text refused automated reading on 2026-12-09: see the design's Appendix B.
// - Places are rounded coordinates (an assumption, good to about 0.1 km), distances by haversine.
// - Cross-checked on 2026-12-09 against an independent script written by a reviewing agent from
//   the same paper: see the design's Appendix A.
'use strict';

// ---------------------------------------------------------------- constants (the paper's)
const MT = 4.186e15;      // J per megaton of TNT
const KT = 4.186e12;      // J per kiloton
const H = 8000;           // atmospheric scale height, m
const RHO0 = 1;           // air density at the surface, kg/m3
const CD = 2;             // drag coefficient
const FP = 7;             // pancake factor: the swarm stops spreading at 7 times its first width
const G = 9.8;            // m/s2
const RE = 6371e3;        // Earth radius, m (geometry and ballistics)
const RE_TH = 6370e3;     // the program's radius in its thermal functions, m
const C0 = 330;           // sound speed, m/s
const P0 = 1e5;           // ambient pressure, Pa
const SIGMA = 5.67e-8;    // Stefan-Boltzmann
const ETA = 3e-3;         // luminous efficiency (the paper cites 1e-4 to 1e-2)
const TSTAR = 3000;       // fireball transparency temperature, K
const D2R = Math.PI / 180;

// ---------------------------------------------------------------- the inputs
const RHO_I = 3000;       // stony body, kg/m3 (the program's "dense rock")
const V0 = 17.5;          // km/s at the top of the air: the smallest round speed keeping 200 m and up above 15 km/s at the ground
const THETA = 45;         // degrees (the paper's most likely angle)
const RHO_T = 2500;       // sedimentary rock at the site, kg/m3
const SIZES = [150, 200, 250, 300, 350];
const RECOMMENDED = 250;

const SITE = { name: 'the strike (Silverdale, on the shore of Dyes Inlet)', ll: [47.6447, -122.6947] };
const PLACES = [
  ['Bremerton', 47.5673, -122.6326, 0],
  ['Poulsbo', 47.7359, -122.6465, 0],
  ['Port Orchard', 47.5404, -122.6363, 0],
  ['Bainbridge Island (Winslow)', 47.6262, -122.5212, 0],
  ['Seattle (downtown)', 47.6062, -122.3321, 0],
  ['Gig Harbor', 47.3293, -122.5801, 0],
  ['Tacoma', 47.2529, -122.4443, 0],
  ['Everett', 47.9790, -122.2021, 0],
  ['Port Townsend', 48.1170, -122.7604, 0],
  ['Olympia', 47.0379, -122.9007, 0],
  ['Port Angeles', 48.1181, -123.4307, 0],
  ['Mount Vernon', 48.4201, -122.3375, 0],
  ['Victoria, BC', 48.4284, -123.3656, 0],
  ['Centralia', 46.7162, -122.9543, 0],
  ['Aberdeen', 46.9754, -123.8157, 0],
  ['Bellingham', 48.7519, -122.4787, 0],
  ['Vancouver, BC', 49.2827, -123.1207, 0],
  ['Portland, OR', 45.5152, -122.6784, 0],
  ['THE PAD (Tolmie Peak summit)', 46.9582, -121.8773, 1.81],
  ['Mowich Lake', 46.9326, -121.8634, 1.505],
  ['Rainier summit', 46.8529, -121.7604, 4.392],
  ['Paradise', 46.7860, -121.7353, 1.65],
];
// The pad stands on Tolmie Peak's summit (USGS NED 10 m: 1,811 m at 46.9582 N, 121.8773 W). Not the
// ridge 0.56 km south-southeast of it: from there (ground about 1,589 m) the peak's own ridge stands
// about 19 degrees above level across the line to the strike and hides the whole fireball.
// The highest ground on the pad's line of sight near the site: SRTM 30 m samples along the line
// (opentopodata.org, dataset srtm30m, sampled 2026-12-09), the hills east of Dyes Inlet.
const RIDGE = { ll: [47.60242, -122.6443], elevKm: 0.115 };
// The skyline straight behind the strike: the Olympic Mountains' eastern front (SRTM samples on the
// line beyond the site, 2026-12-09). The Brothers and Mount Constance are higher but stand 7 to 12
// degrees to the left of the strike, outside the fireball's width, so they are not behind it.
const SKYLINE = [
  { name: 'eastern front, 1.23 km', ll: [47.9115, -123.0000], elevKm: 1.231 },
  { name: 'eastern front, 1.28 km', ll: [47.8883, -123.0417], elevKm: 1.279 },
];
const REFRACTION_K = 0.13; // standard terrestrial refraction coefficient (assumption)

// ---------------------------------------------------------------- helpers
const f = (x, n = 3) => (x === null || x === undefined || Number.isNaN(x)) ? '-' : Number(x).toPrecision(n);
const fx = (x, d = 1) => (x === null || x === undefined || Number.isNaN(x)) ? '-' : Number(x).toFixed(d);
const pad = (s, n) => String(s).padEnd(n);
const lpad = (s, n) => String(s).padStart(n);
function hav(a, b) { // km
  const h = Math.sin((b[0] - a[0]) * D2R / 2) ** 2 + Math.cos(a[0] * D2R) * Math.cos(b[0] * D2R) * Math.sin((b[1] - a[1]) * D2R / 2) ** 2;
  return 2 * RE / 1000 * Math.asin(Math.sqrt(h));
}
function bearing(a, b) { // degrees, from a toward b
  const p1 = a[0] * D2R, p2 = b[0] * D2R, dl = (b[1] - a[1]) * D2R;
  const y = Math.sin(dl) * Math.cos(p2), x = Math.cos(p1) * Math.sin(p2) - Math.sin(p1) * Math.cos(p2) * Math.cos(dl);
  return (Math.atan2(y, x) / D2R + 360) % 360;
}
function bisect(fn, lo, hi, n = 100) { // fn(lo) > 0 > fn(hi), or the reverse
  const slo = Math.sign(fn(lo));
  for (let i = 0; i < n; i++) { const mid = (lo + hi) / 2; if (Math.sign(fn(mid)) === slo) lo = mid; else hi = mid; }
  return (lo + hi) / 2;
}

// ---------------------------------------------------------------- entry (eqs 8 to 20, errata eq 20)
function entry(L, rhoI, v0kms, thetaDeg, codeConstants = false) {
  const s = Math.sin(thetaDeg * D2R), v0 = v0kms * 1000;
  const Y = 10 ** (2.107 + 0.0624 * Math.sqrt(rhoI));                       // eq 9, Pa
  const If = (codeConstants ? 8.1555 : 4.07) * CD * H * Y / (rhoI * L * v0 * v0 * s); // eq 12
  const k8 = codeConstants ? 1.5 : 0.75;                                     // eq 8's 3/4
  const vAt = z => v0 * Math.exp(-k8 * RHO0 * Math.exp(-z / H) * CD * H / (rhoI * L * s)); // eq 8
  if (If >= 1) { // reaches the ground intact
    const vT = Math.sqrt(2 * rhoI * L * G / (3 * RHO0 * CD));
    return { Y, If, intact: true, zstar: null, zb: 0, vi: Math.max(vAt(0), vT), disp: L };
  }
  const zstar = -H * (Math.log(Y / (RHO0 * v0 * v0)) + 1.308 - 0.314 * If - 1.303 * Math.sqrt(1 - If)); // eq 11
  const vstar = vAt(zstar);
  const rhoStar = RHO0 * Math.exp(-zstar / H);
  const l = L * s * Math.sqrt(rhoI / (CD * rhoStar));                        // eq 16
  const alpha = Math.sqrt(FP * FP - 1);
  const zb = zstar - 2 * H * Math.log(1 + (l / (2 * H)) * alpha);             // eq 18
  const Lz = z => L * Math.sqrt(1 + (2 * H / l) ** 2 * (Math.exp((zstar - z) / (2 * H)) - 1) ** 2); // eq 15
  const pref = 0.75 * CD * rhoStar / (rhoI * L ** 3 * s);                    // eq 17's coefficient
  let integral, numeric = null, vi, disp;
  if (zb > 0) { // airburst: eq 19
    integral = (l * L * L / 24) * alpha * (8 * (3 + alpha * alpha) + 3 * alpha * (l / H) * (2 + alpha * alpha));
    vi = vstar * Math.exp(-pref * integral);
    disp = FP * L;
  } else { // the swarm reaches the ground still spreading: errata eq 20
    const e1 = Math.exp(zstar / H), e2 = Math.exp(2 * zstar / H), e32 = Math.exp(3 * zstar / (2 * H));
    integral = (H ** 3 * L * L / (3 * l * l)) * (3 * (4 + (l / H) ** 2) * e1 + 6 * e2 - 16 * e32 - 3 * (l / H) ** 2 - 2);
    // the same integral by brute force, as a check on the closed form
    let acc = 0; const N = 200000, dz = zstar / N;
    for (let i = 0; i < N; i++) { const z = (i + 0.5) * dz; acc += Math.exp((zstar - z) / H) * Lz(z) ** 2 * dz; }
    numeric = acc;
    vi = vstar * Math.exp(-pref * integral);
    disp = Lz(0);
  }
  return { Y, If, intact: false, zstar, vstar, l, zb, vi, disp, integral, numeric };
}

// ---------------------------------------------------------------- one scenario
function scenario(L, v0 = V0) {
  const m = Math.PI / 6 * L ** 3 * RHO_I;
  const E0 = 0.5 * m * (v0 * 1000) ** 2;
  const en = entry(L, RHO_I, v0, THETA);
  const enCode = entry(L, RHO_I, v0, THETA, true);
  const vi = en.vi, E = 0.5 * m * vi * vi, Emt = E / MT;
  const Eatm = E0 - E, Eblast = Math.max(Eatm, E) / KT; // kt; the program's ground-impact rule
  const s = Math.sin(THETA * D2R);
  // crater: eq 21 (as the paper prints it), eq 27 (complex), errata depth
  let Dtc = 1.161 * Math.cbrt(RHO_I / RHO_T) * L ** 0.78 * vi ** 0.44 * G ** -0.22 * Math.cbrt(s);
  const field = en.disp >= Dtc; if (field) Dtc /= 2;
  const complex = 1.25 * Dtc >= 3200;
  const Dfr = complex ? 1.17 * Dtc ** 1.13 / 3200 ** 0.13 : 1.25 * Dtc;
  const dfr = complex ? 294 * (Dfr / 1000) ** 0.301 : null; // m (errata eq 9); simple craters not needed here
  // recurrence: the live program's fit (Bland and Artemieva 2006), and the paper's eq 3
  let recCode = m < 1.7e10 ? 10 ** -4.739 * m ** 0.926 : (m < 3.3e12 ? 10 ** 0.922 * m ** 0.373 : 10 ** -0.086 * m ** 0.454);
  recCode = Math.max(recCode, 110 * (E0 / MT) ** 0.77);
  const recPaper = 109 * (E0 / MT) ** 0.78;
  // fireball: eqs 32, 33, 35 -- only if vi >= 15 km/s
  const fireball = vi >= 15000;
  const Rf = 0.002 * Math.cbrt(E), Tt = Rf / vi;
  const tau = ETA * E / (2 * Math.PI * Rf * Rf * SIGMA * TSTAR ** 4);
  // visible fraction of the fireball when its lowest h metres are hidden (eq 36)
  const fVis = h => { if (h <= 0) return 1; if (h >= Rf) return 0; const d = Math.acos(h / Rf); return 2 / Math.PI * (d - (h / Rf) * Math.sin(d)); };
  const curveDrop = rkm => (1 - Math.cos(rkm * 1000 / RE_TH)) * RE_TH;     // eq 37, m
  // exposure at slant range r with hidden height h (eq 34 times eq 36)
  const exposure = (rKm, hHidden) => fireball ? fVis(hHidden) * ETA * E / (2 * Math.PI * (rKm * 1000) ** 2) : 0;
  const groundExposure = rKm => exposure(rKm, curveDrop(rKm));
  const thr = mj => mj * 1e6 * Emt ** (1 / 6);                               // eq 39, Table 1
  const thermalRadius = mj => fireball ? bisect(r => groundExposure(r) - thr(mj), 0.1, 3000) : null;
  // seismic: eqs 40, 41a-c, 42; Table 2
  const M = 0.67 * Math.log10(E) - 5.87;
  const Meff = r => r < 60 ? M - 0.0238 * r : (r < 700 ? M - 0.0048 * r - 1.1644 : M - 1.66 * Math.log10(r / (RE / 1000) / D2R) - 6.399);
  const MeffCode = r => r < 60 ? M - (0.00238 * r + 1.3342) + 1.4 : (r < 700 ? M - (0.0048 * r + 2.5644) + 1.4 : NaN);
  // ejecta: eq 47 thickness, eqs 49-52 arrival (45 degrees), eq 53 fragment; the 200 Mt rule
  const ejectaBlocked = r => Emt < 200 && r * 1000 > Rf;
  const ejThickness = r => Dtc ** 4 / (112 * (r * 1000) ** 3);              // m
  const ejArrival = r => {
    const phi = r * 1000 / (2 * RE), t = Math.tan(phi);
    const X = 2 * t / (1 + t), e = -Math.sqrt(0.5 * (X - 1) ** 2 + 0.5), a = X * RE / (2 * (1 - e * e));
    return 2 * a ** 1.5 / Math.sqrt(G * RE * RE) * (2 * Math.atan(Math.sqrt((1 - e) / (1 + e)) * Math.tan(phi / 2)) - e * Math.sqrt(1 - e * e) * Math.sin(phi) / (1 + e * Math.cos(phi)));
  };
  const ejFragment = r => { const half = Dfr / 2000; return 2400 * half ** -1.62 * (half / r) ** 2.65; }; // m
  // air blast: eq 54 (ground burst), eq 59 wind, eqs 62-63 arrival
  const sf = Math.cbrt(Eblast);
  const pBlast = r => { const r1 = r * 1000 / sf; return 75000 * 290 / (4 * r1) * (1 + 3 * (290 / r1) ** 1.3); };
  const wind = p => 5 * p / (7 * P0) * C0 / Math.sqrt(1 + 6 * p / (7 * P0));
  const U = r => C0 * Math.sqrt(1 + 6 * pBlast(r) / (7 * P0));
  const arrival = rKm => { // integrate dr / U from 1 m, on a log grid (the first metre adds microseconds)
    const a = Math.log(1e-3), b = Math.log(rKm), N = 20000, du = (b - a) / N; let t = 0;
    for (let i = 0; i < N; i++) { const r = Math.exp(a + (i + 0.5) * du); t += r * 1000 * du / U(r); }
    return t;
  };
  const blastRadius = p => bisect(r => pBlast(r) - p, 0.05, 5000);
  const ringAt = t => bisect(r => arrival(r) - t, 0.05, 2000, 60);
  // water: the paper's water cavity, errata 2.3 rim wave
  const Dw = 1.88 * Math.cbrt(m / 1000) * (1.61 * G * L / (vi * vi)) ** -0.22 * Math.cbrt(s);
  const wave = (depth, rKm) => { const A = Math.min(Dw / 14.1, depth), Rrw = 0.75 * Dw / 1000; return rKm > Rrw ? A * Rrw / rKm : null; };
  const waveCode = (depth, rKm) => Math.min(0.07 * Dw, depth) * (Dw / 1000) / rKm;
  const waveTimes = (depth, rKm) => { // errata eqs 21-22, seconds
    const A = Math.min(Dw / 14.1, depth), r = rKm * 1000;
    const tmin = r / Math.min(Math.sqrt(1.56 * Dw * (1 + 39.5 * (A / Dw) ** 2)), Math.sqrt(9.8 * depth) * (1 + A / (2 * depth)));
    const tmax = r / Math.sqrt(1.56 * Dw * Math.tanh(6.28 * depth / Dw));
    return [tmin, tmax];
  };
  // global dust (Dai and Timmermann 2025 rule)
  const dustTg = 1000 * (L / 1000) ** 3;
  return { L, m, E0, E, Emt, Eatm, Eblast, en, enCode, vi, Dtc, field, complex, Dfr, dfr, recCode, recPaper, fireball, Rf, Tt, tau,
    fVis, exposure, groundExposure, thr, thermalRadius, M, Meff, MeffCode, ejectaBlocked, ejThickness, ejArrival, ejFragment,
    pBlast, wind, arrival, blastRadius, ringAt, Dw, wave, waveCode, waveTimes, dustTg };
}

function mmi(me) { // Table 2
  if (me >= 9) return 'XII'; if (me >= 8) return 'X-XI'; if (me >= 7) return 'IX-X'; if (me >= 6) return 'VII-VIII';
  if (me >= 5) return 'VI-VII'; if (me >= 4) return 'IV-V'; if (me >= 3) return 'III-IV'; if (me >= 2) return 'I-II'; if (me >= 1) return 'I'; return '-';
}

// Dai and Timmermann 2025 peak global cooling, fitted as cooling = a * Tg^b (least squares in logs)
const DAI = [[100, 1.6], [200, 2.7], [300, 3.4], [400, 4.0]];
const FIT = (() => {
  const xs = DAI.map(p => Math.log(p[0])), ys = DAI.map(p => Math.log(p[1]));
  const mx = xs.reduce((a, b) => a + b) / 4, my = ys.reduce((a, b) => a + b) / 4;
  let sxy = 0, sxx = 0; for (let i = 0; i < 4; i++) { sxy += (xs[i] - mx) * (ys[i] - my); sxx += (xs[i] - mx) ** 2; }
  const b = sxy / sxx, a = Math.exp(my - b * mx);
  return { a, b, cool: tg => a * tg ** b, tgFor: c => (c / a) ** (1 / b) };
})();
const PINATUBO_C = 0.5;

// ================================================================= output
const out = [];
const p = (...a) => out.push(a.join(' '));
const places = PLACES.map(([name, lat, lon, hKm]) => ({ name, ll: [lat, lon], hKm, d: hav(SITE.ll, [lat, lon]), brg: bearing([lat, lon], SITE.ll) }));
const PAD = places.find(x => x.name.startsWith('THE PAD'));
const slant = pl => Math.hypot(pl.d, pl.hKm);

p('Departure intro: strike numbers. Collins, Melosh and Marcus 2005 with the 2013 errata.');
p(`Inputs: stony body ${RHO_I} kg/m3, ${V0} km/s at the top of the air, ${THETA} degrees, sedimentary target ${RHO_T} kg/m3.`);
p('Live-program differences are printed as "code"; the design follows the paper (see the header).');
p('');

p('== 1. The speed: the fireball needs at least 15 km/s at the ground (eq 32 paragraph)');
for (const L of SIZES) {
  const vmin = bisect(v => entry(L, RHO_I, v, THETA).vi - 15000, 12, 40);
  p(`  ${lpad(L, 3)} m: minimum entry speed for a fireball ${f(vmin, 4)} km/s; at ${V0} km/s it reaches the ground at ${f(entry(L, RHO_I, V0, THETA).vi / 1000, 4)} km/s; at 17 km/s, ${f(entry(L, RHO_I, 17, THETA).vi / 1000, 4)} km/s`);
}
p('');

const S = {};
for (const L of SIZES) S[L] = scenario(L);

p('== 2. Each size at the inputs');
for (const L of SIZES) {
  const s = S[L], en = s.en;
  p(`-- ${L} m: mass ${s.m.toExponential(3)} kg; energy at entry ${f(s.E0 / MT, 4)} Mt, at the ground ${f(s.Emt, 4)} Mt (${fx(100 * s.E / s.E0, 0)}%); speed at the ground ${f(s.vi / 1000, 4)} km/s (code constants: ${f(s.enCode.vi / 1000, 6)} vs paper ${f(s.vi / 1000, 6)})`);
  p(`   entry: strength ${en.Y.toExponential(3)} Pa, If ${en.If.toExponential(2)}, breakup at ${fx(en.zstar / 1000, 1)} km (${fx(en.zstar / s.vi / Math.sin(THETA * D2R), 1)} s before the strike), swarm ${fx(en.disp, 0)} m wide at the ground; eq 20 closed form vs brute force: ${en.numeric ? (100 * (en.integral / en.numeric - 1)).toExponential(1) + '%' : '-'}`);
  p(`   crater: transient ${fx(s.Dtc, 0)} m, final ${fx(s.Dfr, 0)} m (${s.complex ? 'complex' : 'simple'}${s.field ? ', crater field' : ''}), depth ${fx(s.dfr, 0)} m (errata)`);
  p(`   once in: ${f(s.recCode, 2)} years (the program's fit), ${f(s.recPaper, 2)} years (the paper's eq 3)`);
  if (s.fireball) {
    p(`   fireball: radius ${fx(s.Rf, 0)} m, peak ${fx(s.Tt, 2)} s after contact, glow ${fx(s.tau, 1)} s`);
    p(`   heat radii (the program's ground values): clothing ${fx(s.thermalRadius(1.0), 0)} km, 3rd-degree burns ${fx(s.thermalRadius(0.42), 0)} km, 2nd ${fx(s.thermalRadius(0.25), 0)} km, 1st ${fx(s.thermalRadius(0.13), 0)} km, dry grass ${fx(s.thermalRadius(0.38), 0)} km, deciduous trees ${fx(s.thermalRadius(0.25), 0)} km`);
  } else {
    p(`   fireball: NONE (ground speed under 15 km/s): no heat pulse, no fires from heat`);
  }
  p(`   magnitude ${fx(s.M, 2)}`);
  p(`   blast radii: 1 kPa (code: window damage) ${fx(s.blastRadius(1000), 0)} km; 5 kPa (code: windows shatter) ${fx(s.blastRadius(5000), 0)} km; 6.9 kPa (paper Table 4: windows shatter) ${fx(s.blastRadius(6900), 0)} km; 20 kPa (code: wood frame collapse) ${fx(s.blastRadius(20000), 0)} km; 26.8 kPa (paper Table 4: wood frame collapse) ${fx(s.blastRadius(26800), 0)} km`);
  p(`   ejecta: ${s.Emt < 200 ? 'under 200 Mt at the ground: the program says most ejecta beyond the fireball is blocked by the air' : 'over 200 Mt: ejecta flies beyond the fireball'}`);
  p(`   global dust ${f(s.dustTg, 3)} Tg; peak cooling by the fit ${f(FIT.cool(s.dustTg), 2)} C; energy at entry ${f(s.E0 / MT, 3)} Mt vs Toon 1997's 1e4 Mt line for global water vapour and ozone effects`);
}
p('');

p('== 3. At the pad, ' + fx(PAD.d, 1) + ' km away, ' + PAD.hKm + ' km up, bearing to the strike ' + fx(PAD.brg, 0) + ' degrees');
// the hidden base of the fireball behind the ridge east of Dyes Inlet
function hiddenAtSite(k) {
  const Reff = RE / 1000 / (1 - k), xr = hav(PAD.ll, RIDGE.ll), D = PAD.d;
  const a = (RIDGE.elevKm - PAD.hKm - xr * xr / (2 * Reff)) / xr;
  return PAD.hKm + a * D + D * D / (2 * Reff); // km above sea level at the site
}
const hid0 = hiddenAtSite(0), hidK = hiddenAtSite(REFRACTION_K);
p(`  ridge at ${RIDGE.ll.join(', ')} (${RIDGE.elevKm * 1000} m, ${fx(hav(PAD.ll, RIDGE.ll), 1)} km from the pad, ${fx(hav(RIDGE.ll, SITE.ll), 1)} km from the site) hides the lowest ${fx(hid0 * 1000, 0)} m at the site (${fx(hidK * 1000, 0)} m with refraction)`);
for (const L of SIZES) {
  const s = S[L], r = slant(PAD);
  const phi = s.exposure(r, hid0 * 1000);
  const line = [`  ${lpad(L, 3)} m:`];
  if (s.fireball) line.push(`heat ${fx(phi / 1000, 1)} kJ/m2 (visible ${fx(100 * s.fVis(hid0 * 1000), 1)}%) over ${fx(s.tau, 0)} s = ${fx(phi / s.tau / 1000, 2)} kW/m2; 1st-degree needs ${fx(s.thr(0.13) / 1000, 0)} kJ/m2 (${fx(100 * phi / s.thr(0.13), 0)}%);`);
  else line.push('no fireball, no heat;');
  const me = s.Meff(PAD.d);
  line.push(`shaking ${mmi(me)} (Meff ${fx(me, 2)}) at ${fx(PAD.d / 5, 0)} s;`);
  if (s.ejectaBlocked(PAD.d)) line.push('ejecta blocked by the air;');
  else line.push(`ejecta bulk (45 deg) at ${fx(s.ejArrival(PAD.d), 0)} s, ${fx(s.ejThickness(PAD.d) * 1000, 2)} mm, stones ${fx(s.ejFragment(PAD.d) * 1000, 1)} mm;`);
  const pb = s.pBlast(PAD.d);
  line.push(`blast ${fx(pb / 1000, 2)} kPa, wind ${fx(s.wind(pb), 1)} m/s, arrives ${fx(s.arrival(PAD.d), 0)} s (eq 64 would say ${fx(PAD.d * 1000 / C0, 0)} s), ${fx(20 * Math.log10(pb / 20e-6), 0)} dB SPL (the program would print ${fx(20 * Math.log10(pb), 0)} "dB")`);
  p(line.join(' '));
}
p('');

for (const L of [200, RECOMMENDED]) {
  const s = S[L];
  p(`== 4. Around the Sound, ${L} m`);
  p('  ' + pad('place', 34) + lpad('km', 6) + lpad('heat MJ/m2', 12) + lpad('kPa', 8) + lpad('blast s', 9) + lpad('eq64 s', 8) + '  ' + pad('shaking (code)', 28) + 'ejecta');
  for (const pl of places) {
    const r = pl.hKm > 0 ? slant(pl) : pl.d;
    const heat = s.fireball ? (pl.hKm > 0 ? s.exposure(r, 0) : s.groundExposure(pl.d)) / 1e6 : 0;
    const me = s.Meff(pl.d), mc = s.MeffCode(pl.d);
    const ej = s.ejectaBlocked(pl.d) ? 'blocked' : `${fx(s.ejArrival(pl.d), 0)} s, ${f(s.ejThickness(pl.d) * 1000, 2)} mm, stones ${f(s.ejFragment(pl.d) * 1000, 2)} mm`;
    p('  ' + pad(pl.name, 34) + lpad(fx(pl.d, 1), 6) + lpad(f(heat, 2), 12) + lpad(f(s.pBlast(pl.d) / 1000, 3), 8) + lpad(fx(s.arrival(pl.d), 0), 9) + lpad(fx(pl.d * 1000 / C0, 0), 8) + '  ' + pad(`${mmi(me)} at ${fx(pl.d / 5, 0)} s (${mmi(mc)})`, 28) + ej);
  }
  p(`  blast front (eqs 62-63): ${[10, 30, 60, 120, 180, 240].map(t => `+${t} s ${fx(s.ringAt(t), 1)} km`).join(', ')}`);
  p('');
}

p('== 5. Late stones: flight time at steeper launch angles (flat ground, no air: t = sqrt(2 r tan(a) / g); not in the paper)');
for (const r of [PAD.d, 150, 300, 500]) {
  p(`  ${lpad(fx(r, 1), 6)} km: ` + [45, 60, 70, 75, 80, 85].map(a => `${a} deg ${fx(Math.sqrt(2 * r * 1000 * Math.tan(a * D2R) / G), 0)} s`).join(', ') + `; the paper's 45 deg (spherical Earth) ${fx(S[RECOMMENDED].ejArrival(r), 0)} s`);
}
p('');

p('== 6. Water: a strike IN the water (the design puts it on land at the shore; the program gives no wave for land)');
for (const L of [200, RECOMMENDED]) {
  const s = S[L];
  p(`-- ${L} m: water cavity ${fx(s.Dw, 0)} m; largest rim wave at ${fx(0.75 * s.Dw / 1000, 2)} km (errata) or ${fx(s.Dw / 1000, 2)} km (code); its height is the smaller of ${fx(s.Dw / 14.1, 0)} m and the depth`);
  for (const depth of [10, 20, 41.2, 62.5, 150]) {
    const where = depth <= 41.2 ? 'inlet' : 'main basin';
    p(`   ${lpad(depth, 5)} m deep (${where}): ` + ['Bremerton', 'Port Orchard', 'Bainbridge Island (Winslow)', 'Seattle (downtown)'].map(n => {
      const pl = places.find(x => x.name === n), [t0, t1] = s.waveTimes(depth, pl.d);
      return `${n.split(' ')[0]} ${fx(s.wave(depth, pl.d), 1)} m (code ${fx(s.waveCode(depth, pl.d), 1)}) after ${fx(t0 / 60, 0)}-${fx(t1 / 60, 0)} min`;
    }).join('; '));
  }
}
p('');

p('== 7. Global cooling: Dai and Timmermann 2025, dust = 1000 Tg x (D / 1 km)^3, cooling fitted to their four cases');
p(`  fit: cooling = ${f(FIT.a, 3)} x Tg^${f(FIT.b, 3)} (C); at their cases: ` + DAI.map(([tg, c]) => `${tg} Tg ${f(FIT.cool(tg), 2)} (paper ${c}, residual ${(FIT.cool(tg) - c >= 0 ? '+' : '') + fx(FIT.cool(tg) - c, 3)})`).join(', '));
p(`  Pinatubo's ${PINATUBO_C} C is reached at ${f(FIT.tgFor(PINATUBO_C), 3)} Tg, a body of ${fx(1000 * Math.cbrt(FIT.tgFor(PINATUBO_C) / 1000), 0)} m`);
for (const L of SIZES) p(`  ${lpad(L, 3)} m: ${f(S[L].dustTg, 3)} Tg, ${f(FIT.cool(S[L].dustTg), 2)} C (${fx(FIT.cool(S[L].dustTg) / PINATUBO_C, 2)} x Pinatubo); linear at their 100 Tg rate (0.016 C/Tg) would give ${f(0.016 * S[L].dustTg, 2)} C`);
p('');

p('== 8. Geometry from the mountain');
for (const pl of places.filter(x => x.hKm > 0).concat([{ name: 'the climbing craft (variant: 15.6 km up, 108 km away)', d: 108, hKm: 15.6, brg: PAD.brg }])) {
  const dep = k => Math.atan((pl.hKm + pl.d * pl.d * (1 - k) / (2 * RE / 1000)) / pl.d) / D2R;
  p(`  ${pad(pl.name, 52)} ${fx(pl.d, 1)} km, bearing ${fx(pl.brg, 0)}: the site is ${fx(dep(0), 2)} deg below level (${fx(dep(REFRACTION_K), 2)} with refraction); horizon ${fx(Math.sqrt(2 * RE / 1000 * pl.hKm + pl.hKm ** 2), 0)} km away`);
}
// angle of a point above level from the pad (negative = below), curved Earth, refraction coefficient k
const elevAngle = (d, hKm, k = 0) => Math.atan((hKm - PAD.hKm - d * d * (1 - k) / (2 * RE / 1000)) / d) / D2R;
// the skyline straight behind the strike (SKYLINE, SRTM), and the higher summits off to the left
const skyAngles = [];
for (const sk of SKYLINE) {
  const d = hav(PAD.ll, sk.ll), a = elevAngle(d, sk.elevKm);
  skyAngles.push(a);
  p(`  behind it: ${pad(sk.name, 26)} ${fx(d, 0)} km, bearing ${fx(bearing(PAD.ll, sk.ll), 1)}, ${fx(-a, 2)} deg below level (${fx(-elevAngle(d, sk.elevKm, REFRACTION_K), 2)} with refraction)`);
}
for (const [n, lat, lon, hKm] of [['The Brothers (2.09 km)', 47.6496, -123.1316, 2.088], ['Mount Constance (2.37 km)', 47.7728, -123.1270, 2.371], ['Mount Olympus (2.43 km)', 47.8013, -123.7108, 2.432]]) {
  const d = hav(PAD.ll, [lat, lon]), b = bearing(PAD.ll, [lat, lon]);
  p(`  NOT behind it: ${pad(n, 26)} ${fx(d, 0)} km, bearing ${fx(b, 1)} (${fx(PAD.brg - b, 1)} deg left of the strike's ${fx(PAD.brg, 1)}), ${fx(-elevAngle(d, hKm), 2)} deg below level`);
}
for (const L of [200, RECOMMENDED]) {
  const s = S[L], half = Math.atan(s.Rf / 1000 / PAD.d) / D2R;
  const top = elevAngle(PAD.d, s.Rf / 1000), topK = elevAngle(PAD.d, s.Rf / 1000, REFRACTION_K);
  p(`  ${L} m: fireball ${fx(2 * half, 2)} deg wide from the pad (the Sun is 0.53), bearings ${fx(PAD.brg - half, 1)} to ${fx(PAD.brg + half, 1)}; its top ${fx(top, 2)} deg above level (${fx(topK, 2)} with refraction), ${fx(top - Math.max(...skyAngles), 2)} deg above the skyline behind it`);
}
p('');

p('== 9. The fragment as a star (albedo 0.15, assumption; H-G phase law, G = 0.15)');
for (const L of [200, RECOMMENDED]) {
  const Hmag = 5 * Math.log10(1329 / ((L / 1000) * Math.sqrt(0.15)));
  const phase = a => { const t = Math.tan(a * D2R / 2); return -2.5 * Math.log10(0.85 * Math.exp(-3.33 * t ** 0.63) + 0.15 * Math.exp(-1.87 * t ** 1.22)); };
  const V = (tSec, a) => Hmag + 5 * Math.log10(V0 * tSec / 1.496e8) + phase(a);
  p(`  ${L} m: H ${fx(Hmag, 2)}; magnitude at zero phase: 1 h ${fx(V(3600, 0), 1)}, 10 min ${fx(V(600, 0), 1)}, 2 min ${fx(V(120, 0), 1)}, 30 s ${fx(V(30, 0), 1)}; at a 60-degree phase angle ${fx(phase(60), 1)} magnitudes dimmer`);
}
p(`  entry: 100 km of height at ${THETA} degrees is ${fx(100 / Math.sin(THETA * D2R), 1)} km of path, crossed in ${fx(100 / Math.sin(THETA * D2R) / V0, 1)} s`);
p('');

p('== 10. Recommended size ' + RECOMMENDED + ' m: the timeline at the pad');
{
  const s = S[RECOMMENDED];
  p(`  flash peak +${fx(s.Tt, 2)} s; glow ends about +${fx(s.tau, 0)} s; shaking +${fx(PAD.d / 5, 0)} s; bulk of the stones +${fx(s.ejArrival(PAD.d), 0)} s; boom +${fx(s.arrival(PAD.d), 0)} s; stones launched at 80 deg land +${fx(Math.sqrt(2 * PAD.d * 1000 * Math.tan(80 * D2R) / G), 0)} s; at 85 deg +${fx(Math.sqrt(2 * PAD.d * 1000 * Math.tan(85 * D2R) / G), 0)} s`);
  p(`  the boom at the pad by size: ` + SIZES.map(L => `${L} m +${fx(S[L].arrival(PAD.d), 0)} s`).join(', ') + ` (the stones' +${fx(s.ejArrival(PAD.d), 0)} s does not depend on size)`);
}
p('');

// ================================================================= 11. The fragments
// The data a build would read (all choices of ours, marked so in the design's 4.9):
const RADIANT_AZ = 315;          // the path comes from the northwest: the bearing, from the site, of where it comes from
const OMEGA = 7.2921e-5;         // Earth's rotation, rad/s
const V_ROT = OMEGA * RE * Math.cos(SITE.ll[0] * D2R); // m/s, the ground's eastward speed at the site
const LAURENCE = 0.16;           // a piece leaves its parent's shock only below 0.16 of the parent's size
const PM_C = [0.02, 1.52];       // Passey and Melosh's empirical factor C (the range Foschini and others quote)
const LUM = 90 / 590;            // Chelyabinsk's radiated share: 90 kt of light from about 590 kt (Popova and others 2013)
const SUN = 1360.8;              // W/m2 above the air (Kopp and Lean 2011)
const SURVIVE = [0.0003, 0.0005]; // share of mass that lands as meteorites (Chelyabinsk's 0.03-0.05 per cent)
const SHED = [2, 5, 10, 20, 30]; // pieces the main body sheds, m (all under 0.16 x 250 = 40 m)
const COMPANIONS = [             // label, diameter m, when its path reaches the ground relative to the main strike, s
  ['C1', 20, -21.5], ['C2', 10, -14], ['C3', 6, -8], ['C4', 14, 18], ['C5', 28, 58],
];
function dest(ll, brgDeg, dKm) { // the point dKm from ll along an initial bearing (sphere)
  const p1 = ll[0] * D2R, l1 = ll[1] * D2R, t = brgDeg * D2R, dl = dKm * 1000 / RE;
  const p2 = Math.asin(Math.sin(p1) * Math.cos(dl) + Math.cos(p1) * Math.sin(dl) * Math.cos(t));
  const l2 = l1 + Math.atan2(Math.sin(t) * Math.sin(dl) * Math.cos(p1), Math.cos(dl) - Math.sin(p1) * Math.sin(p2));
  return [p2 / D2R, l2 / D2R];
}
const rhoAir = zKm => RHO0 * Math.exp(-zKm * 1000 / H); // the paper's air (one exponential)
// ground pressure from an airburst: the paper's eqs 55-58 (2005), and Collins and others 2017's fit
function pAir2005(Ekt, zbM, rKm) {
  const sc = Math.cbrt(Ekt), zb1 = zbM / sc, r1 = rKm * 1000 / sc;
  const rm1 = zb1 < 550 ? 550 * zb1 / (1.2 * (550 - zb1)) : Infinity;   // eq 58
  if (r1 >= rm1) { const rx = 289 + 0.65 * zb1; return 75000 * rx / (4 * r1) * (1 + 3 * (rx / r1) ** 1.3); } // eq 54, Mach region
  return 3.14e11 * zb1 ** -2.6 * Math.exp(-34.87 * zb1 ** -1.73 * r1);     // eqs 55, 56a, 56b
}
function pAir2017(Ekt, zbM, rKm) { // regular reflection, no Mach region above a scaled height of 550 m (all bursts here)
  const sc = Math.cbrt(Ekt), z = zbM / sc, r = rKm * 1000 / sc;
  if (z < 550) return NaN;
  return 3.14e11 * (r * r + z * z) ** -1.3 + 1.8e7 * (r * r + z * z) ** -0.565;
}
// a stone's fall at terminal speed from z0 (km): v = sqrt((8/3) r rho_s g / (rho_air Cd)), Cd 0.5
function darkFlight(dM, z0Km) {
  let t = 0; const N = 3000, dz = z0Km * 1000 / N;
  for (let i = 0; i < N; i++) { const z = (i + 0.5) * dz / 1000; t += dz / Math.sqrt((8 / 3) * (dM / 2) * RHO_I * G / (rhoAir(z) * 0.5)); }
  return t;
}
const tanT = Math.tan(THETA * D2R), sinT = Math.sin(THETA * D2R);
// where a point on the path stands seen from the pad: the path's ground point, then uprange by z / tan(theta)
function seen(groundLL, zKm) {
  const ll = dest(groundLL, RADIANT_AZ, zKm / tanT), d = hav(PAD.ll, ll);
  return { ll, d, brg: bearing(PAD.ll, ll), el: elevAngle(d, zKm), slant: Math.hypot(d, zKm - PAD.hKm) };
}

p('== 11. The fragments: one main body, the pieces it sheds, and the companions that travel with it');
p(`  inputs: the path comes from bearing ${RADIANT_AZ} (northwest) at ${THETA} deg; the ground turns east at ${fx(V_ROT, 0)} m/s here, so a piece reaching the ground dt later on the same path lands ${fx(V_ROT / 1000, 3)} km x dt farther WEST`);
{ // the check: Chelyabinsk through the same model
  const c = entry(19.8, 3300, 19.16, 18.3);
  p(`  check, Chelyabinsk (19.8 m, 3,300 kg/m3, 19.16 km/s, 18.3 deg): the model breaks it at ${fx(c.zstar / 1000, 1)} km (observed: fragmentation "accelerated at 54 km") and bursts it at ${fx(c.zb / 1000, 1)} km (observed peak 29.7 km)`);
  const tg = entry(60, 3300, 15, 45);
  p(`  check, a Tunguska-like body (60 m, 3,300 kg/m3, 15 km/s, 45 deg; assumption): bursts at ${fx(tg.zb / 1000, 1)} km (the main body "vaporised at ~8 km", Foschini and others 2018)`);
}
p(`  ram pressure rho v^2 in the paper's air at ${V0} km/s: ` + [100, 83, 70, 60, 54, 47, 39, 30, 26, 20].map(z => `${z} km ${f(rhoAir(z) * (V0 * 1000) ** 2 / 1e6, 2)} MPa`).join(', '));
p(`  the paper's strength for ${RHO_I} kg/m3 (eq 9): ${f(S[RECOMMENDED].en.Y / 1e6, 3)} MPa, reached at ${fx(S[RECOMMENDED].en.zstar / 1000, 1)} km for every size here (eq 11)`);
{
  const L = bisect(x => entry(x, RHO_I, V0, THETA).zb, 1, 300);
  p(`  the smallest stony piece that reaches the ground as a swarm at ${V0} km/s and ${THETA} deg: ${fx(L, 0)} m; every smaller piece bursts in the air`);
}
{ // the pieces the main body sheds
  const M = S[RECOMMENDED], R = RECOMMENDED / 2, zs = M.en.zstar / 1000;
  const tStar = -(zs / sinT) / (M.vi / 1000); // when the main body breaks up, relative to the strike (as section 2)
  p(`  the main body (${RECOMMENDED} m) breaks up at ${fx(zs, 1)} km, ${fx(-tStar, 1)} s before the strike, still at ${f(M.en.vstar / 1000, 4)} km/s; a shed piece leaves its shock only if under ${fx(LAURENCE * RECOMMENDED, 0)} m`);
  const shedMass = SHED.reduce((a, L) => a + L ** 3, 0) / RECOMMENDED ** 3;
  p(`  one piece of each size shed together is ${f(100 * shedMass, 2)} per cent of the main body's mass: the main strike's figures stand`);
  for (const L of SHED) {
    const e = entry(L, RHO_I, V0, THETA), zb = e.zb / 1000, m = Math.PI / 6 * L ** 3 * RHO_I, E = 0.5 * m * ((V0 * 1000) ** 2 - e.vi ** 2) / KT;
    const dt = ((zs - zb) / sinT) / V0, tb = tStar + dt;
    const vd = PM_C.map(C => V0 * 1000 * Math.sqrt(1.5 * C * (R / (L / 2)) * rhoAir(zs) / RHO_I));
    const sv = seen(SITE.ll, zb);
    p(`   shed ${lpad(L, 2)} m: bursts at ${fx(zb, 1)} km at I${fx(tb, 1)} s, ${f(E, 3)} kt; sideways ${fx(vd[0], 0)}-${fx(vd[1], 0)} m/s, so ${fx(vd[0] * dt, 0)}-${fx(vd[1] * dt, 0)} m off the main path when it bursts; seen from the pad ${fx(sv.el, 1)} deg up at bearing ${fx(sv.brg, 1)}, ${fx(sv.slant, 0)} km away; light at the pad ${f(LUM * E * KT / (4 * Math.PI * (sv.slant * 1000) ** 2), 2)} J/m2`);
  }
  p('   the main body seen from the pad on its way down: ' + [100, 80, 54, 30, 10].map(z => { const sv = seen(SITE.ll, z); return `${z} km at I-${fx((z / sinT) / V0, 1)} s: ${fx(sv.el, 1)} deg up, bearing ${fx(sv.brg, 1)}`; }).join('; '));
  // the main body's own light on the way down: the energy the pancake gives the air above a height
  // (eqs 8 and 15 to 17, integrated by brute force), radiated at the program's 3e-3 or Chelyabinsk's share
  const en = M.en, m = M.m, s = sinT, rhoStar = RHO0 * Math.exp(-en.zstar / H);
  const Lz = z => RECOMMENDED * Math.sqrt(1 + (2 * H / en.l) ** 2 * (Math.exp((en.zstar - z) / (2 * H)) - 1) ** 2);
  const pref = 0.75 * CD * rhoStar / (RHO_I * RECOMMENDED ** 3 * s);
  const vBelow = z => { let acc = 0; const N = 20000, dz = (en.zstar - z) / N; for (let i = 0; i < N; i++) { const zz = z + (i + 0.5) * dz; acc += Math.exp((en.zstar - zz) / H) * Lz(zz) ** 2 * dz; } return en.vstar * Math.exp(-pref * acc); };
  p('   the energy the main body gives the air above a height: ' + [40, 30, 20, 10, 5, 2, 0].map(zk => { const v = vBelow(zk * 1000), dE = M.E0 - 0.5 * m * v * v; return `${zk} km ${f(dE / MT, 3)} Mt (${f(100 * dE / M.E0, 2)}%)`; }).join(', '));
  { const v = vBelow(10000), dE = M.E0 - 0.5 * m * v * v, sl = seen(SITE.ll, 15).slant;
    p(`   its light from above 10 km (the last ${fx((30 - 10) / sinT / V0, 1)} s from 30 km to 10 km carry most of it), at the pad (${fx(sl, 0)} km): ${f(ETA * dE / (4 * Math.PI * (sl * 1000) ** 2) / 1000, 2)} kJ/m2 at the program's ${ETA} share, ${f(LUM * dE / (4 * Math.PI * (sl * 1000) ** 2) / 1000, 2)} kJ/m2 at Chelyabinsk's ${f(LUM, 2)}; the program counts none of it`); }
}
{ // a piece big enough to reach the ground makes a crater of its own (a variant, not the design)
  p('  a companion that reaches the ground (a variant): ' + [90, 100, 120].map(L => { const c = scenario(L); return `${L} m: lands at ${f(c.vi / 1000, 3)} km/s, crater ${f(c.Dfr / 1000, 2)} km, ${f(c.Emt, 3)} Mt`; }).join('; '));
}
{ // the companions
  p(`  companions (a string of pieces on the same path; the times and sizes are data):`);
  for (const [lab, L, dtg] of COMPANIONS) {
    const e = entry(L, RHO_I, V0, THETA), zb = e.zb / 1000, m = Math.PI / 6 * L ** 3 * RHO_I, E = 0.5 * m * ((V0 * 1000) ** 2 - e.vi ** 2) / KT;
    const aim = dest(SITE.ll, 270, V_ROT * dtg / 1000), sv = seen(aim, zb), tb = dtg - (zb / sinT) / V0;
    const under = dest(aim, RADIANT_AZ, zb / tanT), dSite = hav(SITE.ll, under);
    const dose = LUM * E * KT / (4 * Math.PI * (sv.slant * 1000) ** 2);
    const peak = -27.3 - 2.5 * Math.log10(E / 590) + 5 * Math.log10(sv.slant / 100); // Chelyabinsk's peak scaled by energy and distance (assumption)
    p(`   ${lab} ${lpad(L, 2)} m: bursts at ${fx(zb, 1)} km at I${tb >= 0 ? '+' : ''}${fx(tb, 1)} s, ${f(E, 3)} kt; its point on the ground ${fx(hav(SITE.ll, aim), 1)} km ${dtg < 0 ? 'east' : 'west'} of the strike; ground zero ${fx(dSite, 1)} km from the strike, bearing ${fx(bearing(SITE.ll, under), 0)} (${under[0].toFixed(3)} N, ${(-under[1]).toFixed(3)} W); its streak starts at 100 km at I${dtg - (100 / sinT) / V0 >= 0 ? '+' : ''}${fx(dtg - (100 / sinT) / V0, 1)} s`);
    p(`        from the pad: ${fx(sv.el, 1)} deg up, bearing ${fx(sv.brg, 1)}, ${fx(sv.slant, 0)} km; peak magnitude ${fx(peak, 1)} (${f(10 ** (-0.4 * (peak + 26.74)), 2)} times the Sun's brightness for an instant); light ${f(dose, 3)} J/m2 (${fx(dose / 2 / SUN * 100, 0)}% of sunlight if spread over 2 s); its boom at I+${fx(tb + sv.slant * 1000 / C0, 0)} s at ${f(pAir2017(E, zb * 1000, sv.d), 3)} Pa (2017 fit; the 2005 eqs say ${f(pAir2005(E, zb * 1000, sv.d), 3)} Pa); under the burst ${f(pAir2017(E, zb * 1000, 0) / 1000, 2)} kPa (2005: ${f(pAir2005(E, zb * 1000, 0) / 1000, 2)} kPa); meteorites ${f(SURVIVE[0] * m, 2)}-${f(SURVIVE[1] * m, 2)} kg`);
  }
  // the companions as stars before they reach the air (section 9's law, distance V0 x time, 60-degree phase)
  const phase60 = (() => { const t = Math.tan(30 * D2R); return -2.5 * Math.log10(0.85 * Math.exp(-3.33 * t ** 0.63) + 0.15 * Math.exp(-1.87 * t ** 1.22)); })();
  p('   the companions as stars, lit from the side (60 deg): ' + COMPANIONS.map(([lab, L, dtg]) => {
    const Hc = 5 * Math.log10(1329 / ((L / 1000) * Math.sqrt(0.15)));
    return `${lab} at I-105 s ${fx(Hc + 5 * Math.log10(V0 * (dtg + 105) / 1.496e8) + phase60, 1)}, at I-60 s ${fx(Hc + 5 * Math.log10(V0 * (dtg + 60) / 1.496e8) + phase60, 1)}`;
  }).join('; ') + ` (the main body: ${fx(5 * Math.log10(1329 / (0.25 * Math.sqrt(0.15))) + 5 * Math.log10(V0 * 105 / 1.496e8) + phase60, 1)} and ${fx(5 * Math.log10(1329 / (0.25 * Math.sqrt(0.15))) + 5 * Math.log10(V0 * 60 / 1.496e8) + phase60, 1)})`);
  const ch = 0.5 * (Math.PI / 6 * 19.8 ** 3 * 3300) * 19160 ** 2 / KT;
  p(`   check, Chelyabinsk by the 2017 fit (${f(ch, 3)} kt at 29.7 km): ${f(pAir2017(ch, 29700, 0), 3)} Pa under the burst, ${f(pAir2017(ch, 29700, 100), 3)} Pa at 100 km (Popova and others: window damage, over 500 Pa, out to about 108-120 km); the 2005 eqs: ${f(pAir2005(ch, 29700, 0), 3)} and ${f(pAir2005(ch, 29700, 100), 3)} Pa`);
}
p(`  a meteorite's fall at terminal speed: ` + [[0.01, 30], [0.1, 30], [0.3, 20], [0.1, 15]].map(([d, z]) => `${d * 100} cm from ${z} km ${fx(darkFlight(d, z) / 60, 1)} min`).join(', ') + ` (drift at Chelyabinsk's 5-15 m/s winds: wind x time)`);
p(`  sunlit height for the Sun D degrees below the horizon, R (1 / cos D - 1): ` + [4, 6, 8, 9, 10].map(D => `${D} deg ${fx(RE / 1000 * (1 / Math.cos(D * D2R) - 1), 0)} km`).join(', '));
{ // where the star stands before it reaches the air: integrate the path backward under Earth's gravity
  const MU = 3.986004e14, toE = (ll, h) => { const a = ll[0] * D2R, b = ll[1] * D2R, r = RE + h; return [r * Math.cos(a) * Math.cos(b), r * Math.cos(a) * Math.sin(b), r * Math.sin(a)]; };
  const sub = (u, v) => u.map((x, i) => x - v[i]), add = (u, v) => u.map((x, i) => x + v[i]), mul = (u, k) => u.map(x => x * k), norm = u => Math.hypot(...u);
  const rotZ = (u, a) => [u[0] * Math.cos(a) - u[1] * Math.sin(a), u[0] * Math.sin(a) + u[1] * Math.cos(a), u[2]];
  const entryLL = dest(SITE.ll, RADIANT_AZ, 100 / tanT), E0 = toE(entryLL, 100e3), S0 = toE(SITE.ll, 0);
  const vRel = mul(sub(S0, E0), V0 * 1000 / norm(sub(S0, E0)));
  let r = E0, v = add(vRel, [-OMEGA * E0[1], OMEGA * E0[0], 0]); // inertial = relative + omega x r
  const tEntry = -norm(sub(S0, E0)) / (V0 * 1000);
  const acc = q => mul(q, -MU / norm(q) ** 3);
  const padE = toE(PAD.ll, PAD.hKm * 1000), want = [-8.08, -30, -120, -600, -3600];
  const look = (q, t) => { // elevation and azimuth from the pad at time t
    const d = rotZ(sub(q, rotZ(padE, OMEGA * t)), -OMEGA * t), a = PAD.ll[0] * D2R, b = PAD.ll[1] * D2R;
    const e = -Math.sin(b) * d[0] + Math.cos(b) * d[1], n = -Math.sin(a) * Math.cos(b) * d[0] - Math.sin(a) * Math.sin(b) * d[1] + Math.cos(a) * d[2];
    const u = Math.cos(a) * Math.cos(b) * d[0] + Math.cos(a) * Math.sin(b) * d[1] + Math.sin(a) * d[2];
    return { el: Math.asin(u / norm(d)) / D2R, az: (Math.atan2(e, n) / D2R + 360) % 360, dist: norm(d) / 1000 };
  };
  const res = []; let t = tEntry; const dt = -0.5;
  for (const w of want) {
    while (t > w + 1e-9) { // RK4, backward in time
      const h = Math.max(dt, w - t);
      const k1v = acc(r), k1r = v, k2v = acc(add(r, mul(k1r, h / 2))), k2r = add(v, mul(k1v, h / 2));
      const k3v = acc(add(r, mul(k2r, h / 2))), k3r = add(v, mul(k2v, h / 2)), k4v = acc(add(r, mul(k3r, h))), k4r = add(v, mul(k3v, h));
      r = add(r, mul(add(add(k1r, mul(k2r, 2)), add(mul(k3r, 2), k4r)), h / 6)); v = add(v, mul(add(add(k1v, mul(k2v, 2)), add(mul(k3v, 2), k4v)), h / 6)); t += h;
    }
    const lk = look(r, t); res.push(`I${fx(w, w > -10 ? 1 : 0)} s: ${fx(lk.el, 1)} deg up, azimuth ${fx(lk.az, 0)}, ${f(lk.dist, 3)} km away (speed ${f(norm(v) / 1000, 3)} km/s)`);
    if (w <= -600) res[res.length - 1] += ` [section 9 takes ${f(V0 * -w, 3)} km: the star is ${fx(5 * Math.log10(V0 * -w / lk.dist), 2)} magnitudes brighter than it prints]`;
  }
  p(`  the star before the air, seen from the pad (Earth's gravity and turning included; path straight in the air): ` + res.join('; '));
}
process.stdout.write(out.join('\n') + '\n');
