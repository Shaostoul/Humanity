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
const homes = 17055, ringL = 2670, floor = 2 * Math.PI * 2286 * ringL;         // D: cooling.js; m, m2
const lux = 32000, lampW = lux / 54 / 2.8, day = 13;                              // D: sunline.ron's day; W of electricity a m2 of floor; hours
const barEvery = 2, barW = 0.38, spring = 30, rise = 36, span = 222;              // D: gen_rules.ron and steel_ship.ron: m
const best = 302, reactors = 35;                                                  // D: ship_power.ron: MW, a ring
const usual = 153, dry = 124.6;                                                   // D: MW a ring by day: homes and machines, and drying the air (cooling.js)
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

// ---- The plots: what stands where, on a grid of 0.5 m ----
const S = 0.5, W = 68, H = 110;                                                   // the plot 34 x 55 m
const read = (n) => fs.readFileSync(path.join(G, n + '.ron'), 'utf8').replace(/\/\/.*/g, '');
const num = (m, i) => Number(m[i]);
function targets(names) {
  const bed = new Uint8Array(W * H), tree = new Uint8Array(W * H);
  const put = (g, x, z, w, d) => { for (let i = Math.max(0, Math.round((x - w / 2) / S)); i < Math.min(W, Math.round((x + w / 2) / S)); i++) for (let j = Math.max(0, Math.round((z - d / 2) / S)); j < Math.min(H, Math.round((z + d / 2) / S)); j++) g[j * W + i] = 1; };
  const big = /^(apple|pear|fig|orange|lemon|banana)$/, small = /^(coffee|raspberry|gooseberry)$/;
  const plant = (id, x, z) => { if (big.test(id)) put(tree, x, z, 3, 3); else if (small.test(id)) put(tree, x, z, 1.2, 1.2); };   // J: cooling.js's lamp areas
  for (const n of names) {
    const t = read(n);
    for (const m of t.matchAll(/origin: \(([\d.]+), ([\d.]+)\), rows: (\d+), cols: (\d+), spacing: \(([\d.]+), ([\d.]+)\)/g))
      for (let r = 0; r < num(m, 3); r++) for (let c = 0; c < num(m, 4); c++) put(bed, num(m, 1) + c * num(m, 5), num(m, 2) + r * num(m, 6), 2, 1);
    for (const m of t.matchAll(/\(plant: "([a-z_]+)", at: \(([\d.]+), ([\d.]+)\)/g)) plant(m[1], num(m, 2), num(m, 3));
    for (const m of t.matchAll(/\(plant: "([a-z_]+)", from: \(([\d.]+), ([\d.]+)\), to: \(([\d.]+), ([\d.]+)\), every: ([\d.]+)/g)) {
      const [x0, z0, x1, z1, e] = [2, 3, 4, 5, 6].map((i) => num(m, i)), L = Math.hypot(x1 - x0, z1 - z0);
      for (let d = 0; d <= L + 1e-4; d += e) plant(m[1], x0 + (x1 - x0) * d / L, z0 + (z1 - z0) * d / L);
    }
  }
  return { bed, tree };
}
const glass = ['under_glass_cool', 'under_glass_temperate', 'under_glass_tropical', 'under_glass_warm'];
const dealt = { kitchen_garden: 2, market_garden: 2, orchard: 1, lawn_and_beds: 1, wild_garden: 1 };   // D: data/homes/variety/homestead.ron
const sum = (g) => g.reduce((a, b) => a + b, 0) * S * S;
const plots = Object.entries(dealt).map(([n, w]) => ({ n, w: w / 7, ...targets([n, ...glass]) }));
const mean = (g) => plots.reduce((a, p) => a + p.w * g(p), 0);
console.log('\n--- a plot of 1,870 m2, by the garden plans ---');
console.log(`beds ${f(mean((p) => sum(p.bed)))} m2 (in the open and under glass), trees and bushes ${f(mean((p) => sum(p.tree)))}; the whole floor is ${f(floor / homes)} m2 a home`);

// ---- What stays lit when the rest goes dim: a lamp is on when its patch of floor holds enough of what must stay lit ----
// The plots repeat, so the edge of one is the edge of the next (wrapped round).
const lampN = barEvery / S;                                                       // a lamp every 2 x 2 m
function lit(want, t, share, grow = 0) {                                          // want: the grid; share: a lamp is on when this much of its 2 x 2 m is wanted; grow: and this many lamps round it
  let on = new Uint8Array(W * H);
  for (let j = 0; j < H; j += lampN) for (let i = 0; i < W; i += lampN) {
    let a = 0, n = 0;
    for (let y = j; y < Math.min(H, j + lampN); y++) for (let x = i; x < Math.min(W, i + lampN); x++) { a += want[y * W + x]; n++; }
    if (a / n > share) for (let y = j; y < Math.min(H, j + lampN); y++) for (let x = i; x < Math.min(W, i + lampN); x++) on[y * W + x] = 1;
  }
  for (let g = 0; g < grow; g++) {
    const was = on; on = was.slice();
    for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) if (was[j * W + i]) for (const [x, y] of [[lampN, 0], [-lampN, 0], [0, lampN], [0, -lampN]]) on[((j + y + H) % H) * W + (i + x + W) % W] = 1;
  }
  const r = meanH * Math.tan(t * Math.PI / 180) / S, k = [];                      // the patch at the roof's mean height, an even disc
  for (let y = -Math.ceil(r); y <= r; y++) for (let x = -Math.ceil(r); x <= r; x++) if (x * x + y * y <= r * r) k.push([x, y]);
  let got = 0, n = 0, low = 1;
  for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) if (want[j * W + i]) {
    let a = 0; for (const [x, y] of k) a += on[((j + y + H) % H) * W + (i + x + W) % W];
    a /= k.length; got += a; n++; if (a < low) low = a;
  }
  return { area: sum(on), got: n ? got / n : 0, low };
}
const other = floor / homes;                                                      // m2 of floor a home
const need = (area, dryShare) => (homes * (area * lampW + (other - area) * leastW) / 1e6 + usual + dry * dryShare) / best;
console.log('\n--- the beds alone, then the beds, trees and bushes: lamps on, the light they get, the reactors ---');
for (const t of [3, 4, 6, 10]) for (const [what, pick] of [['beds', (p) => p.bed], ['beds, trees and bushes', (p) => p.bed.map((b, i) => b | p.tree[i])]]) {
  const r = plots.map((p) => ({ w: p.w, ...lit(pick(p), t, 0) })), m = (g) => r.reduce((a, q) => a + q.w * g(q), 0), area = m((q) => q.area);
  console.log(`${t} degrees, ${what}: lamps over ${f(area)} m2 a home (${f(area / other * 100)}% of the floor); they get ${f(m((q) => q.got) * 100)}% of the day's light, the worst spot ${f(m((q) => q.low) * 100)}%; ${f(need(area, area / other), 1)} reactors of ${reactors}`);
}
console.log(`the whole floor: ${f(need(other, 1), 1)} reactors`);
console.log('at 4 degrees, with the lamps round them on too:');
for (const grow of [1, 2]) for (const [what, pick] of [['beds', (p) => p.bed], ['beds, trees and bushes', (p) => p.bed.map((b, i) => b | p.tree[i])]]) {
  const r = plots.map((p) => ({ w: p.w, ...lit(pick(p), 4, 0, grow) })), m = (g) => r.reduce((a, q) => a + q.w * g(q), 0), area = m((q) => q.area);
  console.log(`${what}, ${grow * barEvery} m round them: lamps over ${f(area)} m2 a home; they get ${f(m((q) => q.got) * 100)}%, the worst spot ${f(m((q) => q.low) * 100)}%; ${f(need(area, area / other), 1)} reactors`);
}

// ---- The steps: how bright each kind of ground is with fewer reactors running (data/ship/lamps.ron's order and areas) ----
const area = (pick) => { const r = plots.map((p) => p.w * lit(pick(p), 4, 0).area); return r.reduce((a, b) => a + b); };
const A = { beds: area((p) => p.bed), trees: 0, lawns: 0 };
A.trees = area((p) => p.bed.map((b, i) => b | p.tree[i])) - A.beds; A.lawns = other - A.beds - A.trees;
console.log(`\n--- lamps over ${f(A.beds)} m2 a home of beds, ${f(A.trees)} of trees and bushes, ${f(A.lawns)} of lawns, streets and roofs: the light left, lux ---`);
for (const n of [35, 28, 24, 21, 18, 14, 12, 10, 8, 6, 3]) {
  let left = n * best * 1e6 / homes - (usual + dry) * 1e6 / homes;                 // W a home for lamps; the drying kept whole, so this errs a little dark
  const w = {}; for (const g of ['beds', 'trees', 'lawns']) { w[g] = A[g] * leastW; left -= w[g]; }
  for (const g of ['beds', 'trees', 'lawns']) { const more = Math.max(0, Math.min(left, A[g] * (lampW - leastW))); w[g] += more; left -= more; }
  const lx = (g) => least + (w[g] / A[g] - leastW) / (lampW - leastW) * (lux - least);
  console.log(`${String(n).padStart(2)} running: lawns and streets ${f(lx('lawns')).padStart(6)}, trees ${f(lx('trees')).padStart(6)}, beds ${f(lx('beds')).padStart(6)}`);
}
