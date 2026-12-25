// bow-mast.js: the bow mast, its turning mirror and the observatory (master plan 1.26, 2026-12-23).
//
// Asked by the ship generator's lane: how far ahead the mirror stands, how the mast holds it, where the dome
// sits and what its glass is. Run: node bow-mast.js. S sourced, D derived elsewhere in the plan or this
// research, J judgement. "Ahead" is metres ahead of the bow ring's bow end, along the axis. Corrected the same day
// after an independent check: the sways count the cone, and the film's distance, the spokes and the bars' bend are new.

const deg = 180 / Math.PI, PI = Math.PI;
const f = (x, d = 0) => x.toLocaleString('en-US', { minimumFractionDigits: d, maximumFractionDigits: d });

// ---- The ship (1.14, 1.19, 3.21.3) ----
const FLOOR = 2286, CROWN = 2220, LEN = 2670, GAP = 80;       // D: floor and roof crown radii, ring length, gap, m
const WALL_IN = 2256;                                         // D: the glazed front wall's top, 30 m up (1.21)
const SPINE = 150;                                            // D: spine radius, m (1.19)
const TRAIN = 2 * LEN + GAP;                                  // D: bow end to the stern ring's stern end, m
const SPIN_S = 95;                                            // D: one turn, s
const SHIP_KG = 0.89e12;                                      // D: the generator's steel ship
// ---- The beam (1.19) ----
const BEAM = 300, COLLECTOR = 78e6;                           // D: outer radius, m; film, m2
const SUN = 1361, C = 299792458, SUN_HALF = 0.2666 / deg;     // S: W/m2; m/s; the Sun's half width
const PLANT_LIGHT = 0.366;                                    // D: the share of the Sun's light plants use, all that is sent on (3.22.9)
// ---- Chosen here (J) ----
const CLEAR = 100;                                            // the whole mirror stands this far ahead of the ring's end
const MAST_R = 20, MAST_WALL = 0.025, CONE = 60;              // a steel tube 40 m across, and the cone from the spine to it
const DOME_R = 25;                                            // 1.21's
const DOME_PAST = 100;                                        // the ball's middle past the mirror's front edge
const MIRROR_KG_M2 = 25;                                      // the James Webb telescope's primary is about 28 (S, from memory)
// ---- Steel and glass (gen_rules.ron) ----
const SIGMA = 355e6, RHO = 7850, E = 210e9, AIR = 101325;
const GLASS_KG_M2 = 675, PANE_M = 2, PANE_LONG = 3;           // D: the roof's stack, 27 cm; its panes 2 x 3 m

console.log('--- the light: how narrow a beam can be ---');
const beamM2 = PI * (BEAM ** 2 - SPINE ** 2);
const suns = COLLECTOR / beamM2;
const spread = Math.asin(Math.sqrt(suns) * Math.sin(SUN_HALF));
console.log(`${f(suns)} suns in ${f(beamM2)} m2, so its rays lean up to ${f(spread * deg, 1)} degrees either way at best (squeezing light widens it)`);
const filmR = Math.sqrt(COLLECTOR / PI);
for (const km of [10, 20, filmR / Math.tan(spread) / 1000]) console.log(`  a flat mirror, the film ${f(km)} km off: its rays lean ${f(Math.atan(filmR / km / 1000) * deg, 1)} degrees, and the beam is ${f(BEAM + (TRAIN + 400) * filmR / km / 1000)} m in radius at the stern`);
console.log(`  power in it: ${f(suns * PLANT_LIGHT)} suns' worth, ${f(suns * SUN * PLANT_LIGHT / 1000)} kW a m2, ${f(COLLECTOR * SUN * PLANT_LIGHT / 1e9)} GW in all`);

console.log('\n--- the mirror ---');
const mid = BEAM + CLEAR;                                     // at 45 degrees it reaches as far fore and aft as it is wide
console.log(`at 45 degrees, a beam ${BEAM} m in radius takes an ellipse ${2 * BEAM} x ${f(2 * BEAM * Math.SQRT2)} m, reaching ${BEAM} m fore and aft of its middle`);
console.log(`its middle ${mid} m ahead: near edge ${mid - BEAM} m ahead, far edge ${mid + BEAM}; its hole ${2 * SPINE} x ${f(2 * SPINE * Math.SQRT2)} m`);
for (const [who, d] of [['front wall', 0], ['middle of the bow ring', LEN / 2], ['far end of the bow ring', LEN], ['middle of the stern ring', LEN * 1.5 + GAP]]) {
  const a = d + mid, far = Math.hypot(FLOOR, a);
  console.log(`  from the ${who}: ${f(Math.atan(FLOOR / a) * deg)} degrees up, ${f(2 * Math.atan(BEAM / far) * deg, 1)} across; the mast ${f(2 * MAST_R / far * deg, 1)} wide, the dome (at ${f(Math.atan(FLOOR / (d + mid + BEAM + DOME_PAST)) * deg)} up) ${f(2 * DOME_R / Math.hypot(FLOOR, d + mid + BEAM + DOME_PAST) * deg, 1)}`);
}
const at = (d) => BEAM + (mid + BEAM + d) * Math.tan(spread);
console.log(`the beam grows to ${f(at(0))} m in radius at the bow end and ${f(at(TRAIN))} at the stern ring's far end, inside the roof's ${CROWN}`);
// The generator's spokes and spoke lifts at each ring's end by the hub (parts.rs: one a 130 m of rim, 4 m wide; 18 lifts of 6 m).
const spokes = Math.ceil(2 * PI * FLOOR / 130) * 4 + 18 * 6;
const behind = (d) => { const r1 = at(d); return spokes * (r1 - SPINE) / (PI * (r1 ** 2 - SPINE ** 2)); };
console.log(`bare spokes would stop ${f(100 * behind(LEN))}% of it at the bow ring's end by the hub, and ${f(100 * (1 - (1 - behind(LEN)) * (1 - behind(LEN + GAP))))}% before the stern ring`);
for (const turn of [0, 90, 180]) { // the floor turns under the still mirror: how long its long side looks from the middle of the bow ring
  const a = LEN / 2 + mid, far = Math.hypot(FLOOR, a), face = Math.abs(FLOOR * Math.cos(turn / deg) + a) / far / Math.SQRT2;
  console.log(`  from the middle of the bow ring, ${turn} degrees round: ${f(2 * Math.atan(BEAM * Math.SQRT2 * face / far) * deg, 1)} degrees the other way${FLOOR * Math.cos(turn / deg) + a < 0 ? ', its back' : ''}`);
}
const mirrorM2 = beamM2 * Math.SQRT2, onIt = suns * SUN * PLANT_LIGHT / Math.SQRT2;
for (const lost of [0.005, 0.03]) console.log(`  it takes ${f(onIt / 1000)} kW a m2 of plants' light; losing ${lost * 100}% it runs at ${f((onIt * lost / (2 * 0.8 * 5.67e-8)) ** 0.25 - 273.15)} C, shedding from both faces`);
for (const s of [0.001, 0.01]) console.log(`  scattering ${s * 100}% it looks ${f(onIt * s * 216 / PI)} cd/m2 (sunlit white paper about 25,000)`);
console.log(`  the mast stands before the mirror's near half: ${f(100 * 2 * MAST_R * (BEAM - SPINE) / beamM2, 1)}% of the beam`);
const first = CLEAR - BEAM * Math.tan(spread), last = mid + BEAM + BEAM * Math.tan(spread);
console.log(`  light crosses the axis from ${f(first)} m ahead; past the mirror's front edge a stray ray could reach ${f(last)}`);

console.log('\n--- the observatory ---');
const ball = mid + BEAM + DOME_PAST, cut = Math.sqrt(DOME_R ** 2 - MAST_R ** 2), h = DOME_R + cut;
console.log(`the ball's middle ${ball} m ahead, cut ${cut} m behind it where it is ${2 * MAST_R} m across, as wide as the mast; glass ${h} m of its ${2 * DOME_R}, tip ${ball + DOME_R}; ${f(ball - cut - last)} m clear of a stray ray`);
const back = Math.atan(MAST_R / cut);                         // angle off straight astern where the glass begins
console.log(`from its middle the glass runs to ${f(180 - back * deg)} degrees from dead ahead`);
const ringAt = (r, d) => Math.atan(r / (ball + d)) * deg;
console.log(`the bow ring's front wall stands ${f(180 - ringAt((FLOOR + WALL_IN) / 2, 0), 1)} degrees from dead ahead, ${f(Math.hypot(FLOOR, ball))} m away, once round in ${SPIN_S} s`);
console.log(`through the ring's open end its roof is in sight for the first ${f(CROWN / Math.tan(back) - ball)} m and its floor for ${f(FLOOR / Math.tan(back) - ball)}, looked at from ${f(back * deg)} to ${f(ringAt(CROWN, 0))} degrees steep`);
for (const a of [back * deg, 60, 65, ringAt(CROWN, 0)]) { const d = BEAM / Math.tan(a / deg), c = (ball - mid - d) / BEAM; console.log(`  at ${f(a)} degrees off astern the mirror hides ${c >= 1 ? 0 : f(2 * Math.acos(Math.max(-1, c)) * deg / 3.6)}% of the way round`); }
const glassM2 = 2 * PI * DOME_R * h, T = AIR * DOME_R / 2;
console.log(`glass ${f(glassM2)} m2, ${f(glassM2 * GLASS_KG_M2 / 1e6, 1)} kt; the air pulls ${f(T / 1e6, 2)} MN a metre each way`);
const rod = (N) => 2 * Math.sqrt(N / SIGMA / PI) * 1000;
console.log(`bars in squares 2 m apart: ${f(T * 2 / 1e6, 2)} MN each, ${f(rod(T * 2))} mm across; the front wall's are 150, the roof's 380`);

// A ball of triangles (a geodesic of N cuts an edge), a pane dead ahead. The same glass carries a triangle as it does a
// 2 x 3 m pane when 0.1554 h^2 = 0.4872 x 2^2, h being the triangle's height and not its side (S, from memory: Timoshenko's
// 0.0259 q h^2 for an even triangle and Roark's flat plates, both held at their edges). Its middle agrees: (1 + 0.3) / 54.
const triMax = PANE_M * Math.sqrt(0.4872 / 0.1554) / (Math.sqrt(3) / 2);
const g = (1 + Math.sqrt(5)) / 2, norm = (v) => { const l = Math.hypot(...v); return v.map((x) => x / l); };
const V = [[0, 1, g], [0, -1, g], [0, 1, -g], [0, -1, -g], [1, g, 0], [-1, g, 0], [1, -g, 0], [-1, -g, 0], [g, 0, 1], [-g, 0, 1], [g, 0, -1], [-g, 0, -1]].map(norm);
const D = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
const edge = Math.min(...V.slice(1).map((v) => D(V[0], v))) + 1e-6, faces = [];
for (let i = 0; i < 12; i++) for (let j = i + 1; j < 12; j++) for (let k = j + 1; k < 12; k++) if (D(V[i], V[j]) < edge && D(V[j], V[k]) < edge && D(V[i], V[k]) < edge) faces.push([V[i], V[j], V[k]]);
const tip = norm(faces[0].reduce((s, v) => s.map((x, i) => x + v[i]), [0, 0, 0]));
console.log(`a triangle may be ${f(triMax, 2)} m a side in the roof's own glass:`);
for (const N of [7, 8, 10]) {
  const sides = new Map(); let panes = 0;
  for (const [A, B, Cc] of faces) {
    const p = (i, j) => norm(A.map((_, k) => (A[k] * (N - i - j) + B[k] * i + Cc[k] * j) / N));
    const tri = (a, b, c) => {
      const m = norm(a.map((_, k) => a[k] + b[k] + c[k]));
      if (m[0] * tip[0] + m[1] * tip[1] + m[2] * tip[2] > -cut / DOME_R) panes++;
      for (const [u, v] of [[a, b], [b, c], [a, c]]) sides.set([u, v].map((q) => q.map((x) => x.toFixed(5).replace('-0.00000', '0.00000')).join()).sort().join('|'), D(u, v) * DOME_R);
    };
    for (let i = 0; i < N; i++) for (let j = 0; j < N - i; j++) { tri(p(i, j), p(i + 1, j), p(i, j + 1)); if (i + j < N - 1) tri(p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)); }
  }
  const s = [...sides.values()], max = Math.max(...s), mean = s.reduce((a, b) => a + b) / s.length;
  const N1 = T * max / Math.sqrt(3), bar = Math.ceil(rod(N1) / 10) * 10;
  console.log(`  ${N} cuts: ${faces.length * N * N} on a whole ball (${s.length} bars), ${panes} in the glass; sides ${f(Math.min(...s), 2)} to ${f(max, 2)} m, mean ${f(mean, 2)}; bars up to ${f(N1 / 1e6, 2)} MN, ${f(rod(N1))} mm, so ${bar}; hiding ${f(100 * 3 * bar / 1000 / (mean * Math.sqrt(3) / 2))}% straight on; a pane dead ahead: ${N % 3 !== 0}`);
}
// A bar straight between two joints also bends under its panes: a third of each, heaviest at the middle, its ends held.
const side = 3.3, W = 2 / 3 * Math.sqrt(3) / 4 * side ** 2 * AIR, Mend = 5 / 48 * W * side, pull = T * side / Math.sqrt(3);
for (const d of [0.10, 0.18]) console.log(`a straight bar ${f(side, 1)} m long and ${d * 100} cm across: ${f((pull / (PI * d * d / 4) + Mend / (PI * d ** 3 / 32)) / 1e6)} MPa of ${f(SIGMA / 1e6)}; one that follows the ball, ${f(pull / (PI * d * d / 4) / 1e6)}, bowed ${f(side ** 2 / 8 / DOME_R * 100, 1)} cm`);
console.log(`the ball's steel end, inside the mast: ${f(T / SIGMA * 1000, 1)} mm for the air alone`);

console.log('\n--- the mast: how stiff ---');
const mirrorKg = mirrorM2 * MIRROR_KG_M2, domeKg = glassM2 * GLASS_KG_M2 * 1.2; // J: a fifth over for bars, deck and shutters
const sway = (r, t) => {                                      // first mode of cone and tube held at 0, by its bending under its own shape
  const L = ball, n = 400, dx = L / n, wide = (x) => (x < CONE ? SPINE + (r - SPINE) * x / CONE : r);
  const I = Array.from({ length: n + 1 }, (_, i) => PI * wide(i * dx) ** 3 * t), m = I.map((_, i) => 2 * PI * wide(i * dx) * t * RHO * dx);
  m[Math.round(mid / dx)] += mirrorKg; m[n] += domeKg;
  let y = m.map((_, i) => (i / n) ** 2), w2 = 0;
  for (let it = 0; it < 30; it++) {
    const F = m.map((q, i) => q * y[i]);
    const M = F.map((_, i) => F.reduce((s, q, j) => (j > i ? s + q * (j - i) * dx : s), 0));
    let slope = 0, u = 0; const z = [0];
    for (let i = 1; i <= n; i++) { slope += (M[i - 1] / I[i - 1] + M[i] / I[i]) / 2 / E * dx; u += slope * dx; z.push(u); }
    w2 = 1 / z[n] * y[n]; y = z.map((q) => q / z[n]);
  }
  return 2 * PI / Math.sqrt(w2);
};
const grows = (own, push) => 1 / Math.abs(1 - (own / push) ** 2); // how much a steady push in time with `push` is magnified
for (const [r, t] of [[10, 0.02], [15, 0.025], [MAST_R, MAST_WALL], [25, 0.025]]) { const s = sway(r, t); console.log(`  ${2 * r} m across, ${t * 1000} mm wall: ${f(2 * PI * r * t * RHO * ball / 1e6, 1)} kt, one sway in ${f(s)} s; a push every ${SPIN_S} s grows ${f(grows(s, SPIN_S), 2)} times, every ${f(SPIN_S / 2)} s ${f(grows(s, SPIN_S / 2), 2)}`); }
console.log(`  the rings turn once in ${SPIN_S} s, and the two pass each other every ${f(SPIN_S / 2)}`);
const mastKg = 2 * PI * MAST_R * MAST_WALL * RHO * ball, all = mirrorKg + domeKg + mastKg;
console.log(`mirror ${f(mirrorM2)} m2 at ${MIRROR_KG_M2} kg: ${f(mirrorKg / 1e6, 1)} kt; observatory ${f(domeKg / 1e6, 1)} kt; mast ${f(mastKg / 1e6, 1)} kt; in all ${f(all / 1e6)} kt, ${f(100 * all / SHIP_KG, 4)}% of the ship`);
console.log(`the light pushes on the mirror with about ${f(Math.SQRT2 * COLLECTOR * SUN * PLANT_LIGHT / C)} N`);
