// lamps.js: the lamps that make a ring's day at a stop between two stars (master plan 1.26, 2026-12-23):
// where they hang, how bright they look, how small a patch one can light, and what stays lit when reactors
// are lost. It takes cooling.js's ring and light and the game's own garden plans.
//
// Run: node lamps.js (about a second). Each input says where it comes from (S sourced, D derived elsewhere in this research, the
// master plan or the game's own files, J judgement).
const fs = require('fs'), path = require('path');
const G = path.join(__dirname, '../../../../data/homes/gardens');
const f = (x, d = 0) => x.toLocaleString('en-US', { minimumFractionDigits: d, maximumFractionDigits: d });

// ---- The ring ----
const homes = 16577, ringL = 2670, floor = 2 * Math.PI * 2286 * ringL;         // D: cooling.js; m, m2
const lux = 32000, lampW = lux / 54 / 2.8, day = 13;                              // D: sunline.ron's day; W of electricity a m2 of floor; hours
const barEvery = 2, barW = 0.38, spring = 30, rise = 36, span = 222;              // D: gen_rules.ron and steel_ship.ron: m
const best = 302, reactors = 34;                                                  // D: ship_power.ron: MW, a ring
const dayUse = 153, dry = 124.8;                                                  // D: MW a ring by day for homes and machines, and how much of that is drying the air (cooling.js)
const least = 400, leastW = 2.5;                                                  // D: lux of a dimmed place, and its W/m2 (3.18.1)

console.log('--- the lamps ---');
console.log(`${f(lampW, 1)} W of lamp a m2 of floor, ${f(lampW * floor / 1e6)} MW a ring; a strip under each roof bar, ${f(floor / barEvery / 1000)} km of it a ring, ${f(lampW * barEvery)} W a metre`);
console.log(`in lengths of ${barEvery} m: ${f(floor / barEvery ** 2 / 1e6, 1)} million a ring, ${f(floor / barEvery ** 2 / homes)} a home, ${f(lampW * barEvery ** 2)} W each`);

// ---- The roof over the floor: a round vault, its height by where you stand under it ----
const R = (span * span / 4 + rise * rise) / (2 * rise);
const height = (x) => spring + rise - (R - Math.sqrt(R * R - (x - span / 2) ** 2));
const hs = Array.from({ length: 222 }, (_, i) => height(i + 0.5)), meanH = hs.reduce((a, b) => a + b) / hs.length;
console.log(`the roof is ${spring} to ${spring + rise} m up, ${f(meanH)} on average`);

// ---- How bright a lamp looks, and how small a patch it can light ----
// A lamp that fills a cone evenly, half-angle t: E = pi L sin2(t) x the share of the roof its strips fill.
const lamp = (t) => { const s = Math.sin(t * Math.PI / 180) ** 2; return lux / (Math.PI * s * barW / barEvery); };
console.log('\n--- aimed straight down: the cone, how bright the strips look inside it, the patch one lights, a shadow\'s soft edge ---');
for (const t of [3, 4, 6, 10, 30, 90]) {
  const k = Math.tan(Math.min(t, 89) * Math.PI / 180);
  console.log(`${t} degrees either side: ${f(lamp(t) / 1e6, 2)} million cd/m2 (the Sun's disc is 1,600)` + (t < 40 ? `; ${f(spring * k, 1)} to ${f((spring + rise) * k, 1)} m either side; behind a person's head 1.7 m up ${f(2 * 1.7 * k * 100)} cm, behind a tree 4 m up ${f(2 * 4 * k * 100)}` : ''));
}

// ---- The plots: what stands where, each bed and crown a rectangle in metres on the plot of 34 x 55 m ----
const PX = 34, PZ = 55, S = 0.5;
const read = (n) => fs.readFileSync(path.join(G, n + '.ron'), 'utf8').replace(/\/\/.*/g, '');
const num = (m, i) => Number(m[i]);
function targets(names) {
  const beds = [], trees = [], put = (list, x, z, w, d) => list.push([x - w / 2, z - d / 2, x + w / 2, z + d / 2]);
  const big = /^(apple|pear|fig|orange|lemon|banana)$/, small = /^(coffee|raspberry|gooseberry)$/;
  const plant = (id, x, z) => { if (big.test(id)) put(trees, x, z, 3, 3); else if (small.test(id)) put(trees, x, z, 1.2, 1.2); };   // J: cooling.js's lamp areas
  for (const n of names) {
    const t = read(n);
    for (const m of t.matchAll(/origin: \(([\d.]+), ([\d.]+)\), rows: (\d+), cols: (\d+), spacing: \(([\d.]+), ([\d.]+)\)([^\n]*)/g)) {
      const turned = /rotation: (90|270)/.test(m[7]);
      for (let r = 0; r < num(m, 3); r++) for (let c = 0; c < num(m, 4); c++) put(beds, num(m, 1) + c * num(m, 5), num(m, 2) + r * num(m, 6), turned ? 1 : 2, turned ? 2 : 1);
    }
    for (const m of t.matchAll(/\(plant: "([a-z_]+)", at: \(([\d.]+), ([\d.]+)\)/g)) plant(m[1], num(m, 2), num(m, 3));
    for (const m of t.matchAll(/\(plant: "([a-z_]+)", from: \(([\d.]+), ([\d.]+)\), to: \(([\d.]+), ([\d.]+)\), every: ([\d.]+)/g)) {
      const [x0, z0, x1, z1, e] = [2, 3, 4, 5, 6].map((i) => num(m, i)), L = Math.hypot(x1 - x0, z1 - z0);
      for (let d = 0; d <= L + 1e-4; d += e) plant(m[1], x0 + (x1 - x0) * d / L, z0 + (z1 - z0) * d / L);
    }
  }
  return { beds, trees };
}
const glass = ['under_glass_cool', 'under_glass_temperate', 'under_glass_tropical', 'under_glass_warm'];
const dealt = { kitchen_garden: 2, market_garden: 2, orchard: 1, lawn_and_beds: 1, wild_garden: 1 };   // D: data/homes/variety/homestead.ron
const plots = Object.entries(dealt).map(([n, w]) => ({ n, w: w / 7, ...targets([n, ...glass]) }));
const mean = (g) => plots.reduce((a, p) => a + p.w * g(p), 0);
console.log('\n--- a plot of 1,870 m2, by the garden plans ---');
const sum = (list) => list.reduce((a, r) => a + (r[2] - r[0]) * (r[3] - r[1]), 0);
console.log(`beds ${f(mean((p) => sum(p.beds)))} m2 (in the open and under glass), trees and bushes ${f(mean((p) => sum(p.trees)))}; the whole floor is ${f(floor / homes)} m2 a home`);

// ---- What stays lit when the rest goes dim: a lamp is on when any of what must stay lit is in its 2 x 2 m ----
// Where the lamps' squares fall on a plot is not settled, so every sum is the average over 16 places. The plots repeat, so
// the edge of one is the edge of the next (wrapped round).
const NX = PX / S, NZ = PZ / S, wrap = (a, n) => ((a % n) + n) % n;
function lit(want, t, grow = 0) {                                                 // want: rectangles; grow: this many lamps round them too
  const r = meanH * Math.tan(t * Math.PI / 180) / S, disc = []; let cells = 0;     // the patch at the roof's mean height, an even disc, as rows of [y, half its width]
  for (let y = -Math.floor(r); y <= r; y++) { const h = Math.floor(Math.sqrt(r * r - y * y)); disc.push([y, h]); cells += 2 * h + 1; }
  let area = 0, got = 0, low = 0;
  for (let ox = 0; ox < 4; ox++) for (let oz = 0; oz < 4; oz++) {
    let on = new Uint8Array(NX * NZ);
    const light = (x0, z0) => { for (let j = 0; j < 4; j++) for (let i = 0; i < 4; i++) on[wrap(z0 + j, NZ) * NX + wrap(x0 + i, NX)] = 1; };
    const sq = (v, o) => Math.floor((v / S - o) / 4) * 4 + o;                     // the first half metre of the lamp square a place is in
    for (const [x0, z0, x1, z1] of want) for (let z = sq(z0 + 1e-6, oz); z * S < z1 - 1e-6; z += 4) for (let x = sq(x0 + 1e-6, ox); x * S < x1 - 1e-6; x += 4) light(x, z);
    for (let g = 0; g < grow; g++) {
      const was = on; on = was.slice();
      for (let j = 0; j < NZ; j++) for (let i = 0; i < NX; i++) if (was[j * NX + i]) for (const [x, y] of [[4, 0], [-4, 0], [0, 4], [0, -4]]) on[wrap(j + y, NZ) * NX + wrap(i + x, NX)] = 1;
    }
    let all = 0, n = 0, worst = 1;
    const upTo = new Int32Array(NZ * (3 * NX + 1));                               // each row three times over, added up, so a stretch of it is one take-away
    for (let j = 0; j < NZ; j++) for (let i = 0; i < 3 * NX; i++) upTo[j * (3 * NX + 1) + i + 1] = upTo[j * (3 * NX + 1) + i] + on[j * NX + i % NX];
    for (const [x0, z0, x1, z1] of want) for (let z = z0 + 0.25; z < z1; z += S) for (let x = x0 + 0.25; x < x1; x += S) {
      let a = 0; const i = Math.floor(x / S) + NX, j = Math.floor(z / S);
      for (const [dy, h] of disc) { const row = wrap(j + dy, NZ) * (3 * NX + 1); a += upTo[row + i + h + 1] - upTo[row + i - h]; }
      a /= cells; all += a; n++; if (a < worst) worst = a;
    }
    area += on.reduce((a, b) => a + b, 0) * S * S / 16; got += all / n / 16; low += worst / 16;
  }
  return { area, got, low };
}
const other = floor / homes;                                                      // m2 of floor a home
const need = (area, dryShare) => (homes * (area * lampW + (other - area) * leastW) / 1e6 + dayUse - dry * (1 - dryShare)) / best;
console.log('\n--- the beds alone, then the beds, trees and bushes: lamps on, the light they get, the reactors ---');
for (const t of [3, 4, 6, 10]) for (const [what, pick] of [['beds', (p) => p.beds], ['beds, trees and bushes', (p) => [...p.beds, ...p.trees]]]) {
  const r = plots.map((p) => ({ w: p.w, ...lit(pick(p), t) })), m = (g) => r.reduce((a, q) => a + q.w * g(q), 0), area = m((q) => q.area);
  console.log(`${t} degrees, ${what}: lamps over ${f(area)} m2 a home (${f(area / other * 100)}% of the floor); they get ${f(m((q) => q.got) * 100)}% of the day's light, the worst spot ${f(m((q) => q.low) * 100)}%; ${f(need(area, area / other), 1)} reactors of ${reactors}`);
}
console.log(`the whole floor: ${f(need(other, 1), 1)} reactors; from the spine, through the glass roof that passes 72%, ${f((homes * other * lampW / 0.72 / 1e6 + dayUse) / best, 1)}`);
const far = 0.04;                                                                 // D: the far side's light on a floor through both roofs, a share of its own (ship-generator.md 3f's sums)
for (const [what, pick] of [['the beds', (p) => p.beds], ['the beds and trees', (p) => [...p.beds, ...p.trees]]]) {
  const share = plots.reduce((a, p) => a + p.w * lit(pick(p), 4).area, 0) / other, street = least + far * (share * lux + (1 - share) * least);
  console.log(`with ${what} lit, a dim street has ${f(street)} lux with the far side's light: ${f(lux / street)} times darker than daylight`);
}
console.log('at 4 degrees, with the lamps round them on too:');
for (const grow of [1, 2]) for (const [what, pick] of [['beds', (p) => p.beds], ['beds, trees and bushes', (p) => [...p.beds, ...p.trees]]]) {
  const r = plots.map((p) => ({ w: p.w, ...lit(pick(p), 4, grow) })), m = (g) => r.reduce((a, q) => a + q.w * g(q), 0), area = m((q) => q.area);
  console.log(`${what}, ${grow * barEvery} m round them: lamps over ${f(area)} m2 a home; they get ${f(m((q) => q.got) * 100)}%, the worst spot ${f(m((q) => q.low) * 100)}%; ${f(need(area, area / other), 1)} reactors`);
}

// ---- The steps: how bright each kind of ground is with fewer reactors running (data/ship/lamps.ron's order and areas) ----
const area = (pick) => { const r = plots.map((p) => p.w * lit(pick(p), 4).area); return r.reduce((a, b) => a + b); };
const A = { beds: area((p) => p.beds), trees: 0, lawns: 0 };
A.trees = area((p) => [...p.beds, ...p.trees]) - A.beds; A.lawns = other - A.beds - A.trees;
console.log(`\n--- lamps over ${f(A.beds)} m2 a home of beds, ${f(A.trees)} of trees and bushes, ${f(A.lawns)} of lawns, streets and roofs: the light left, lux ---`);
for (const n of [34, 28, 24, 21, 18, 14, 12, 10, 8, 6, 3]) {
  let left = n * best * 1e6 / homes - dayUse * 1e6 / homes;                        // W a home for lamps; the drying kept whole, so this errs a little dark
  const w = {}; for (const g of ['beds', 'trees', 'lawns']) { w[g] = A[g] * leastW; left -= w[g]; }
  for (const g of ['beds', 'trees', 'lawns']) { const more = Math.max(0, Math.min(left, A[g] * (lampW - leastW))); w[g] += more; left -= more; }
  const lx = (g) => least + (w[g] / A[g] - leastW) / (lampW - leastW) * (lux - least);
  console.log(`${String(n).padStart(2)} running: lawns and streets ${f(lx('lawns')).padStart(6)}, trees ${f(lx('trees')).padStart(6)}, beds ${f(lx('beds')).padStart(6)}`);
}
