// frame.js: what holds a ring's hull against its own air, and how wide the roof's vaults should be (2026-12-23).
// Colony spaceship asked for the size, place and weight of the frame that carries the air's push on the hull to the roof's columns.
//
// Run: node frame.js (a few seconds). Each input says where it comes from: S sourced, D derived elsewhere (the
// generator's rules, the master plan, the gene vault's cradle.js), J judgement.
//
// THE JOB. The air pushes the hull out with 10.3 t on every square metre, and lifts the roof as hard. The roof's columns
// tie the two together, but they stand far apart along the ring: 222 m, with a valley over every third street. Something must carry the hull's
// push along to them, like the girders under a bridge. The hull's own hoop could only do it by growing a tonne for every tonne.
//
// THE MODEL. One strip of ring, a column's 28.5 m wide, from the ring's middle to its edge wall: girders that bend, stretch and
// shear (Timoshenko beams), ties and braces, standing on the hull's stiffness round the ring (a hoop acts on the strip like a
// spring). Each member's steel is set to what it carries, and the whole solved again until it settles.
//
// CORRECTED the same day after an independent check, which solved it its own way and agreed on the girders to a part in a thousand, but found:
// the end vaults' pull along the ring left out; the hull's stress along the ring taken with the wrong sign; the hall's floor plate
// counted as part of a girder though the hoop stretches it; and closer columns never weighed against deeper girders.
const f = (x, d = 0) => x.toLocaleString('en-US', { minimumFractionDigits: d, maximumFractionDigits: d });
const g = 9.80665, PI = Math.PI;

// ---- The ring ----
const R = 2286, L = 2670, half = L / 2, DECK = 5, CLEAR = 13;            // D: gen_rules.ron stack, steel_ship.ron; m
const P = 101.3e3, SPRING = 30;                                          // D: Pa; the roof's gutters over the grass
const FLOOR = 3.974, AIR_KG = 1.225;                                     // D: t a m2 of floor, soil 1.6, homes 1.0 and 1.374 for the deck and the storey under it (see the end)
const S = 355e6, TAU = S / Math.sqrt(3), E = 210e9, G = 81e9, RHO = 7.85; // D: S690QL's working stress; stiffness (S: Eurocode 3); t/m3
const EXTRA = 1.25;                                                      // J: joints, stiffeners and least thicknesses over the bare sums
const COLS = 504, PAIR = 74, HALL = 55;                                  // D: columns round; a row pair and its hall
const ROUND = 2 * PI * R / COLS, m2 = 2 * PI * R * L, PLATE = 0.015 * RHO * EXTRA, BEAMS = 0.005 * RHO * EXTRA; // J: the hall's floor, 15 mm of plate and its beams, in pieces with sliding joints, so no girder may count on it

// ---- The roof ----
// Vaults of `n` streets (a street is 74 m), rising `rise` m over the gutters; their valleys over the streets or over the fences between back gardens
function roof(n, rise, over) {
  const span = n * PAIR, Rv = (span * span / 4 + rise * rise) / 2 / rise, phi = rise > span / 2 ? PI - Math.asin(span / 2 / Rv) : Math.asin(span / 2 / Rv), arc = 2 * phi * Rv / span;
  const mean = ((phi - Math.sin(phi) * Math.cos(phi)) * Rv * Rv) / span; // m, the vault's mean height over the gutters
  const panes = 0.675, bars = P * Rv / S * RHO, arches = 0.12 * n / 3;   // D: t a m2 of roof (sizing.rs: 1.24 in all at 222 m and 36 m). Bars follow their pull; J: the arches that hold the roof up without its air follow the span
  const t = (panes + bars + arches) * arc, lift = P - 0.65e3;            // t a m2 of floor; Pa under the glass
  // the columns' places from the ring's middle out, and the length each one holds
  const at = []; if (over === 'street') { const first = -half + 3 + n * PAIR; for (let k = 1; (k * n < 36) && 36 - k * n >= Math.ceil(n / 2); k++) { const z = first + (k - 1) * n * PAIR; if (z > -1e-6) at.push(Math.abs(z) < 1e-6 ? 0 : z); } } else for (let z = PAIR / 2; z < half - 20; z += n * PAIR) at.push(z);
  const share = at.map((z, i) => (i + 1 < at.length ? (at[i + 1] - z) / 2 : (half - z) / 2) + (i ? (z - at[i - 1]) / 2 : z));      // half of a column at the very middle
  const pull = lift, gut = pull * span * ROUND ** 2 / 10, dg = 2.85;      // sized for a ring full of air and not spinning, like the frame
    // J: gutters 2.85 m deep, a tenth of the way from column to column
  const gutters = (gut / dg / S + 0.5 * pull * span * ROUND / 2 / TAU) * RHO / span * EXTRA;
  const columns = pull / S * (SPRING + DECK + CLEAR) * RHO * EXTRA;
  // The last vault runs from the last valley to the edge wall, `end` m. Its rise is set so that it pulls along the ring as hard as its neighbour, or the last columns would be dragged over
  const H = Rv - rise, end = half - at[at.length - 1], endRise = -H + Math.sqrt(H * H + end * end / 4);
  return { end, endRise, n, rise, over, span, Rv, arc, mean, t, gutters, columns, bar: 2 * Math.sqrt(P * 2 * Rv / S / PI), lift, at, share, H, air: AIR_KG * (SPRING + mean) / 1e3 };
}
// The hull that carries `load` t a m2 of floor, `zone` m of girders under the halls' floor
function hullOf(zone, r, load) {
  const Rh = R + DECK + CLEAR + zone, q = load * 1e3 * g + P * (Rh - R + SPRING + r.rise / 2) / R, own = RHO * 1e3 * g * Rh, t = q * Rh / (S - own);
  return { Rh, t, t_m2: t * RHO * Rh / R, back: S / (S - own) };         // back: a stress that is 1% over takes 2% more steel, since half the hull's strength holds the hull
}

// ---- A small frame solver: nodes with (along, out, turn), a banded symmetric matrix ----
function solve(nodes, beams, bars, springs, loads, fixed) {
  const n = nodes.length * 3; let bw = 0;
  for (const m of [...beams, ...bars]) bw = Math.max(bw, (Math.abs(m.a - m.b) + 1) * 3);
  const K = new Float64Array(n * bw), F = Float64Array.from(loads);
  const add = (i, j, v) => { if (j <= i) K[i * bw + (i - j)] += v; };
  const put = (ids, k) => ids.forEach((i, p) => ids.forEach((j, q) => add(i, j, k[p][q])));
  for (const m of beams) put([0, 1, 2].map((d) => m.a * 3 + d).concat([0, 1, 2].map((d) => m.b * 3 + d)), beamK(m));
  for (const m of bars) {
    const dx = nodes[m.b][0] - nodes[m.a][0], dy = nodes[m.b][1] - nodes[m.a][1], l = Math.hypot(dx, dy), c = dx / l, s = dy / l, k = E * m.A / l;
    put([m.a * 3, m.a * 3 + 1, m.b * 3, m.b * 3 + 1], [[c * c, c * s, -c * c, -c * s], [c * s, s * s, -c * s, -s * s], [-c * c, -c * s, c * c, c * s], [-c * s, -s * s, c * s, s * s]].map((r) => r.map((v) => v * k)));
  }
  for (const [i, k] of springs) K[i * bw] += k;
  for (const i of fixed) K[i * bw] += 1e20;
  for (let i = 0; i < n; i++) for (let j = Math.max(0, i - bw + 1); j <= i; j++) {   // Cholesky in the band
    let s = K[i * bw + (i - j)];
    for (let k = Math.max(0, i - bw + 1); k < j; k++) s -= K[i * bw + (i - k)] * K[j * bw + (j - k)];
    K[i * bw + (i - j)] = i === j ? Math.sqrt(s) : s / K[j * bw];
  }
  for (let i = 0; i < n; i++) { let s = F[i]; for (let k = Math.max(0, i - bw + 1); k < i; k++) s -= K[i * bw + (i - k)] * F[k]; F[i] = s / K[i * bw]; }
  for (let i = n - 1; i >= 0; i--) { let s = F[i]; for (let k = i + 1; k < Math.min(n, i + bw); k++) s -= K[k * bw + (k - i)] * F[k]; F[i] = s / K[i * bw]; }
  return F;
}
function beamK({ l, A, I, Aw }) {
  const ph = 12 * E * I / (G * Aw * l * l), k = E * I / ((1 + ph) * l ** 3), a = E * A / l;
  return [[a, 0, 0, -a, 0, 0], [0, 12 * k, 6 * l * k, 0, -12 * k, 6 * l * k], [0, 6 * l * k, (4 + ph) * l * l * k, 0, -6 * l * k, (2 - ph) * l * l * k],
    [-a, 0, 0, a, 0, 0], [0, -12 * k, -6 * l * k, 0, 12 * k, -6 * l * k], [0, 6 * l * k, (2 - ph) * l * l * k, 0, -6 * l * k, (4 + ph) * l * l * k]];
}

// ---- Stations along the ring, from its middle street out: a hall of 55 m, a strip of 19 between two walls ----
const zs = []; { let z = 0; const step = (to, n) => { for (let i = 1; i <= n; i++) zs.push(z + (to - z) * i / n); z = to; };
  zs.push(0); step(HALL / 2, 5);
  for (let p = 1; p * PAIR + HALL / 2 < half; p++) { step(p * PAIR - HALL / 2, 4); step(p * PAIR, 5); step(p * PAIR + HALL / 2, 5); }
  step(Math.floor(half / PAIR) * PAIR - PAIR / 2, 2); step(half, 6); }
const near = (a, b) => Math.abs(a - b) < 1e-6, edge = (z) => near((z + HALL / 2) % PAIR, 0) || near((z + PAIR - HALL / 2) % PAIR, 0);
const inStrip = (a, b) => { const m = ((a + b) / 2) % PAIR; return m > HALL / 2 && m < PAIR - HALL / 2; };

// kind: 'zone' the girder under the hall's floor alone; 'open' that and the deck's trusses working together, braced only in the strips between
// halls; 'legs' columns that stop at the deck and stand on the hall's two walls; 'shut' a web from hull to deck across every hall
function frame(kind, zone, r) {
  const D = kind === 'shut' ? CLEAR + zone + 1.75 : zone, two = kind === 'open' || kind === 'legs', dDeck = 3.5, per = two ? 2 : 1, N = zs.length;
  let carried = FLOOR + r.t + r.gutters + r.columns + r.air + PLATE + BEAMS + 0.6, h, b, el, bars, out;
  for (let pass = 0; pass < 2; pass++) {                                 // twice, so the hull carries the frame it needs
    h = hullOf(zone, r, carried); b = 2 * PI * h.Rh / COLS;
    const hullA = 0.6 * h.t * b;                                         // J: six tenths of the hull's width works as the girder's outer plate (Eurocode 3-1-5's shear lag: 0.56 at a column, 0.9 between)
    const nodes = []; for (const z of zs) { nodes.push([z, h.Rh]); if (two) nodes.push([z, R + 1.5 + dDeck / 2]); }
    el = el || zs.slice(1).map((z, i) => ({ i, l: z - zs[i], za: zs[i], zb: z, fin: 0.5, fweb: 0.5, din: 0.2, dweb: 0.1 }));
    if (!bars) { bars = []; if (two) zs.forEach((z, i) => {
      if (kind === 'open' && r.at.some((a) => near(a, z))) bars.push({ a: i * 2, b: i * 2 + 1, A: 2, what: 'column' });
      if (edge(z)) bars.push({ a: i * 2, b: i * 2 + 1, A: 0.5, what: 'wall' });
      if (kind === 'open' && i < N - 1 && inStrip(z, zs[i + 1])) { bars.push({ a: i * 2, b: i * 2 + 3, A: 0.5, what: 'brace' }, { a: i * 2 + 1, b: i * 2 + 2, A: 0.5, what: 'brace' }); if (!edge(z)) bars.push({ a: i * 2, b: i * 2 + 1, A: 0.5, what: 'brace' }); }
    }); }
    const H0 = h.Rh - R + SPRING;                                        // m, the edge wall from the hull to the gutter
    const state = (spin) => {                                            // the loads, and how the strip answers
      const p = spin ? r.lift - r.t * 1e3 * g : r.lift, line = p * ROUND * (R - SPRING) / R, own = spin ? (r.gutters + r.columns) * 1e3 * g * ROUND * r.span : 0;
      const loads = new Float64Array(nodes.length * 3); let sum = 0;
      if (r.at.some((a) => !zs.some((z) => near(a, z)))) throw new Error('a column stands between two stations');
      zs.forEach((z, i) => {
        const c = r.at.findIndex((a) => near(a, z)); let q = c < 0 ? 0 : line * r.share[c] - own / (z === 0 ? 2 : 1);
        if (q) loads[(i * per + (two ? 1 : 0)) * 3 + 1] -= q;
        if (i === N - 1) { q = line * (half - r.at[r.at.length - 1]) / 2; loads[i * per * 3 + 1] -= q; } // the edge wall's share
        sum += q;
      });
      const s = sum / half, springs = [];                                // N a metre: the push the columns must hold, even along the hull; the rest stays in the hoop
      zs.forEach((z, i) => { const w = ((i ? z - zs[i - 1] : 0) + (i < N - 1 ? zs[i + 1] - z : 0)) / 2; loads[i * per * 3 + 1] += s * w; springs.push([i * per * 3 + 1, E * h.t / h.Rh ** 2 * b * w]); });
      // THE END. The last vault pulls the edge wall's top along the ring, and the air pushes the wall out; the difference turns the hull's end and squeezes the hull
      const turn = (p * r.H * H0 - P * H0 * H0 / 2) * b, squeeze = p * r.H - P * H0;
      loads[(N - 1) * per * 3 + 2] -= turn;
      return { loads, springs, turn, squeeze, sum };
    };
    const states = [state(false), state(true)], fixed = [0, 2]; if (two) fixed.push(3, 5);          // the ring's middle: a mirror
    const leastIn = 0.05, leastWeb = 0.012 * D, leastDeck = 0.02, leastDW = 0.01;                   // J: m2
    const members = () => { const beams = []; for (const e of el) {
      const I = D * D * hullA * e.fin / (hullA + e.fin) + e.fweb * D * D / 12;
      beams.push(e.hull = { a: e.i * per, b: (e.i + 1) * per, A: h.t * b + e.fin + e.fweb, I, Aw: e.fweb, l: e.l });
      if (two) beams.push(e.deck = { a: e.i * 2 + 1, b: e.i * 2 + 3, A: 2 * e.din, I: e.din * dDeck * dDeck / 2, Aw: e.dweb, l: e.l }); } return beams; };
    const forces = (u, m) => { const d = [0, 1, 2, 3, 4, 5].map((k) => u[(k < 3 ? m.a * 3 + k : m.b * 3 + k - 3)]), F = beamK(m).map((r2) => r2.reduce((s2, v, i) => s2 + v * d[i], 0)); return { N: F[3], V: Math.abs(F[1]), M: Math.max(Math.abs(F[2]), Math.abs(F[5])), Mm: (F[5] - F[2]) / 2 }; };
    for (let it = 0; it < 30; it++) {
      const beams = members(), us = states.map((q) => solve(nodes, beams, bars, q.springs, q.loads, fixed));
      for (const e of el) {
        let wantIn = leastIn, wantW = leastWeb, wi = leastDeck, ww = leastDW;
        for (const u of us) { const a = forces(u, e.hull); wantIn = Math.max(wantIn, a.M / D / S + (two ? Math.abs(a.N) * e.fin / e.hull.A / S : 0)); wantW = Math.max(wantW, a.V / TAU);
          if (two) { const c = forces(u, e.deck); wi = Math.max(wi, c.M / dDeck / S + Math.abs(c.N) / 2 / S); ww = Math.max(ww, c.V / TAU); } }
        e.fin += 0.6 * (wantIn - e.fin); e.fweb += 0.6 * (wantW - e.fweb); e.din += 0.6 * (wi - e.din); e.dweb += 0.6 * (ww - e.dweb);
      }
      for (const m of bars) { const dx = nodes[m.b][0] - nodes[m.a][0], dy = nodes[m.b][1] - nodes[m.a][1], l = m.l = Math.hypot(dx, dy); let want = 0.02; for (const u of us) want = Math.max(want, Math.abs(E * m.A / l * ((u[m.b * 3] - u[m.a * 3]) * dx / l + (u[m.b * 3 + 1] - u[m.a * 3 + 1]) * dy / l)) / S); if (m.what !== 'column') m.A += 0.6 * (want - m.A); }
    }
    // Steel, t a m2 of floor
    const area = half * ROUND, beams = members(), u = solve(nodes, beams, bars, states[1].springs, states[1].loads, fixed), still = solve(nodes, beams, bars, states[0].springs, states[0].loads, fixed);
    let steel = 0, more = 0, peak = 0, big = 0, bigV = 0;
    for (const e of el) {
      steel += (e.fin + e.fweb + (two ? 2 * e.din + e.dweb : 0)) * e.l;
      const w = (u[e.i * per * 3 + 1] + u[(e.i + 1) * per * 3 + 1]) / 2, a = forces(u, e.hull); e.Mm = a.Mm; e.V = Math.max(a.V, forces(still, e.hull).V); e.dh = E * w / h.Rh;
      e.ax = -a.Mm / D / (hullA + e.fweb / 6) - states[1].squeeze / h.t;  // along the ring in the hull's plate, a pull above nought: Mm is above nought at a column, where the hull is the girder's squeezed side
      const T = S + e.dh, vm = Math.sqrt(T * T - T * e.ax + e.ax * e.ax) / S; more += Math.max(0, vm - 1) * e.l; peak = Math.max(peak, vm); big = Math.max(big, forces(still, e.hull).M, a.M); bigV = Math.max(bigV, e.V);
    }
    for (const m of bars) if (m.what !== 'column') steel += m.A * m.l;
    // the edge walls: a plate that spans from the hull to the gutter, 5 m deep with its ribs (J), bent by the vault's pull and the air
    let wallM = 0; const pr = r.lift * r.H; for (let y = 0.5; y < H0; y++) wallM += Math.abs(pr * y - P * y * y / 2);
    const walls = 2 * wallM / 5 / S * RHO * EXTRA / half, rib = ribs(kind === 'shut' ? 18 : zone, r);
    out = { r, kind, zone, D, h, b, el, more: more / half * h.back, peak, big, bigV, turn: states[0].turn, squeeze: states[1].squeeze / h.t, girders: steel * RHO / area * EXTRA, ribs: rib.t, rib, walls, pull: (r.lift * ROUND * (R - SPRING) / R * r.span) };
    out.frame = out.girders + out.ribs + PLATE + BEAMS; out.roof = r.t + r.gutters + r.columns;
    carried = FLOOR + out.frame + out.roof + r.air;
    out.h2 = hullOf(zone, r, carried); out.hull = out.h2.t_m2 * (1 + out.more); out.all = carried + out.hull + out.walls;
  }
  return out;
}
// The ribs round the ring from one girder to the next: trusses as deep as the zone every 9.25 m, their inner chords free to slide at each girder, so the hoop does not stretch them
function ribs(zone, r) {
  const every = PAIR / 8, w = r.lift * every, M = w * ROUND ** 2 / 8, V = w * ROUND / 2, chord = M / zone / S, web = Math.max(1.25 * V / S, 0.006 * zone); // braces at 45 degrees and the posts between them
  return { t: (chord * 2 / 3 + web) * RHO / every * EXTRA, M, V, chord, every };
}
module.exports = { roof, frame, hullOf, ribs, f, g, R, L, S, E, G, RHO, P, ROUND, COLS, PAIR, SPRING, FLOOR, zs };
if (require.main !== module) return;

// ---- What the rules count today ----
const now = 3.974 + 1.32 + 0.067, nowHull = hullOf(2, { rise: 36 }, now), today = now + nowHull.t_m2;
console.log('--- what the generator counts today, t a m2 of floor ---');
console.log(`floor 3.97, roof 1.32, air 0.07, hull ${f(nowHull.t_m2, 2)} (${f(nowHull.t * 1000)} mm): ${f(today, 2)}. Left out: gutters, columns, the frame under the halls, the edge walls' ribs\n`);
const say = (name, o) => console.log(`${name.padEnd(46)}${f(o.zone).padStart(4)} m | roof ${f(o.roof, 2)}, frame ${f(o.frame, 2)}, hull ${f(o.hull, 2)}, edge walls ${f(o.walls, 2)}: ${f(o.all, 2).padStart(5)} t/m2, ${((o.all / today - 1) * 100 >= 0 ? '+' : '') + f((o.all / today - 1) * 100)}% | worst girder ${f(o.big / g / 1e6)} thousand t-m, hull at most ${f(o.peak * 355)} MPa`);
const best = (n, rises, zones, over = 'street') => { let b = null; for (const rise of rises) for (const z of zones) { const o = frame('zone', z, roof(n, rise, over)); if (!b || o.all < b.all) b = o; } return b; };
console.log('--- vaults 222 m wide as drawn, 36 m high: ways to carry the push ---');
const r3 = roof(3, 36, 'street');
for (const z of [2, 4, 8, 15, 20]) say("girders under the halls' floor", frame('zone', z, r3));
say('a web from hull to deck across every hall', frame('shut', 2, r3));
for (const z of [2, 8]) say('hull and deck together, halls open', frame('open', z, r3));
for (const z of [8, 15]) say("columns stop at the deck, on the halls' walls", frame('legs', z, r3));
console.log('\n--- how wide a vault, how high, and where its valleys stand (girders under the halls\' floor) ---');
for (const [n, rises] of [[3, [36, 60, 84]], [2, [24, 40]], [1, [12, 18.5, 25]]]) for (const rise of rises) { const o = best(n, [rise], n === 3 ? [15, 20] : n === 2 ? [8, 12] : [5]); say(`${n * 74} m wide, ${rise} m high, over the streets`, o); }
for (const z of [2, 3, 4, 5, 6, 8]) say('74 m wide, 18.5 m high, over the back fences', frame('zone', z, roof(1, 18.5, 'fence')));

// ---- The one recommended: a vault over every street, its valleys over the back fences, girders 5 m deep ----
const ZONE = 5, RISE = PAIR / 4, r1 = roof(1, RISE, 'fence'), o = frame('zone', ZONE, r1);                       // the rise a quarter of the span, as master plan 3.21.3 began
console.log('\n--- recommended ---');
say(`74 m wide, ${RISE} m high, over the back fences`, o);
console.log(`roof: glass, bars and arches ${f(r1.t, 2)} t a m2 of floor, gutters ${f(r1.gutters, 2)}, columns ${f(r1.columns, 2)}; bars ${f(r1.bar * 100)} cm across, on a ${f(r1.Rv, 1)} m curve, the crown ${f(SPRING + RISE, 1)} m over the grass; the air above it all weighs ${f(r1.air * 1e3)} kg a m2`);
const tube = r1.lift * r1.span * ROUND / S, WIDE = 1.6, wallOf = (a, d = WIDE) => d / 2 - Math.sqrt(d * d / 4 - a / PI), stands = (d) => { const i = d - 2 * wallOf(tube, d); return PI ** 2 * E * PI / 64 * (d ** 4 - i ** 4) / (2 * SPRING) ** 2; }; // WIDE: J, so it stands by itself without the air
const rests = (r1.t + r1.gutters + r1.columns) * 1e3 * g * r1.span * ROUND;
console.log(`the last vault, ${f(r1.end)} m from the last fence to the edge wall, rises ${f(r1.endRise, 1)} m, so it pulls along the ring as hard as its neighbour`);
console.log(`a column pulls ${f(o.pull / g / 1e3)} t: ${f(tube, 2)} m2 of steel, a tube ${WIDE} m across with ${f(wallOf(tube) * 100)} cm walls. Two to a plot leave 27.5 m between them and 35.5 over a cross path, so those beside a cross path take ${f((31.5 / ROUND - 1) * 100)}% more: ${f(wallOf(tube * 31.5 / ROUND) * 100)} cm walls`);
console.log(`without the air it carries ${f(rests / 1e6)} MN of roof; standing free it would buckle at ${f(stands(WIDE) / 1e6)} (at 1.2 m across, ${f(stands(1.2) / 1e6)})`);
console.log(`gutters: ${f((r1.lift * r1.span * ROUND ** 2 / 10) / 2.85 / S, 2)} m2 of steel top and bottom at 2.85 m deep (${f((r1.lift * r1.span * 35.5 ** 2 / 10) / 2.85 / S, 2)} over a cross path); at the 1 m drawn today a 222 m roof would need ${f((r1.lift * 222 * ROUND ** 2 / 10) / 1 / S, 1)} m2 in a beam 2 m wide`);
console.log(`frame ${f(o.frame, 2)} t/m2: girders ${f(o.girders, 2)}, ribs ${f(o.ribs, 2)}, the halls' floor ${f(PLATE + BEAMS, 2)}`);
const top = (k) => Math.max(...o.el.filter((e) => e.za < 1200).map((e) => e[k])), mean = (k) => o.el.reduce((s, e) => s + e[k] * e.l, 0) / half;
console.log(`a girder: inner chord ${f(top('fin'), 2)} m2 at a column, ${f(mean('fin'), 2)} on average; web ${f(top('fweb') / ZONE * 1000)} mm at a column, ${f(mean('fweb') / ZONE * 1000)} on average; ${f(o.bigV / g / 1e3)} t of shear; the last bay's chord up to ${f(Math.max(...o.el.map((e) => e.fin)), 2)} m2`);
console.log(`hull: at ${f(o.h2.Rh)} m, ${f(o.h2.t * 1000)} mm for its load and ${f(o.more * 100, 1)}% more where the girders squeeze it: ${f(o.h2.t * (1 + o.more) * 1000)} mm on average`);
const swell = S / E; console.log(`the hoop stretches ${f(swell * 100, 2)}% when the ring is spun up and filled: ${f(swell * o.h2.Rh, 1)} m of radius, ${f(swell * ROUND * 100, 1)} cm from one girder to the next: floors, walls and ribs that run round the ring need sliding joints`);
const asDrawn = frame('zone', 15, r3);
console.log(`a ring: ${f(o.all, 2)} t a m2 against the ${f(today, 2)} counted today, ${f((o.all - today) * m2 / 1e6)} million t more; the 222 m roof as drawn, with girders 15 m deep, ${f(asDrawn.all, 2)}: ${f((asDrawn.all - today) * m2 / 1e6)} million t more`);
console.log(`the ship, two rings: ${f(0.89 + 2 * (o.all - today) * m2 / 1e9, 2)} billion t against 0.89; as drawn ${f(0.89 + 2 * (asDrawn.all - today) * m2 / 1e9, 2)}`);

// ---- The gene vault on this frame (cradle.js had none to stand it on) ----
// The hull with girders along and ribs round, both bending and shearing: a grid on the hoop. The block's weight comes in on its own 31.4 m
// square, mid-hall; the air's push and the columns' pulls are the state above, so only the block is added here.
const W = 50453e3 * g, B = 31.4, Rh = o.h2.Rh, th = o.h2.t * (1 + o.more), N = S * o.h2.t, mass = (o.all - o.walls) * 1e3, om2 = g / R, bG = o.b, hA = 0.6 * th * bG;
function block(strong, stiffRib, xs, ss) {
  const fin = mean('fin') * strong, web = mean('fweb') * strong, EI = E * ZONE * ZONE * (hA * fin / (hA + fin) + web / 12) / bG, GA = G * web / bG;
  const rc = Math.max(o.rib.chord, 0.05) * stiffRib, EIr = E * ZONE * ZONE * rc / o.rib.every, GAr = E * 0.35 * stiffRib * 0.045 / o.rib.every;
  const q = W / B / B, out = xs.map(() => ss.map(() => ({ w: 0, hoop: 0, M: 0, V: 0, Mr: 0, Vr: 0 })));
  for (let n = 0; n <= 1600; n += 2) {
    const k = n / Rh, cn = n === 0 ? 2 * B / (2 * PI * Rh) : 2 / (PI * Rh) * 2 * Math.sin(k * B / 2) / k;
    const geo = n === 0 ? 0 : N * (n * n - 2 + 1 / n / n) / Rh ** 2 - mass * om2 * (1 + 1 / n / n), kr = EIr / (1 + EIr * k * k / GAr);
    const sum = xs.map(() => [0, 0, 0, 0, 0, 0]);
    for (let m = 1; m <= 500; m += 2) {
      const lam = m * PI / L, cm = 2 / L * 2 * Math.sin(lam * B / 2) / lam, kg = EI / (1 + EI * lam * lam / GA), tb = n === 0 ? 1 : (lam * lam / (k * k + lam * lam)) ** 2;
      const u = q * cn * cm / (kg * lam ** 4 + kr * k ** 4 + E * th / Rh ** 2 * tb + geo);
      for (let i = 0; i < xs.length; i++) { const cx = u * Math.cos(lam * xs[i]), c = sum[i]; c[0] += cx; c[1] += E / Rh * tb * cx / 1e6; c[2] += kg * lam * lam * cx * bG / g / 1e6; c[3] += kg * lam ** 3 * u * Math.sin(lam * xs[i]) * bG / g / 1e3; c[4] += kr * k * k * cx * o.rib.every / g / 1e3; c[5] += kr * k ** 3 * cx * o.rib.every / g / 1e3; }
    }
    for (let j = 0; j < ss.length; j++) { const cs = Math.cos(k * ss[j]), sn = Math.sin(k * ss[j]); for (let i = 0; i < xs.length; i++) { const c = out[i][j], v = sum[i]; c.w += v[0] * cs; c.hoop += v[1] * cs; c.M += v[2] * cs; c.V += v[3] * cs; c.Mr += v[4] * cs; c.Vr += v[5] * sn; } }
  }
  return out;
}
console.log('\n--- the gene vault on this frame: what the block alone adds, and what the members there are made to carry ---');
const xs = [0, 15.7, 37, 74, 111, 148], ss = [0, 15.7, 28.5, 57, 114];
const cap = { M: top('fin') * ZONE * S / g / 1e6, V: top('fweb') * TAU / g / 1e3 };
console.log(`a girder at a column can bend ${f(cap.M)} thousand t-m and shear ${f(cap.V)} t`);
for (const [strong, rib] of [[1, 1], [4, 4], [8, 8]]) { const q = block(strong, rib, xs, ss), pk = (key) => Math.max(...q.flat().map((c) => Math.abs(c[key]))); console.log(`girders and ribs ${strong} times as strong round it: hoop +${f(pk('hoop'), 1)} MPa, moves out ${f(pk('w'), 2)} m; a girder bends ${f(pk('M'))} thousand t-m, shears ${f(pk('V'))} t; a rib bends ${f(pk('Mr'))} t-m, shears ${f(pk('Vr'))} t`); }
const q4 = block(4, 4, xs, ss); for (const [name, key, d] of [['hoop, MPa', 'hoop', 1], ['one girder bends, thousand t-m', 'M', 0]]) { console.log(name + '\n   along \\ round' + ss.map((s) => String(s).padStart(8)).join('')); xs.forEach((x, i) => console.log(String(x).padStart(15) + ss.map((_, j) => f(q4[i][j][key], d).padStart(8)).join(''))); }
{ // the steel: hull where the block adds more than 5 MPa (twice over, since half the hull's strength holds the hull); chords and webs where the block asks more than a girder or rib already has
  const X = [...Array(16).keys()].map((i) => i * 10), Y = [...Array(41).keys()].map((i) => i * 10), q = block(4, 4, X, Y); let hull = 0, gird = 0, rb = 0;
  const has = (key) => mean(key), mid = o.el[0].Mm / g / 1e6;               // thousand t-m a girder already carries at the middle of a hall
  X.forEach((x, i) => Y.forEach((y, j) => { const dA = 4 * (i ? 10 : 5) * (j ? 10 : 5), c = q[i][j]; if (c.hoop > 5) hull += dA * c.hoop / 355 * o.h2.back * o.h2.t * RHO;
    const need = (Math.abs(c.M) + Math.abs(mid)) * g * 1e6 / ZONE / S - has('fin'); if (need > 0) gird += dA / bG * need * RHO * EXTRA; const nr = Math.abs(c.Mr) * g * 1e3 / ZONE / S - 0.05; if (nr > 0) rb += dA / o.rib.every * 2 * nr * RHO * EXTRA; }));
  console.log(`the steel round one vault: hull ${f(hull)} t, up to ${f(q[0][0].hoop / 355 * o.h2.back * 100)}% thicker; girders ${f(gird)} t, chords up to ${f((q[0][0].M + Math.abs(mid)) * g * 1e6 / ZONE / S, 2)} m2; ribs ${f(rb)} t, chords up to ${f(q[0][0].Mr * g * 1e3 / ZONE / S, 2)} m2: ${f(hull + gird + rb)} t in all`);
  console.log(`with the ring holed and its air gone the block adds the same, to a hull that then carries ${f(P * (Rh - R + SPRING + RISE / 2) / R * Rh / o.h2.t / 1e6)} MPa less, and the columns stop pulling`);
}
