// open-view.js: opening the view toward the open end, cost no object (2026-12-20).
//
// The operator, 2026-12-20, told that the roof hides the low part of the open end: "Is there any way
// we could increase visibility in a scientifically accurate way? Let's assume we have unlimited
// resources for this ship so cost isn't really a problem unless it's like exotic matter that doesn't
// make sense."
//
// Run: node open-view.js. S sourced, D derived (here or in the master plan), J judgement.
// The steel ship of master plan 1.14 with one disc (1.18), its band roof as decided in question 39:
// 2 m panes between round S690QL bars every 2 m, four panes (a debris pane, two pressure panes and a
// scratch pane, as the ISS's windows have).

const PI = Math.PI, rad = (x) => x * PI / 180, deg = (x) => x * 180 / PI;
const pct = (x) => `${(100 * x).toFixed(0)}%`;

// ---- Inputs ----
const R = 2286;              // D: the floor's radius, m (1.14)
const ringLen = 2670;        // D: a ring's length, m (1.14)
const wallH = 66;            // D: the edge wall above the floor, m (3.21.1)
const eyeH = 1.7;            // J: eye height, m
const gutterH = 30, rise = 36, span = 225;               // D: the vaults (3.21.3; gen_rules.ron)
const vaultR = (span ** 2 / 4 + rise ** 2) / (2 * rise); // D: 194 m
const block = 228;           // D: a block round the ring, 220 m of plots and an 8 m cross path (home-grid.md)
const rowPair = 74;          // D: a row pair along the axis, two 34 m plots and a 6 m street (1.12)
const air = 101.3e3;         // S: sea-level air, Pa
const steelS = 355e6;        // D: S690QL's working stress under a load that never lets up (gen_rules.ron)
const pitch = 2.0;           // D: bars every 2 m (question 39)
const nGlass = 1.46;         // D: the glass's index, as view.js (fused silica)
const barFor = (r) => Math.sqrt(4 * air * pitch * r / steelS / PI);   // a round bar in pure tension
const barToday = Math.sqrt(4 * 39e6 / steelS / PI);   // D: 0.37 m, for the 39 MN a rib of gen_rules.ron

// ---- The glass ----
// Fresnel at one air-glass surface, unpolarised, power.
function fresnel(n1, n2, ti) {
  const st = n1 / n2 * Math.sin(ti); if (st >= 1) return 1;
  const tt = Math.asin(st), ci = Math.cos(ti), ct = Math.cos(tt);
  const rs = ((n1 * ci - n2 * ct) / (n1 * ci + n2 * ct)) ** 2, rp = ((n2 * ci - n1 * ct) / (n2 * ci + n1 * ct)) ** 2;
  return (rs + rp) / 2;
}
// A graded-index coating: the index rises from nTop at the air side to the glass's 1.46 along
// Southwell's quintic profile (S: W. H. Southwell, Opt. Lett. 8, 584, 1983; US patent 4,583,822).
// nTop 1.05 is the lowest index made in a real film, oblique-angle deposited silica nanorods
// (S: J.-Q. Xi et al., Nature Photonics 1, 176, 2007). Solved as a stack of thin layers by the
// characteristic-matrix method (D), averaged over blue, green and red (450, 550, 650 nm) and both
// polarisations.
function coatedR(ti, thick, nTop = 1.05, layers = 200) {
  let sum = 0;
  for (const lambda of [450e-9, 550e-9, 650e-9]) {
    for (const pol of ['s', 'p']) {
      const s0 = Math.sin(ti);                      // Snell's invariant, incident from air (n 1)
      const eta = (n) => { const c = Math.sqrt(1 - (s0 / n) ** 2); return pol === 's' ? n * c : n / c; };
      // M = product of the layers' matrices, air side first; complex entries as [re, im]
      let m = [[[1, 0], [0, 0]], [[0, 0], [1, 0]]];
      const mul = (a, b) => [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]];
      const add = (a, b) => [a[0] + b[0], a[1] + b[1]];
      for (let j = 0; j < layers; j++) {
        const t = (j + 0.5) / layers;
        const n = nTop + (nGlass - nTop) * (10 * t ** 3 - 15 * t ** 4 + 6 * t ** 5);
        const c = Math.sqrt(1 - (s0 / n) ** 2), e = eta(n);
        const d = 2 * PI * n * (thick / layers) * c / lambda;
        const L = [[[Math.cos(d), 0], [0, Math.sin(d) / e]], [[0, e * Math.sin(d)], [Math.cos(d), 0]]];
        m = [[add(mul(m[0][0], L[0][0]), mul(m[0][1], L[1][0])), add(mul(m[0][0], L[0][1]), mul(m[0][1], L[1][1]))],
             [add(mul(m[1][0], L[0][0]), mul(m[1][1], L[1][0])), add(mul(m[1][0], L[0][1]), mul(m[1][1], L[1][1]))]];
      }
      const es = eta(nGlass), e0 = eta(1);
      const B = add(m[0][0], mul(m[0][1], [es, 0])), C = add(m[1][0], mul(m[1][1], [es, 0]));
      const num = [e0 * B[0] - C[0], e0 * B[1] - C[1]], den = [e0 * B[0] + C[0], e0 * B[1] + C[1]];
      sum += (num[0] ** 2 + num[1] ** 2) / (den[0] ** 2 + den[1] ** 2);
    }
  }
  return sum / 6;
}
// The stack: the direct image passes (1 - R) at every air-glass surface (parallel panes: the same
// angle at each). Four separate panes have 8 surfaces. Bonding the scratch pane and both pressure
// panes into one laminated block (an index-matched interlayer, as aircraft windscreens are built)
// leaves the debris pane apart for what hits it: 4 surfaces.
const glassKinds = {
  'four uncoated panes': (ti) => (1 - fresnel(1, nGlass, ti)) ** 8,
  'coated, 0.5 um': (ti) => (1 - coatedR(ti, 0.5e-6)) ** 8,
  'coated, 2 um': (ti) => (1 - coatedR(ti, 2e-6)) ** 8,
  'coated 2 um, laminated (4 surfaces)': (ti) => (1 - coatedR(ti, 2e-6)) ** 4,
};

console.log('=== 1. One surface, and the stack, by elevation looking toward an end (incidence 90 - elevation) ===');
for (const e of [5, 10, 15, 20, 30, 45, 60, 90]) {
  const ti = rad(90 - e);
  console.log(`${e} deg up: one surface reflects ${(100 * fresnel(1, nGlass, ti)).toFixed(1)}% bare, ${(100 * coatedR(ti, 0.5e-6)).toFixed(1)}% coated 0.5 um, ${(100 * coatedR(ti, 2e-6)).toFixed(1)}% coated 2 um; ` +
    Object.entries(glassKinds).map(([k, f]) => `${k} ${pct(f(ti))}`).join(', '));
}

// ---- Bars ----
// A row of round bars (direction t) at pitch s in a surface with normal n. A line of sight with
// direction d hits a bar if it passes within half a diameter of its axis, so the share it hides is
// dBar |d x t| / (s |d . n|): dBar / (s sin a) for bars across the line at an angle a to the
// surface, and dBar / s for bars running the line's way (D).
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const crossLen = (a, b) => Math.hypot(a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]);
const barHides = (dBar, s, d, t, n) => Math.min(1, dBar * crossLen(d, t) / (s * Math.abs(dot(d, n))));

// ---- 2. Toward the open end, through each roof ----
// x along the axis toward the bow, y round the ring, z up (toward the axis). Lines in the plane of
// the axis, looking toward the bow at elevation e.
const E = [5, 10, 15, 20, 30, 45, 60, 74];

// (a) Today's vaults: barrels along the axis, the arch round the ring, bars across the view.
function todayRoof(e, glass, dBar = barToday) {
  const d = [Math.cos(rad(e)), 0, Math.sin(rad(e))];
  let sum = 0; const N = 50;
  for (let i = 0; i < N; i++) {                       // across the vault's width
    const y = ((i + 0.5) / N - 0.5) * span, phi = Math.asin(y / vaultR);
    const n = [0, -Math.sin(phi), Math.cos(phi)], t = [0, Math.cos(phi), Math.sin(phi)];
    sum += (1 - barHides(dBar, pitch, d, t, n)) * glass(Math.acos(Math.abs(dot(d, n))));
  }
  return sum / N;
}

// A line traced through a roof whose section along the axis repeats with period P, z = roofZ(x);
// faces(x) gives the outward normal [nx, nz] there and whether the point is opaque (a gutter).
// Each crossing multiplies the glass's pass and the bars' (barsAcross: bars across the view, a
// fresh row at each crossing; otherwise the bars run the view's way and are counted once).
function trace(e, P, roofZ, normalAt, opaqueAt, glass, dBar, barsAcross, dir = 1) {
  const c = Math.cos(rad(e)) * dir, s = Math.sin(rad(e));
  let total = 0; const N = 40;
  const top = Math.max(...Array.from({ length: 400 }, (_, k) => roofZ(k * P / 400)));
  for (let i = 0; i < N; i++) {
    const x0 = (i + 0.5) / N * P;
    let T = 1, inside = true, step = 0.02, k = 0;
    for (let u = 0; ; u += step) {
      const x = x0 + c * u, z = eyeH + s * u;
      if (z > top + 1) break;
      const nowInside = z < roofZ(((x % P) + P) % P);
      if (nowInside !== inside) {
        inside = nowInside; k++;
        const xm = ((x % P) + P) % P;
        if (opaqueAt(xm)) { T = 0; break; }
        const [nx, nz] = normalAt(xm);
        const inc = Math.acos(Math.min(1, Math.abs(c * nx + s * nz)));
        T *= glass(inc);
        if (barsAcross) T *= 1 - Math.min(1, dBar / (pitch * Math.abs(c * nx + s * nz)));
      }
      if (u > 20000) break;
    }
    if (!barsAcross) T *= 1 - dBar / pitch;
    total += T;
  }
  return total / N;
}

// (b) The vaults turned: barrels round the ring, the arch along the axis between valleys over the
// streets, bars running toward the ends. Span P, the same rise for its span as today's (a sixth).
function turnedRoof(P) {
  const h = rise / span * P, r = (P ** 2 / 4 + h ** 2) / (2 * h), zc = gutterH + h - r;
  const roofZ = (x) => zc + Math.sqrt(Math.max(0, r ** 2 - (x - P / 2) ** 2));
  const normalAt = (x) => { const z = roofZ(x); return [(x - P / 2) / r, (z - zc) / r]; };
  const opaqueAt = (x) => x < 1 || x > P - 1;          // D: the gutter, 2 m wide (gen_rules.ron)
  return { P, h, r, dBar: barFor(r), roofZ, normalAt, opaqueAt };
}

// (c) A sawtooth on today's vaults: teeth along the axis, a steep face toward the bow at g from the
// floor's plane and a shallow face toward the stern at b, both glazed, bars every 2 m along each
// face running round the ring (still arches of 194 m, so still 37 cm).
function sawtooth(g, b, ht) {
  const a = ht / Math.tan(rad(g)), bb = ht / Math.tan(rad(b)), P = a + bb;
  const z0 = gutterH + rise - ht;                       // valleys ht under the crown
  const roofZ = (x) => (x < bb ? z0 + ht * x / bb : z0 + ht * (P - x) / a);
  const normalAt = (x) => (x < bb ? [-Math.sin(rad(b)), Math.cos(rad(b))] : [Math.sin(rad(g)), Math.cos(rad(g))]);
  return { P, roofZ, normalAt, opaqueAt: () => false };
}

const turned = [turnedRoof(rowPair), turnedRoof(3 * rowPair)];
const saws = [sawtooth(75, 15, 4), sawtooth(60, 30, 4)];
console.log('\n=== 2. Toward the open end: the share of the view that passes, by elevation ===');
console.log(`bars: today ${(barToday * 100).toFixed(0)} cm; turned vaults of ${turned.map((t) => `${t.P} m span, ${t.r.toFixed(0)} m radius: ${(t.dBar * 100).toFixed(0)} cm`).join('; ')}`);
for (const [gk, gf] of Object.entries(glassKinds)) {
  console.log(`-- ${gk} --`);
  for (const e of E) {
    const cells = [
      `today ${pct(todayRoof(e, gf))}`,
      ...turned.map((t) => `turned ${t.P} m ${pct(trace(e, t.P, t.roofZ, t.normalAt, t.opaqueAt, gf, t.dBar, false))}`),
      ...saws.map((sw, i) => `sawtooth ${i ? '60/30' : '75/15'} ${pct(trace(e, sw.P, sw.roofZ, sw.normalAt, sw.opaqueAt, gf, barToday, true))}`),
    ];
    console.log(`  ${e} deg: ${cells.join(', ')}`);
  }
}
// What the sawtooth costs elsewhere: looking toward the stern and straight up.
{
  const gf = glassKinds['four uncoated panes'];
  for (const [i, sw] of saws.entries()) {
    const back = [30, 60].map((e) => pct(trace(e, sw.P, sw.roofZ, sw.normalAt, sw.opaqueAt, gf, barToday, true, -1)));
    const up = pct(trace(89.9, sw.P, sw.roofZ, sw.normalAt, sw.opaqueAt, gf, barToday, true));
    const area = (1 / Math.sin(rad(i ? 60 : 75)) + 1 / Math.sin(rad(i ? 30 : 15))) / (1 / Math.tan(rad(i ? 60 : 75)) + 1 / Math.tan(rad(i ? 30 : 15)));
    console.log(`sawtooth ${i ? '60/30' : '75/15'}, four uncoated panes: toward the stern ${back.join(' at 30 deg, ')} at 60; straight up ${up} (today ${pct(todayRoof(89.9, gf))}); ${pct(area - 1)} more glass and bars`);
  }
}

// ---- 3. Round the ring: what turning the vaults costs ----
// In the plane square to the axis, the floor a circle of radius R. Today's vaults show their arch
// in this plane (bars running the view's way, counted once); turned vaults are smooth round the
// ring, tilted along the axis by their arch, and their bars cross the view.
function roundRing(e, kind, glass) {
  const res = [];
  const N = kind === 'today' ? 12 : 12;
  for (let i = 0; i < N; i++) {
    let roofRho, normal, dBar, barsAcross, cosPsi = 1;
    if (kind === 'today') {
      const dth = block / R, th0 = (i + 0.5) / N * dth;      // the eye's place within a block
      roofRho = (th) => {
        const k = Math.floor((th + th0) / dth), a1 = k * dth - th0, a2 = a1 + dth, rv = R - gutterH;
        const m = [rv * (Math.cos(a1) + Math.cos(a2)) / 2, rv * (Math.sin(a1) + Math.sin(a2)) / 2];
        const half = rv * Math.sin(dth / 2), ml = Math.hypot(...m), off = Math.sqrt(vaultR ** 2 - half ** 2);
        const C = [m[0] + m[0] / ml * off, m[1] + m[1] / ml * off];
        const u = [Math.cos(th), Math.sin(th)], uc = u[0] * C[0] + u[1] * C[1];
        const rho = uc - Math.sqrt(uc ** 2 - (C[0] ** 2 + C[1] ** 2) + vaultR ** 2);
        return { rho, n: [(rho * u[0] - C[0]) / vaultR, (rho * u[1] - C[1]) / vaultR] };
      };
      dBar = barToday; barsAcross = false;
    } else {
      const t = turned[0], x0 = (i + 0.5) / N * t.P;
      if (t.opaqueAt(x0)) { res.push(0); continue; }
      const H = t.roofZ(x0), [nx, nz] = t.normalAt(x0); cosPsi = nz;
      roofRho = (th) => ({ rho: R - H, n: [-Math.cos(th), -Math.sin(th)] });
      dBar = t.dBar; barsAcross = true;
    }
    // the eye at angle 90 deg below the axis... take it at angle -90 deg: position (0, -(R - eyeH))
    const p0 = [0, -(R - eyeH)], d = [Math.cos(rad(e)), Math.sin(rad(e))];
    let T = 1, inside = true, crossings = 0;
    for (let u = 0.5; u < 2 * R + 10; u += 0.5) {
      const p = [p0[0] + d[0] * u, p0[1] + d[1] * u], rho = Math.hypot(...p);
      if (rho > R) break;                                 // the floor again
      const th = Math.atan2(p[1], p[0]), rf = roofRho(th);
      const nowInside = rho > rf.rho;
      if (nowInside !== inside) {
        inside = nowInside; crossings++;
        const c = Math.abs(d[0] * rf.n[0] + d[1] * rf.n[1]) * cosPsi;
        T *= glass(Math.acos(Math.min(1, c)));
        if (barsAcross) T *= 1 - Math.min(1, dBar / (pitch * c));
      }
    }
    if (!barsAcross && crossings) T *= 1 - dBar / pitch;
    res.push(crossings ? T : null);
  }
  const seen = res.filter((x) => x !== null);
  return seen.length ? seen.reduce((a, b) => a + b, 0) / seen.length : null;
}
// Below about 14 degrees a line round the ring rises less than the roof's 66 m before the floor
// curves up to meet it (its sagitta R sin^2(e) / 2), so it sees the floor ahead through the air.
console.log(`\n=== 3. Round the ring, to the far side (two crossings), four uncoated panes / coated and laminated; below ${deg(Math.asin(Math.sqrt(2 * (gutterH + rise) / R))).toFixed(0)} deg a line meets the floor ahead through the air ===`);
for (const e of [20, 30, 45, 60, 89]) {
  const out = ['today', 'turned'].map((k) => {
    const a = roundRing(e, k, glassKinds['four uncoated panes']), b = roundRing(e, k, glassKinds['coated 2 um, laminated (4 surfaces)']);
    return a === null ? `${k}: no glass (the near floor, through air)` : `${k} ${pct(a)} / ${pct(b)}`;
  });
  console.log(`  ${e} deg: ${out.join('; ')}`);
}

// ---- 4. The front wall ----
// The bow ring's edge wall glazed, bars upright every 2 m bowed out 10 m over its 66 m height
// (J), so arches of 59 m radius; a line along the axis meets it at its elevation.
{
  const rw = (33 ** 2 + 10 ** 2) / 20, dW = barFor(rw);
  console.log(`\n=== 4. The front wall: bars ${(dW * 100).toFixed(0)} cm hiding ${pct(dW / pitch)} ===`);
  for (const [gk, gf] of Object.entries(glassKinds)) {
    console.log(`  ${gk}: straight ahead ${pct((1 - dW / pitch) * gf(0))}, 20 deg up ${pct((1 - dW / pitch) * gf(rad(20)))}`);
  }
  for (const D of [10, 100, 500, ringLen / 2, ringLen]) console.log(`  from ${D.toFixed(0)} m back it spans ${deg(Math.atan(wallH / D)).toFixed(1)} deg up`);
  const area = wallH * 2 * PI * R;
  console.log(`  its glass: ${(area / 1e6).toFixed(2)} km2 at 400 to 800 kg/m2 (question 39's panes), ${(area * 400 / 1e9).toFixed(2)} to ${(area * 800 / 1e9).toFixed(2)} Mt, ${(area * 400 * 2 / 1e9).toFixed(2)} to ${(area * 800 * 2 / 1e9).toFixed(2)} TWh at 2 kWh/kg`);
}

// ---- 5. Mirrors ----
// (a) A cone round the spine at the bow end, still, at 45 degrees: it sends a line from the floor
// looking straight up along the axis toward the bow. Its curve round the axis squashes the image
// sideways by about r / 2D (a convex mirror of radius r seen from D), and a viewer sees the axis
// in it only within the planet's half-width of straight up.
const earthHalf = 8.7;      // D: Earth 17.4 degrees across from a one-day orbit (1.19)
for (const r of [300, 700]) {
  const D = R - r;
  console.log(`\n=== 5a. A mirror cone at ${r} m from the axis: the image squashed to ${(100 * r / (2 * D)).toFixed(0)}% of its width (Earth ${(2 * earthHalf * r / (2 * D)).toFixed(1)} deg wide, ${2 * earthHalf} tall); seen only within ${(D * Math.tan(rad(earthHalf))).toFixed(0)} m of the cone along the axis ===`);
}
{
  const r1 = 700, r2 = 300, area = PI * (r1 + r2) * (r1 - r2) * Math.SQRT2;
  console.log(`  a cone from ${r1} to ${r2} m: ${(area / 1e6).toFixed(2)} km2 of mirror; as flat facets, 8 round the axis, each ${(2 * PI * 500 / 8).toFixed(0)} m wide, a true window ${deg(2 * PI * 500 / 8 / (R - 500)).toFixed(0)} deg wide that changes every ${(95 / 8).toFixed(0)} s as the floor turns under it`);
}
// (b) Flat periscope mirrors above the roof, turning with the ring: a 45 degree mirror 10 m over
// the crowns sends a line looking straight up along the axis, over the crowns and the end wall.
{
  const hm = gutterH + rise + 10, m = 20;   // J: a 20 m mirror (seen from below)
  const refl = 0.95;                         // J: a protected silver or enhanced aluminium mirror, 90 to 97%
  const up = (gf) => (1 - barToday / pitch) * gf(0) * refl;
  console.log(`\n=== 5b. A periscope mirror ${m} m across, ${hm} m up: a window ${deg(m / hm).toFixed(0)} deg across straight overhead; ${pct(up(glassKinds['four uncoated panes']))} through four uncoated panes, ${pct(up(glassKinds['coated 2 um, laminated (4 surfaces)']))} coated and laminated ===`);
}

// ---- 6. An observatory on the mast's tip ----
{
  const r = 25;                              // J: a dome 25 m in radius, room for a few hundred
  const area = 2 * PI * r ** 2;
  const lo = area * 400 * 1.5, hi = area * 800 * 1.5;   // J: the frame half again the glass
  console.log(`\n=== 6. A glass dome ${r} m in radius: ${(area).toFixed(0)} m2, ${(lo / 1e6).toFixed(1)} to ${(hi / 1e6).toFixed(1)} kt, ${(lo * 2 / 1e6).toFixed(0)} to ${(hi * 2 / 1e6).toFixed(0)} GWh; every line from its middle meets the glass straight on: ${pct((1 - barToday / pitch) * glassKinds['four uncoated panes'](0))} uncoated, ${pct((1 - barToday / pitch) * glassKinds['coated 2 um, laminated (4 surfaces)'](0))} coated and laminated ===`);
}

// ---- 7. What the coatings and the laminate cost ----
// A graded coating 2 um thick of porous silica, about half solid (J): 2 um x 2,200 kg/m3 x 0.5.
{
  const kgM2 = 2e-6 * 2200 * 0.5 * 8;
  const pvb = 2 * 1.52e-3 * 1070;   // S: PVB interlayer 1.52 mm, 1,070 kg/m3; two bonds
  console.log(`\n=== 7. Coatings on 8 surfaces ${(kgM2 * 1000).toFixed(0)} g a m2 of roof; the laminate's two interlayers ${pvb.toFixed(1)} kg a m2, against the panes' 400 to 800 ===`);
}
// The bars of turned vaults: steel a m2 of roof scales with the vault's radius.
for (const t of [{ name: 'today', r: vaultR }, ...turned.map((x) => ({ name: `turned ${x.P} m`, r: x.r }))]) {
  const areaSteel = air * pitch * t.r / steelS;   // m2 a bar
  console.log(`bars, ${t.name}: ${(areaSteel * 7850 / pitch).toFixed(0)} kg a m2 of roof`);
}
