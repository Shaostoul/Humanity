// water.js (2026-12-24): a stream of fresh water right round a ring, and what a loop of sea would do to it.
// Run: node water.js. README.md says what it means. Metres, seconds, tonnes unless a name says otherwise.
// D: a decision or a file of the game. S1 to S9: a source in README.md. J: a judgement of this study.
const F = require('../2026-12-23-mothership-family/ships.js'), O = F.OURS, g = 9.80665, PI = Math.PI, f = (v, d = 0) => v.toLocaleString('en-US', { maximumFractionDigits: d, minimumFractionDigits: d }), bad = [], must = (ok, why) => { if (!ok) bad.push(why); };
const R = O.R, HULL = O.hull, ROUND = 2 * PI * R, RING = O.mass * 1e9, w = O.w, HOMES = 16749;                                           // D: the ring of 64 blocks with its eight town centres (claude/ring-centres, 2026-12-24)

// ---- the stream: one row of plots, 34 m deep, on the fore side of the middle street, where every town square already stands
const ROW = 34, CELLS = 256, WIDE = 6, DEEP = 0.45, BANK = 0.6, REACHES = 8, FALL = 0.9, POOL = 1.0, N = 0.040, SOIL = 1.2;               // J, but D: SOIL (gen_rules.ron), eight town centres; S1: N, a clean winding stream with some pools
const turns = 4, bend = 228 / turns, SWING = 6, winding = 1 + (2 * PI * SWING / bend) ** 2 / 4;                                             // J: a bend for every plot's length, 6 m to each side; winding: how much longer the water's way is than the ring
const reach = ROUND / REACHES, slope = FALL / reach / winding, area = WIDE * DEEP, wet = WIDE + 2 * DEEP, speed = (area / wet) ** (2 / 3) * Math.sqrt(slope) / N, flow = area * speed, lift = FALL + POOL, pump = flow * 1000 * g * lift / 0.7;
const water = ROUND * winding * area, shared = Math.round(CELLS * 0.06), centre = 2 * 2 + 6 * 1, homes = CELLS - shared - centre;                               // a full-size centre takes two of the row's cells and a small one takes one
const dry = (m2, act = 0.5) => m2 * act * (3.17 - 1.17) * 0.089 / 2442 * 86400 / 1000;                                                    // S2: t of water a day off still water at 25 C into air at 20 C and half damp; act: 0.5 for water nobody splashes in
must(BANK + 0.4 + 0.1 <= SOIL, 'the bed is deeper than the soil'); must(bend / WIDE >= 7 && bend / WIDE <= 12, 'its bends are not a stream\'s');                               // S3: a stream's bends come every 7 to 12 widths
const lean = (h) => { const t = Math.sqrt(2 * h / g); return w * g * t ** 3 / 3; };                                                          // how far falling water lands behind the ring's turn
const behind = 2 * Math.asin(150 / R) * 180 / PI, seen = (s) => R * (1 - Math.cos(s / R));                                                 // D: the spine is 150 m in radius
// ---- the sea: 40 m wide and 10 m deep, right round
const SEA = { wide: 40, deep: 10, rho: 1.025, salt: 0.035 }, seaT = ROUND * SEA.wide * SEA.deep * SEA.rho * (1 - SEA.deep / 2 / R * -1), load = SEA.deep * SEA.rho;                    // t; t a m2
const own = 7850 * g * HULL * 1.0043, more = (t) => t * 1e3 * g * HULL / (355e6 - own) * 7.85 * 1.0043;                                     // t of steel a m2 of hull to carry t tonnes a m2 at 355 MPa, when the steel must carry itself too
const steelEach = more(1), seaSteel = seaT * steelEach, spread = 1 / (1.285 / Math.sqrt(HULL * O.wall)), band = SEA.wide + 2 * spread, thick = load * SEA.wide / band * steelEach / 7.85;
const c = (h) => Math.sqrt(g * h), lap = ROUND / c(SEA.deep), k = 1 / R, sway = 0.0022 * g, wave = (h) => h * k * sway / (w * w - g * h * k * k);  // D: the ship's daily turn leans every floor by 0.22% of your weight, and that lean runs round once a turn
const helps = SEA.rho * 1e3 * SEA.wide * PI * R * R / (RING * 1e3);                                                                          // how much the sea answers when the ring's middle moves: over 1 is more than the push itself
const CD = 0.0025, lag = (days) => Math.sqrt(w * R / (days * 86400) * SEA.deep / CD), tilt = (days) => w * R / (days * 86400) / g * reach; // J: the drag of a smooth bed. All the water lags when the ring starts or stops, with nothing across it; with gates it leans instead
const part = seaT / REACHES, off = part * R / RING, cellar = { wide: SEA.wide, high: 6 }, holds = cellar.wide * cellar.high * reach, left = SEA.deep - cellar.high, drop = (holds * SEA.rho) * (SEA.deep - (cellar.high) / 2 + 1) / RING;
const eats = 1.1 * 0 + 2.763 * 7.5, bigger = (m) => eats * (m / 6.22) ** 2.25, grow = ROUND * SEA.wide * 1 * 0.15 / 0.07 / 1000;         // S5: kg a day for a 6.22 m shark; J: with weight to the 3/4. J: 1 g of carbon a m2 a day as on a rich coast, 15% of it into animals, 7% of whose wet weight is carbon
const salt = seaT * SEA.salt, chlorine = salt * 0.55, rockCl = chlorine / 717e-6;                                                          // 55% of sea salt is chlorine; S7: 717 parts in a million of the commonest-element meteorites
module.exports = { ROUND, R, ROW, WIDE, DEEP, bend, turns, SWING, winding, reach, FALL, POOL, water, flow, speed, SEA };
if (require.main === module) {
  const say = console.log;
  say(`THE STREAM: ${f(ROUND)} m round, ${WIDE} m wide, ${DEEP} m deep on average, in ${REACHES} reaches of ${f(reach)} m that each fall ${FALL} m (1 in ${f(1 / slope)})`);
  say(`  it runs at ${f(speed, 2)} m/s, ${f(flow, 2)} m3 a second: ${f(reach * winding / speed / 3600, 1)} hours from one town to the next, ${f(ROUND * winding / speed / 3600, 0)} hours round; a bend every ${f(bend)} m, ${f(bend / WIDE, 1)} widths, which makes it ${f(100 * (winding - 1))}% longer than the ring, ${f(ROUND * winding / 1000, 1)} km`);
  say(`  each town lifts it ${f(lift, 1)} m, ${f(pump / 1000)} kW at 70%, ${f(pump * REACHES / 1000)} kW a ring; it falls ${f(POOL, 1)} m in the square`);
  say(`  water ${f(water)} t, one part in ${f(RING / water)} of a ring; the soil it takes the place of weighs ${f(water * 1.6)} t at 1.6 t a m3; ${f(dry(ROUND * winding * WIDE))} t a day dries off`);
  say(`  the row: ${CELLS} cells, ${shared} shared already and ${centre} in the town centres, so ${homes} homes of ${f(HOMES)}, ${f(100 * homes / HOMES, 1)}%; ${f(ROUND * ROW / 1e4, 1)} ha, ${f(ROUND * ROW / 63000, 1)} m2 for each of 63,000 people`);
  say(`  or the ring grows by ${ROW} m: ${f(RING * ROW / O.len / 1e6, 1)} million t a ring, ${f(100 * ROW / O.len, 1)}%, and no home goes`);
  say(`  from its bank it stands ${[100, 250, 500, 1000, 2000].map((s) => `${f(seen(s))} m up at ${s}`).join(', ')}; it goes behind the spine for the last ${f(behind)} degrees of the ring; overhead 6 m is ${f(6 / (2 * R) * 180 / PI * 60, 1)} minutes of arc and its green ${f(ROW / (2 * R) * 180 / PI, 2)} degrees`);
  say(`  water falling 1 m lands ${f(lean(1) * 100, 1)} cm to the side, 2 m ${f(lean(2) * 100, 1)}, 5 m ${f(lean(5) * 100)}; a lap is ${f(ROUND / 42195, 3)} of a marathon`);
  say(`\nTHE SEA: ${SEA.wide} m wide, ${SEA.deep} deep: ${f(ROUND * SEA.wide * SEA.deep / 1e6, 2)} million m3, ${f(seaT / 1e6, 2)} million t, ${f(ROUND * SEA.wide * SEA.deep / 56450)} times the largest tank`);
  say(`  steel: ${f(steelEach, 2)} t for each t, ${f(seaSteel / 1e6, 2)} million t; together ${f(100 * (seaT + seaSteel) / RING, 1)}% of a ring; ${f(load, 1)} t a m2 against ${f(5.36, 1)} for homes, garden, roof and air; spread over ${f(band)} m the hull is ${f(thick, 2)} m thicker there, beside ${f(O.wall, 2)}`);
  say(`  waves: ${f(c(SEA.deep), 1)} m/s, once round in ${f(lap / 60)} minutes; the ring turns in ${f(O.turn, 1)} s, so the ship's daily turn raises ${f(wave(SEA.deep) * 100, 1)} cm; starting or stopping the ring in 30 days leaves a current of ${f(lag(30), 1)} m/s, in one day ${f(lag(1), 1)}; with ${REACHES} gates it leans ${f(tilt(30) * 100, 1)} cm and ${f(tilt(1), 2)} m instead`);
  say(`  balance: one of ${REACHES} parts, ${f(part / 1e6, 2)} million t, gone moves the ring's middle ${f(off, 1)} m (the magnets have 0.30, the balance tanks 53,000 t); an open sea answers a shift of the ring's middle ${f(helps, 2)} times over`);
  say(`  a cellar under it, ${cellar.wide} x ${cellar.high} m, takes ${f(holds)} m3 of a part's ${f(reach * SEA.wide * SEA.deep)}: the sea falls to ${left} m, and the ring's middle moves ${f(drop * 1000)} mm`);
  say(`  drying: ${f(dry(ROUND * SEA.wide))} t a day, ${f(dry(ROUND * SEA.wide) * 2442 * 1000 / 86400 / 1000)} MW; the homes give the ring's air ${f(HOMES * 79.5 / 1000)}`);
  say(`  salt ${f(salt)} t a ring; the chlorine in it, ${f(chlorine)} t, is in ${f(rockCl / 1e6)} million t of the richest common rock`);
  say(`  food: ${f(eats, 1)} kg of plankton a day for a shark of 6.2 m, ${f(bigger(12))} for 12 m, ${f(bigger(18.8))} for 18.8; the sea itself could grow ${f(grow)} kg a day, enough for ${f(grow / bigger(12))} of 12 m if they ate all of it`);
  say(`  a lap at 1.1 m/s takes ${f(ROUND / 1.1 / 3600, 1)} hours; both rings: ${f(2 * (seaT + seaSteel) / 1e6, 1)} million t, ${f(100 * 2 * (seaT + seaSteel) / 951e6, 1)}% of the ship and of each jump`);
  if (bad.length) { console.error('\nWRONG:\n  ' + bad.join('\n  ')); process.exit(1); } say('\nit all fits');
}
