// cooling.js: the heat of a ring's lamps at a stop between two stars, and what would cool daylight on
// the whole floor (master plan 1.25, 2026-12-23). The operator asked: "So, cooling is the issue? What
// could we do to the hull to improve cooling?" and "What about the orchards that aren't in the gardens
// by throughout the habitat area?" It takes power.js's ring and changes one thing at a time.
//
// Run: node cooling.js. Each input says where it comes from (S sourced, D derived elsewhere in this
// research, the master plan or the game's own files, J judgement). Sources: README, section 19.
const fs = require('fs'), path = require('path'), { plant } = require('./steam.js');

// ---- The ring at a stop, as power.js has it ----
const homes = 16577, ringR = 2286, hullR = 2306, ringL = 2670;   // D: homes a ring were 17,055 until the pasture belt (2026-12-23)
const reactors = Math.ceil(homes / 500);                         // D: one for every 500 homes (master plan 1.8)
const pasture = 927520 / homes;                                  // D: m2 of the herds' grass, a home (ship-animals.md section 3)
const floor = 2 * Math.PI * ringR * ringL, skin = 2 * Math.PI * hullR * ringL / 1e6;   // m2; km2
const lightH = 13, lux = 32000, lampW = lux / 54 / 2.8;          // D: hours of day; lux; W/m2 of lamp, hung under the glass roof
const dimW = 2.5;                                                // D: W/m2 of lamp for 400 lux, a bright room
const usual = 92.48, dayUse = 153, drying = 124.8;  // D: MW a ring for the homes and the ship's machines, over a day and by day (power.js); by day, drying the air
const outBeds = 145.5, grass = 1348;                             // D: m2 a home of garden beds, and of grass and trees (air.ron)
const beds = homes * (outBeds + 124);                            // D: and the 62 beds of 2 x 1 m under a home's glass (data/homes/gardens/under_glass_*.ron)
const hullSteel = 0.219e12, whole = 0.432e12;                    // D: kg a ring of hull steel (ship-generator.md, 5.67 t/m2), and of everything
const steelJ = 490;                                              // S: J/kg/K

// ---- What a panel sheds: one side, emissivity 0.9 (closed-loop-test.md 6.4) ----
const s = 5.670374e-8, e = 0.9;
const at = (T) => e * s * T ** 4;                                 // W/m2 at one temperature
const glide = (T1, T2) => 3 * e * s * (T1 - T2) / (1 / T2 ** 3 - 1 / T1 ** 3);   // a loop cooling from T1 to T2 along the panel
const real = 3000 / (4e6 / glide(550, 330));                      // S: how much more NASA's MARVL design takes than the bare rule
const room = 290;                                                 // K: the homes' own heat

// ---- What a reactor turns into electricity: its built figure, scaled by the steam tables ----
const steamAt = (net, hot, p, opts) => (T) => net * plant(hot, p, T, opts) / plant(hot, p, 306, opts);   // J: its condenser on Earth is at 306 K
const kltAt = steamAt(0.20, 558, 3.43, { eta: 0.85, n: 3, Tfw: 443 });   // S: KLT-40S, 30 MW net of 150; steam at 285 C
const bnAt = steamAt(820 / 2100, 763, 13.7, { n: 6, Tfw: 483 });         // S: BN-800, 820 MW net of 2,100; 490 C
const htrAt = steamAt(0.40, 840, 13.25, { n: 6, Tfw: 478 });             // S: HTR-PM, 200 MW net of 500 by design; 567 C
const brestAt = steamAt(300 / 700, 778, 18, { n: 7, Tfw: 613 });         // S: BREST-OD-300, 300 MW net of 700; 505 C at 18 MPa
// A gas turbine on the reactor's own helium, with a recuperator: turbine 92%, compressor 90%, recuperator 95%, 7% of the
// pressure ratio lost, 97% of the shaft's work delivered (J, near the design's own; it gives the two designs' figures below).
function helium(hot, cold) {
  const k = 0.4; let best = { eff: 0 };
  for (let r = 1.3; r < 4; r += 0.005) {
    const t2 = cold * (1 + (r ** k - 1) / 0.9), t4 = hot * (1 - 0.92 * (1 - (r * 0.93) ** -k));
    if (t4 <= t2) continue;
    const t3 = t2 + 0.95 * (t4 - t2), back = t4 - (t3 - t2), eff = ((hot - t4) - (t2 - cold)) / (hot - t3) * 0.97;
    if (eff > best.eff) best = { eff, back };
  }
  return best;
}
const gasAt = (net, hot) => (T) => net * helium(hot, T).eff / helium(hot, 301).eff;   // S: GTHTR300, its coldest point at 28 C

const f = (x, d = 0) => x.toLocaleString('en-US', { minimumFractionDigits: d, maximumFractionDigits: d });
const pad = (x, n) => String(x).padEnd(n);
const pct = (a) => `${f(a, 1)} (${f(a / skin * 100)}%)`;

console.log('--- what a panel sheds, one side ---');
console.log([290, 300, 350, 400, 450, 500].map((T) => `${T} K ${f(at(T))}`).join('; ') + ' W/m2');
console.log(`NASA's MARVL: 4 MW from 550 K down to 330 K: ${f(4e6 / glide(550, 330))} m2 by the bare rule, about 3,000 as designed: real panels take ${f((real - 1) * 100)}% more`);

// ---- 1. The fruit trees ----
const tree = ['apple', 'pear', 'fig', 'orange', 'lemon', 'banana'], bush = ['coffee', 'raspberry', 'gooseberry'];
const grown = (plan, kinds) => {                                  // plants standing alone, and those of a trained row, `every` metres
  const t = fs.readFileSync(path.join(__dirname, '../../../../data/homes/gardens', plan + '.ron'), 'utf8').replace(/\/\/.*/g, '');
  const alone = [...t.matchAll(/\(plant: "([a-z_]+)", at/g)].filter((m) => kinds.includes(m[1])).length;
  const rows = [...t.matchAll(/\(plant: "([a-z_]+)", from: \(([\d.]+), ([\d.]+)\), to: \(([\d.]+), ([\d.]+)\), every: ([\d.]+)/g)].filter((m) => kinds.includes(m[1]));
  return alone + rows.reduce((a, m) => a + Math.floor(Math.hypot(m[4] - m[2], m[5] - m[3]) / m[6] + 1e-4), 0);
};
const dealt = { kitchen_garden: 2, market_garden: 2, orchard: 1, lawn_and_beds: 1, wild_garden: 1 };   // D: data/homes/variety/homestead.ron
const shared = { park_orchard: 424, commons_green: 212, town_square: 1, mall_arcade: 1 };              // D: home-grid.md 10.1, less the belt's
const sum = (o, g) => Object.entries(o).reduce((a, [k, v]) => a + g(k, v), 0);
const each = (kinds) => sum(dealt, (k, v) => grown(k, kinds) * v) / sum(dealt, (k, v) => v), all = (kinds) => sum(shared, (k, v) => grown(k, kinds) * v);
const glass = (kinds) => grown('under_glass_tropical', kinds);
const T = { home: each(tree), pub: all(tree), glass: glass(tree) }, B = { home: each(bush), pub: all(bush), glass: glass(bush) };
console.log('\n--- the fruit trees and bushes of a ring, by the garden plans ---');
console.log(`trees: ${f(T.home, 1)} a home in the open, ${f(T.home * homes)}; ${f(T.pub)} in the parks, the commons, the square and the mall; ${T.glass} a home under glass, ${f(T.glass * homes)}`);
console.log(`bushes: ${f(B.home, 1)} a home in the open, ${f(B.home * homes)}; ${f(B.pub)} in the shared places; ${B.glass} a home under glass, ${f(B.glass * homes)}`);

// ---- 2. The KLT-40S, the ship's reactor until 2026-12-23: what it could light ----
console.log('\n--- the KLT-40S (20%, panels at 300 K): what is lit fully, the rest at 400 lux or as said ---');
const klt = (full, open, restW) => {                              // m2 lit fully; m2 of it outside the greenhouses, whose own coils keep their water
  const lamps = (full * lampW + (floor - full) * restW) / 1e6, dry = drying * (restW > dimW ? 1 : open / homes / (grass + pasture + outBeds));
  const day = lamps + dayUse - drying + dry, avg = lamps * lightH / 24 + usual - (drying - dry) * lightH / 24;
  return { lamps, day, more: Math.max(0, Math.ceil((day - reactors * 30) / 30)), made: avg / at(room) + day * 4 / at(300) };
};
const row = (name, r) => console.log(pad(name, 52) + pad(`${f(r.lamps)} MW of lamps`, 19) + pad(`${f(r.day)} MW by day`, 17) + pad(`${r.more} reactors beyond the ${reactors}`, 27) + `hull, as made ${pct(r.made)}, with NASA's margin ${f(r.made * real, 1)}`);
const plants = (t, b) => [beds + homes * (t * (T.home + T.glass) + b * (B.home + B.glass)) + t * T.pub + b * B.pub, homes * (outBeds + t * T.home + b * B.home) + t * T.pub + b * B.pub];
row('beds and greenhouses', klt(beds, homes * outBeds, dimW));
row('and the public trees, 3 x 3 m of lamp each', klt(beds + T.pub * 9, homes * outBeds + T.pub * 9, dimW));
row('and every fruit tree, 2 x 2 m, and bush, 1 m2', klt(...plants(4, 1), dimW));   // J: the crowns are 1.4 to 2.0 m across (plants_visual.ron)
row('and every fruit tree, 3 x 3 m, and bush, 1.5 m2', klt(...plants(9, 1.5), dimW));
for (const l of [5000, 10000, 16000]) row(`the same, the rest ${f(l)} lux`, klt(...plants(9, 1.5), l / 54 / 2.8));

// ---- 3. Daylight on the whole floor, by the kind of reactor ----
const lamps = floor * lampW / 1e6, load = lamps * lightH / 24 + usual, peak = lamps + dayUse, rooms = load / at(room);
console.log('\n--- daylight on the whole floor (km2, of the hull\'s 38.7) ---');
console.log(`lamps ${f(lamps)} MW by day; with the rest ${f(peak)} by day and ${f(load)} on average. The rooms' heat, evened out by the hull's steel, takes ${f(rooms, 1)}.`);
for (const [hot, net, back] of [[1123, 45.6, 168], [1223, 50.4, null]]) { const h = helium(hot, 301); console.log(`the gas turbine sum at ${hot - 273} C: ${f(h.eff * 100, 1)}%, waste from ${f(h.back - 273)} C; the design says ${net}%${back ? `, from about ${back} C` : ''}`); }
console.log('Heat leaving as it is made, so the reactors can run all night too; the last hull column has NASA\'s margin for real panels.');
const sixK = (T) => at(T - 6), gas = (hot) => (T) => glide(helium(hot, T).back - 10, T - 10);   // J: panels 6 K under a condenser, 10 K under a gas
const cases = [                                                    // name, MW of heat each, efficiency by coldest point, W/m2 by coldest point, coldest points
  ['KLT-40S, water (the ship until today)', 150, kltAt, sixK, [306, 406]],
  ['BN-800, sodium', 2100, bnAt, sixK, [306, 406]],
  ['HTR-PM, helium and steam', 250, htrAt, sixK, [306, 406]],
  ['BREST-OD-300, lead', 700, brestAt, sixK, [306, 406]],
  ['GTHTR300, helium turbine, 850 C', 600, gasAt(0.456, 1123), gas(1123), [301, 330, 360]],
  ['GTHTR300, helium turbine, 950 C', 600, gasAt(0.504, 1223), gas(1223), [301, 330, 360]],
  ['the same, at Oberhausen\'s share of its design', 600, gasAt(0.504 * 23 / 31.3, 1223), gas(1223), [301, 330]],   // S: 23% run, 31.3% designed
];
console.log(pad('', 48) + pad('coldest', 10) + pad('net', 8) + pad('MW each', 9) + pad('reactors', 10) + pad('hull', 14) + pad('with margin', 14) + 'panels alone, with margin');
for (const [name, heat, effAt, shed, colds] of cases) for (const T of colds) {
  const eff = effAt(T), a = peak * (1 / eff - 1) / shed(T);
  console.log(pad(name, 48) + pad(`${T - 273} C`, 10) + pad(f(eff * 100, 1) + '%', 8) + pad(f(heat * eff), 9) + pad(Math.ceil(peak / heat / eff), 10) + pad(pct(rooms + a), 14) + pad(pct((rooms + a) * real), 14) + f(a * real, 1));
}
const weak = 302 * 30.7 / 50;                                     // S: Oberhausen gave 30.7 MW of the 50 designed (Weisbrodt)
console.log(`if the best one gave as little of its designed power as Oberhausen: ${f(weak)} MW each, ${Math.ceil(peak / weak)} reactors; ${reactors} light ${f((reactors * weak - dayUse) / lamps * 100)}% of the floor`);
const wide = helium(1223, 301).back; for (const d of [10, 20]) console.log(`its panels ${d} K under the gas: ${pct((rooms + peak * (1 / 0.504 - 1) / glide(wide - d, 301 - d)) * real)} with margin`);
const evened = (rooms + load * 1.5 / at(300)) * real;
console.log(`HTR-PM with the hull's steel holding the day's waste for the night, panels at 300 K: ${pct(evened)} with margin, and nothing over to charge the jump`);
const swing = (eff) => (peak - load) * 1e6 * lightH * 3600 * (eff ? 1 / eff : 1) / (hullSteel * steelJ);
console.log(`the hull's steel warms and cools each day by ${f(swing(0), 1)} K with the rooms' heat alone, ${f(swing(0.2), 1)} K with the KLT-40S's too, ${f(swing(0.4), 1)} K with HTR-PM class at 300 K`);
const store = (peak - load) * lightH / 1000;
console.log(`batteries to run the reactors level day and night: ${f(store)} GWh a ring, ${f(store * 1e9 / 200 / 1e9, 2)} Mt at 200 Wh/kg (J)`);

console.log('\n--- the best: GTHTR300 at 950 C, one for every 500 homes as decided ---');
const best = 302, n = Math.ceil(homes / 500), run = Math.ceil(peak / best), shedW = gas(1223)(301), panel = 600 * (1 - 0.504) / shedW * real;
console.log(`${n} a ring, ${f(n * best)} MW: daylight on the whole floor takes ${run}, ${n - run} to spare; an ordinary day ${f(usual)} MW, a third of one`);
console.log(`everything on in every home, 689 MW: ${Math.ceil(689 / best)} of them`);
console.log(`its waste leaves from ${f(helium(1223, 301).back - 273)} C down to 28 C, ${f(shedW)} W/m2; one reactor's panel ${f(panel, 2)} km2 with margin, ${f(Math.sqrt(panel) * 1000)} m square; all ${n}: ${f(n * panel, 1)} km2`);
console.log(`weight at 5,000 t each with its turbine and shield (J; a vessel of its kind is 838 t, S): ${f(n * 5000)} t, ${f(n * 5e6 / whole * 100, 2)}% of a ring; room at 4,000 m2 each (J): ${f(n * 4000 / floor * 100, 1)}% of the underside`);
console.log(`fuel split on ordinary days: ${f(2 * usual / 0.504 * 365.25 * 1.05 / 1000)} kg a year for the ship, and in a week of daylight at a stop ${f(2 * load * 7 / 0.504 * 1.05 / 1000)} kg`);
const flat = n * best / at(room) + n * best * (1 / 0.504 - 1) / shedW;
console.log(`all ${n} flat out into the homes: ${f(flat * real, 1)} km2 with margin of ${f(skin, 1)}: more than anything aboard can draw`);
for (const [name, r, m] of [['daylight and every machine in every home on', load - usual + 689, lamps + 689], ['daylight round the clock', peak, peak], ['both round the clock', lamps + 689, lamps + 689]]) console.log(`${name}: ${Math.ceil(m / best)} reactors, ${pct((r / at(room) + m * (1 / 0.504 - 1) / shedW) * real)} with margin`);
for (const k of [28, 21, 14, 7]) { const l = Math.min(peak, k * best); console.log(`${k} reactors running: ${f((l - dayUse) / lamps * 100)}% of the floor in full light`); }
console.log(`beds, greenhouses and every fruit tree and bush: ${Math.ceil((klt(...plants(9, 1.5), dimW).day) / best)} of them`);

console.log('\n--- fins on the hull, at the hull\'s own temperature ---');
// No more can leave than a black surface wrapped round their tips would send out: its side, and the ring's one open end.
const wrap = (h) => (2 * Math.PI * (hullR + h) * ringL + Math.PI * ((hullR + h) ** 2 - hullR ** 2)) / 1e6 / e / skin;
for (const h of [10, 100, 200]) console.log(`${h} m tall all round: at most ${f((wrap(h) - 1) * 100)}% more than the bare skin, ${f((1 / e - 1) * 100)}% of it only for being blacker`);
const need = rooms + load * 4 / at(300); let h = 0; while (wrap(h) * skin < need) h++;
console.log(`the KLT-40S needs ${f((need / skin - 1) * 100)}% more, evened: ${h} m tall`);
console.log(`wings standing clear of the ship, both sides shedding, for the best reactor: ${f(peak * (1 / 0.504 - 1) / shedW / 2 * real, 1)} km2 of wing a ring`);

console.log('\n--- every lamp on with the KLT-40S and the bare hull ---');
const over = load * 4 - (skin - rooms) * at(300);                  // MW
console.log(`too much by ${f(over)} MW: ${f(over * 1e6 * 86400 / (whole * steelJ), 1)} K the first day if the whole ring shares it, ${f(over * 1e6 * 86400 / (hullSteel * steelJ), 1)} K if only the hull does`);
const out = (x) => rooms * at(room + x) + (skin - rooms) * at(300 + x);
for (const [who, kg] of [['whole ring', whole], ['hull', hullSteel]]) {
  let x = 0; for (let m = 0; m < 7 * 1440; m++) x += (load * 5 - out(x)) * 1e6 * 60 / (kg * steelJ);
  console.log(`after a week, ${who}: ${f(x)} K warmer`);
}
let x = 0; while (out(x) < load * 5) x += 0.1;
console.log(`it would settle ${f(x)} K warmer: the rooms' side at ${f(room + x - 273)} C`);
console.log(`or boil off ${f(over * 1e6 * 7 * 86400 / 3.17e6 / 1e9, 1)} Mt of ice a ring in a week (3.17 MJ/kg from ice at 40 K to steam)`);

console.log('\n--- the jump ---');
const night = 2 * peak * (24 - lightH) / 1000;
console.log(`the reactors that lit the day, running on through the night, give ${f(night)} GWh a night from both rings, less the night's own use: a light-year's 315 GWh in about ${f(315 / night, 1)} nights`);

// The laws of crates/humanity-systems/src/ship_air.rs in short, a home's share, kg of CO2 (data/ship/air.ron, data/life_support.ron).
function air(days, lit) {                                          // lit: the share of the grass and trees' ground still in full light
  const law = (c) => Math.max(0, Math.min(1, (1 + 0.476 * Math.log(c / 330)) / (1 + 0.476 * Math.log(1100 / 330))));
  const kgPpm = 0.2242, tau = 4.33, rotDays = 15 * 365, breath = 0.78 + 0.34, h = 1 / 96;   // D: kg of CO2 a home for one ppm of the ring's air
  const kinds = [[grass * 0.0244, 400, 0.625], [outBeds * 0.0565, 1100, 0.5], [77.4 * 0.0565, 1100, 0.5]];
  const rate = (k, c) => k[0] * law(c) / law(k[1]), fresh = kinds.map((k) => rate(k, 400) * tau);
  let c = 400, rot = (kinds.reduce((a, k) => a + rate(k, 400) * (1 - k[2]), 0) - breath) * rotDays, mean = 0; const out = [];
  for (let i = 0; i < (40 + days) * 96; i++) {                      // 40 ordinary days first
    const t = i * h, day = t % 1 >= 0.25 && t % 1 < 19 / 24 ? 24 / lightH : 0, back = rot * (1 - Math.exp(-h / rotDays));
    rot -= back + breath * h; let d = breath * h + back;
    kinds.forEach((k, j) => {
      const took = rate(k, c) * h * day * (j === 0 && t >= 40 ? lit : 1), used = fresh[j] * (1 - Math.exp(-h / tau));
      fresh[j] += took - used; d += used * k[2] - took; rot += used * (1 - k[2]);
    });
    if (c > 1000) d -= 19000 / homes * (c / 2636) * h;              // the ring's scrubbers
    c += d / kgPpm; mean += c / 96; if ((i + 1) % 96 === 0) { out.push(mean); mean = 0; }
  }
  return out.slice(39);
}
console.log('\n--- the air while the lawns are dark, CO2 over the day, ppm ---');
for (const [name, m2] of [['every fruit tree and bush lit', T.home * 9 + B.home * 1.5], ['none of them lit', 0]]) {
  const a = air(28, m2 / grass);
  console.log(`${name}: ${f(a[0])} before; after 1, 2, 3 and 4 weeks end to end ${[7, 14, 21, 28].map((d) => f(a[d])).join(', ')}`);
}
