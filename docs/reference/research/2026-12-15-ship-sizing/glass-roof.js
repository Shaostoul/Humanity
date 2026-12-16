// A roof close to the floor instead of flat end caps (2026-12-16), for master plan 3.21.
// The 1,000,000 ring: floor radius 7,765 m, width (axial length) 9,318 m, 1 g at the floor.
// Every figure here is derived; the pane figures wait for the glass-roof scan (F).
const g = 9.80665, PI = Math.PI, p = 101.3e3;          // Pa, the air inside
const R = 7765, W = 9318;
const STEEL = [355e6, 7850], CARBON = [1275e6, 1560];   // working stress Pa and density, as hull-materials.js: S690QL (F-structure F2), T700S composite (drum-limits F5)

console.log('1. ONE vault across the whole 9,318 m width (circular arc, rise h):');
for (const h of [100, 500, 2000, W / 2]) {
  const r = (W * W / 4 + h * h) / (2 * h), T = p * r;
  console.log(`   rise ${h.toFixed(0)} m: arc radius ${(r / 1000).toFixed(1)} km, pull ${(T / 1e6).toFixed(0)} MN per metre, carbon ${(T / CARBON[0]).toFixed(2)} m thick`);
}

console.log('2. MANY vaults side by side, valleys held down by columns (rib every 2 m, columns every 21 m along each valley):');
const b = 2, colEvery = 21;
for (const S of [48, 142.8, 300]) for (const k of [0.5, 0.25]) {   // k = rise / span (0.5 = semicircle)
  const h = k * S, r = (S * S / 4 + h * h) / (2 * h), T = p * r;
  const half = Math.asin(Math.min(1, S / 2 / r)), arc = 2 * r * half;
  const segArea = r * r * half - (S / 2) * (r - h);                 // air under one vault, m2 of section
  const meanH = segArea / S, rib = T * b;
  const col = p * S * colEvery;                                     // the column's pull, N
  console.log(`   span ${S} m, rise ${h.toFixed(0)} m: pull ${(T / 1e6).toFixed(2)} MN/m; a rib carries ${(rib / 1e6).toFixed(1)} MN: ` +
    `steel ${(rib / STEEL[0] * 1e4).toFixed(0)} cm2 (${(rib / STEEL[0] * STEEL[1] / b).toFixed(0)} kg per m2 of roof), carbon ${(rib / CARBON[0] * 1e4).toFixed(0)} cm2 (${(rib / CARBON[0] * CARBON[1] / b).toFixed(0)} kg/m2); ` +
    `roof ${(arc / S).toFixed(2)} m2 a m2 of floor; air ${meanH.toFixed(0)} m deep on average; a column holds ${(col / g / 1000).toFixed(0)} t-force`);
}

console.log('3. The shield ON the roof: 10 t of water per m2 of roof, in sealed cells, on the 142.8 m vaults (rise 36 m, gutters 30 m up):');
{
  const S = 142.8, h = 36, spring = 30, rr = (S * S / 4 + h * h) / (2 * h), half = Math.asin(S / 2 / rr), arcF = 2 * rr * half / S;
  const gr = g * (R - spring - h / 2) / R, wSurf = 10e3 * gr;                  // water's weight per m2 of roof surface, Pa
  const crown = p - wSurf, edge = p - wSurf * Math.cos(half), along = wSurf * Math.sin(half);
  const perFloor = 10e3 * arcF * gr;                                          // water weight per m2 of floor, Pa
  console.log(`   at the crown: air in ${(p / 1e3).toFixed(1)} kPa, water out ${(wSurf / 1e3).toFixed(1)} kPa, net ${(crown / 1e3).toFixed(1)} kPa in`);
  console.log(`   at the gutter (slope ${(half * 180 / PI).toFixed(0)} deg): net ${(edge / 1e3).toFixed(1)} kPa in across the glass, and ${(along / 1e3).toFixed(1)} kPa down the slope for the cell walls and ribs`);
  console.log(`   per m2 of floor: water ${(perFloor / 1e3).toFixed(1)} kPa out against air ${(p / 1e3).toFixed(1)} kPa in, net ${((perFloor - p) / 1e3).toFixed(1)} kPa out; a column is PUSHED with ${((perFloor - p) * S * 21 / g / 1000).toFixed(0)} t-force`);
  console.log(`   design cases: air with no water pulls a column ${(p * S * 21 / g / 1000).toFixed(0)} t-force; water with no air pushes it ${(perFloor * S * 21 / g / 1000).toFixed(0)} t-force`);
}

console.log('4. With no end caps, the ring is open at both ends: the share of space radiation (isotropic) reaching');
console.log('   a point on the floor straight through the open ends, never crossing the far side:');
function openShare(Rr, L, z0, n = 400000) {
  let open = 0, tot = 0; let seed = 12345; const rnd = () => (seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648;
  for (let i = 0; i < n; i++) {
    // cosine-weighted direction into the ring (flux through a level floor), inward normal -x
    const u = rnd(), v = rnd(), sr = Math.sqrt(u), phi = 2 * PI * v;
    const nx = Math.sqrt(1 - u), ty = sr * Math.cos(phi), tz = sr * Math.sin(phi);
    const dx = -nx, dy = ty, dz = tz;                                 // from the point (Rr, 0, z0)
    const t = 2 * Rr * (-dx) / (dx * dx + dy * dy);                   // where it meets the cylinder again
    const z = z0 + t * dz; tot++; if (Math.abs(z) > L / 2) open++;
  }
  return open / tot;
}
for (const [name, Rr, L] of [['10,000 ring', 1000, 1200], ['100,000 ring', 2465, 2958], ['1,000,000 ring', 7765, 9318]]) {
  console.log(`   ${name}: at the middle ${(openShare(Rr, L, 0) * 100).toFixed(0)}%, a quarter in ${(openShare(Rr, L, L / 4) * 100).toFixed(0)}%, at the edge ${(openShare(Rr, L, L / 2 - 1) * 100).toFixed(0)}%`);
}

console.log('5. Domed end caps and spin stability (a ring spins steadily only if its spin axis has the most inertia):');
// thin shells: the drum wall carries floor 3.974 + shield 10 t/m2; each cap carries shield 10 t/m2 (hull ignored)
function ratio(Rr, L, cap) {
  const sc = 13.974, se = 10;
  const mc = sc * 2 * PI * Rr * L; let Iz = mc * Rr * Rr, Ix = mc * (Rr * Rr / 2 + L * L / 12);
  if (cap === 'flat') { const md = se * PI * Rr * Rr; Iz += 2 * md * Rr * Rr / 2; Ix += 2 * md * (Rr * Rr / 4 + L * L / 4); }
  if (cap === 'hemisphere') { const mh = se * 2 * PI * Rr * Rr; Iz += 2 * mh * (2 / 3) * Rr * Rr; Ix += 2 * (mh * (5 / 12) * Rr * Rr + mh * Math.pow(L / 2 + Rr / 2, 2)); }
  return Iz / Ix;
}
for (const [name, Rr, L] of [['1,000,000 ring', 7765, 9318]]) for (const cap of ['flat', 'hemisphere'])
  console.log(`   ${name}, ${cap} caps: axial inertia / cross inertia = ${ratio(Rr, L, cap).toFixed(2)} (must stay above 1, with margin)`);
const sag = 34 * 34 / (8 * R); console.log(`6. A 34 m plot on the 1,000,000 ring sags ${(sag * 1000).toFixed(0)} mm below a straight line.`);

console.log('7. A full drum against a greenhouse roof (vaults of 142.8 m span and 36 m rise on 30 m columns), each ring size:');
for (const [name, Rr, L, homes] of [['Drum 1 ring (sector)', 250, 300, 496], ['10,000 ring', 1000, 1200, 7941], ['100,000 ring', 2465, 2958, 50000], ['1,000,000 ring', 7765, 9318, 500395]]) {
  const w = Math.sqrt(g / Rr), RsT = 287 * 288; let drumAir = 0; const n = 4000;
  for (let i = 0; i < n; i++) { const r = (i + 0.5) * Rr / n; drumAir += 1.225 * Math.exp(-(w * w / 2) * (Rr * Rr - r * r) / RsT) * 2 * PI * r * (Rr / n) * L; }
  const S = 142.8, h = 0.25 * S, rr = (S * S / 4 + h * h) / (2 * h), half = Math.asin(S / 2 / rr);
  const meanVault = (rr * rr * half - (S / 2) * (rr - h)) / S, spring = 30, roofAir = 1.225 * 2 * PI * Rr * L * (spring + meanVault);
  const N_AIR = 0.755, N_ROCK = 0.0024;                     // nitrogen's mass share of air; Bennu 0.23 to 0.25 wt% N (B, F3)
  const floor = 2 * PI * Rr * L, Rh = Rr + 20, arc = 2 * rr * half / S;
  const drumSkin = 2 * PI * Rh * L + 2 * PI * Rh * Rh, bandSkin = 2 * PI * Rh * L + arc * floor + 2 * 2 * PI * Rr * (spring + h);
  console.log('   ' + name + ':');
  for (const [kind, air, skin] of [['full drum, flat caps', drumAir, drumSkin], ['greenhouse roof', roofAir, bandSkin]])
    console.log('     ' + kind + ': air ' + (air / 1e9).toFixed(1) + ' Mt (' + (air / 1e3 / homes).toFixed(0) + ' t a person), nitrogen ' + (air * N_AIR / 1e3 / homes).toFixed(0) + ' t a person from ' +
      (air * N_AIR / N_ROCK / 1e3 / homes).toFixed(0) + ' t of Bennu-like rock; skin to shield ' + (skin / 1e6).toFixed(1) + ' km2 (' + (skin / floor).toFixed(2) + ' m2 a m2 of floor)');
  console.log('     the drum has ' + (drumAir / roofAir).toFixed(1) + ' times the roof\'s air');
}
console.log('   the greenhouse roof: lowest point 30 m over the cross paths, crown 66 m; plus about 15 t of air a person in the underside in every case');

console.log('8. The open ends again, counting every direction equally (dose to a person, an isotropic field):');
function openShareIso(Rr, L, z0, n = 400000) {
  let open = 0; let seed = 777; const rnd = () => (seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648;
  for (let i = 0; i < n; i++) {
    const cz = rnd(), phi = 2 * PI * rnd(), sz = Math.sqrt(1 - cz * cz);   // uniform over the upper hemisphere
    const dx = -cz, dy = sz * Math.cos(phi), dz = sz * Math.sin(phi);
    const t = 2 * Rr * (-dx) / (dx * dx + dy * dy), z = z0 + t * dz; if (Math.abs(z) > L / 2) open++;
  }
  return open / n;
}
console.log(`   any ring 1.2 radii long: at the middle ${(openShareIso(7765, 9318, 0) * 100).toFixed(0)}%, a quarter in ${(openShareIso(7765, 9318, 9318 / 4) * 100).toFixed(0)}%, at the edge ${(openShareIso(7765, 9318, 9318 / 2 - 1) * 100).toFixed(0)}%`);

console.log('9. Spin stability of the open band (floor, shield and roof all near the rim, no caps):');
{ const k = 9318 / 7765; console.log(`   axial / cross inertia = ${(1 / (0.5 + k * k / 12)).toFixed(2)}, against 1.32 for the drum with flat caps; it stays above 1 up to ${Math.sqrt(6).toFixed(2)} radii long`); }

console.log('10. The hull\'s hoop load at the 1,000,000 ring, per m2 of floor (floor and soil 3.974 t; shield 10 t; glass, ribs and mullions about 0.3 t, judgement):');
{
  const S = 142.8, h = 36, spring = 30, rr = (S * S / 4 + h * h) / (2 * h), half = Math.asin(S / 2 / rr), arcF = 2 * rr * half / S;
  const floor = 3.974e3 * g, shield = 10e3 * g, roofW = 10e3 * arcF * g * (R - spring - h / 2) / R, glass = 0.3e3 * g, airW = 1.225 * 55 * g;
  const tieGap = 20 + spring + h / 2;                              // hull to roof, m: the air's net push on a tied band is p times this over R
  const cases = [['full drum, shield on the ring', floor + shield + p], ['roof with water, shield on the ring', floor + shield + roofW + glass + airW + p * tieGap / R],
                 ['full drum, still shield', floor + p], ['roof, still shield', floor + glass + airW + p * tieGap / R]];
  for (const [n, q] of cases) console.log('   ' + n + ': ' + (q / 1e3).toFixed(0) + ' kPa');
}

console.log('11. Heat: the roof sees cold space through the open ends (1,000,000 ring, one ring):');
{
  let sum = 0, n = 20; for (let i = 0; i < n; i++) sum += openShare(7765, 9318, -9318 / 2 + (i + 0.5) * 9318 / n, 100000); const F = sum / n;
  const sigma = 5.670e-8, T = 293, glassArea = 1.16 * 2 * PI * R * W;          // m2 of roof
  const lamps = 55.6e9 / 2;                                                        // W, 3.20.1: food under lamps, half the module
  console.log(`   share of the roof's view that is open space, averaged over the width: about ${(F * 100).toFixed(0)}% (the vaults' sides see each other too, so take about half)`);
  for (const [kind, eps] of [['bare glass, emissivity about 0.9 (from memory, to check)', 0.9], ['a low-emissivity coating, about 0.1 (from memory, to check)', 0.1]]) {
    const q = eps * sigma * Math.pow(T, 4) * 0.5;
    console.log(`   ${kind}: ${q.toFixed(0)} W per m2, ${(q * glassArea / 1e9).toFixed(0)} GW from the ring, against ${(lamps / 1e9).toFixed(1)} GW of lamp heat`);
  }
  const need = lamps / (sigma * Math.pow(T, 4) * 0.5 * glassArea);
  console.log(`   an emissivity of about ${need.toFixed(2)} would let the roof carry away all the lamp heat at 20 C: the roof as the ring's radiator`);
}
