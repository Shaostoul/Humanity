// trips.js: how long it takes from every plot of a ring to the nearest town centre, for each way of travelling and each
// number of centres. Run: node trips.js, for the ring of 64 cross paths with a tram line under every fourth; node trips.js 64 2 puts
// one under every second, and node trips.js 63 3 is the ring as it was until 2026-12-23. (J) marks a judgement.
//
// The floor is unrolled: z runs round the ring (0 at Main Street), x along the ship (0 at the middle street, where every
// centre stands). A home opens onto a street; streets and cross paths make a grid, so every way is counted along both.
const f = (v, d = 0) => v.toLocaleString('en-US', { maximumFractionDigits: d, minimumFractionDigits: d });

// ---- the ring (data/ship/gen_rules.ron and home-grid.md 12.6)
const asked = require.main === module ? process.argv.slice(2).map(Number) : [];
const PATH = 228, PATHS = asked[0] || 64, ROUND = PATH * PATHS, PAIR = 74, PAIRS = 36, CELL = 55;   // the pairs with homes; the herds' pair lies behind them
const EVERY = asked[1] || 4, LINES = PATHS / EVERY, LINE = PATH * EVERY;  // a tram line under every fourth cross path, and freight lanes under the others
const STOPS = [-16, -12, -8, -4, 0, 1, 5, 9, 13, 17];                   // the row pairs a line stops under; pair 1 is the first behind the middle street

// ---- how fast
const S = {
  walk: 1.2,                                                            // m/s, home-grid.md 12.2
  down: 1, up: 1,                                                       // minutes in a public stair cell's lift, waiting for it included (12.8)
  wait: 2, change: 3,                                                   // for an along line; from it to the round line (12.8)
  legAlong: 1,                                                          // minutes from one stop to the next along the ship: 296 m, 9 minutes the whole length (12.6)
  legRound: LINE / 7 / 60 + 0.56,                                       // from one round station to the next at 7 m/s, stopping at each: what halfway round in 23 minutes was, with 21 stations (12.6)
  round: 7, along: 8,                                                   // m/s, a cab: 25 km/h round the ring (12.1). Along it the limit is 40 km/h; 8 m/s is what is left after slowing for the halls it crosses (J)
  lift: 0.5, call: 1, turns: 0.5, square: 1.5,                          // minutes: the home's own lift; until a cab stands at the pod (J; Heathrow's came in 10 to 15 seconds); starting, turning and stopping (J); from the cab up to the square (J)
  bike: 4.2, ebike: 20 / 3.6, park: 1,                                  // m/s: 15 km/h pedalled and 20 with a motor (J; Dutch commuters in towns averaged 17.8 and 20.1); minutes to fetch and park it (J)
};

// ---- where the centres stand: cross paths counted from Main Street. 64 divides by 2, 4, 8 and 16; on the old ring of 63, 7 stood
// evenly on the lines (9 paths apart), 8 could not, and 9 could (7 apart) but only three of them on a line
const every = (n) => [...Array(PATHS / n).keys()].map((i) => i * n);
const SETS = PATHS === 63 ? { 1: [0], 2: [0, 30], 3: every(21), 4: [0, 15, 30, 48], 7: every(9), 8: [0, 9, 15, 24, 30, 39, 48, 54], 9: every(7), 21: every(3) }
  : { 1: [0], 2: every(PATHS / 2), 4: every(PATHS / 4), 8: every(PATHS / 8), 16: every(PATHS / 16) };
const MANY = PATHS === 63 ? 7 : 8;                                      // the number of centres the sums below compare with two
const ring = (a, b) => { const d = Math.abs(a - b) % ROUND; return Math.min(d, ROUND - d); };
const nearest = (z, at) => Math.min(...at.map((c) => ring(z, c * PATH)));

// ---- the ways, each in minutes from a home at (x, z)
const onFoot = (x, z, at, s = S) => (Math.abs(x) + nearest(z, at)) / s.walk / 60;
const byBike = (x, z, at, s = S, v = s.bike) => s.park + (Math.abs(x) + nearest(z, at)) / v / 60;
const stopX = (p) => (p - 0.5) * PAIR;
// from the middle of each line: ride round to the station nearest a centre, and walk what is left
const kept = new Map(), fromLine = (at, s) => {
  const key = at.join() + s.legRound + s.change + s.walk; if (kept.has(key)) return kept.get(key);
  const lines = [...Array(LINES).keys()], list = lines.map((l) => Math.min(...lines.map((q) => { const d = Math.abs(l - q), legs = Math.min(d, LINES - d); return (legs ? s.change + legs * s.legRound : 0) + nearest(q * LINE, at) / s.walk / 60; })));
  kept.set(key, list); return list;
};
const byTram = (x, z, at, s = S) => {
  let best = onFoot(x, z, at, s); const on = fromLine(at, s);
  for (let l = 0; l < LINES; l++) {
    const toLine = ring(z, l * LINE); if (toLine > LINE) continue;
    STOPS.forEach((p, i) => {
      const along = Math.min(Math.abs(i - 4), Math.abs(i - 5));         // both middle stops lie beside the middle street
      const t = (Math.abs(x - stopX(p)) + toLine) / s.walk / 60 + s.down + (along || on[l] ? s.wait : 0) + along * s.legAlong + on[l] + s.up;
      if (t < best) best = t;
    });
  }
  return best;
};
// a lane along the ship is one way (12.9), each the other way from the last
const LANES = [...Array(PATHS).keys()].filter((k) => k % EVERY).map((k, i) => ({ z: k * PATH, to: i % 2 ? -1 : 1 }));
const byCab = (x, z, at, s = S) => {
  let best = Infinity;
  for (const k of at) {
    const c = k * PATH; let m = Infinity;
    if (Math.abs(x) < PAIR / 2) m = ring(z, c); else for (const w of LANES) if (w.to === -Math.sign(x)) m = Math.min(m, ring(z, w.z) + ring(w.z, c));
    best = Math.min(best, s.lift + s.call + s.turns + m / s.round / 60 + Math.abs(x) / s.along / 60 + s.square);
  }
  return Math.min(best, onFoot(x, z, at, s));
};
const WAYS = {
  tram: { name: 'the trams as planned', go: byTram },
  faster: { name: 'the round tram at 10 m/s, its ceiling', go: (x, z, at, s = S) => byTram(x, z, at, { ...s, legRound: s.legRound - LINE * (1 / 7 - 1 / 10) / 60 }) },
  bike: { name: 'a bicycle on the streets', go: byBike },
  ebike: { name: 'an electric bicycle on the streets', go: (x, z, at, s = S) => byBike(x, z, at, s, s.ebike) },
  cab: { name: 'a cab from under your house', go: byCab },
};

// ---- every plot
const homes = []; for (let k = 0; k < PATHS; k++) for (let c = 0; c < 4; c++) for (let p = 0; p <= PAIRS; p++) homes.push({ x: (p - PAIRS / 2) * PAIR, z: k * PATH + 4 + (c + 0.5) * CELL, plots: p === 0 || p === PAIRS ? 1 : 2 });
const look = (way, at, s = S) => {
  const t = homes.map((h) => ({ t: WAYS[way].go(h.x, h.z, at, s), n: h.plots })).sort((a, b) => a.t - b.t), n = t.reduce((a, b) => a + b.n, 0);
  const part = (q) => { let k = 0; for (const h of t) { k += h.n; if (k >= q * n) return h.t; } return t[t.length - 1].t; };
  return { mean: t.reduce((a, b) => a + b.t * b.n, 0) / n, half: part(0.5), most: part(0.9), max: t[t.length - 1].t, in15: t.filter((h) => h.t <= 15).reduce((a, b) => a + b.n, 0) / n, plots: n };
};
module.exports = { S, SETS, WAYS, homes, look, nearest, LINE, ROUND, PATH, PAIR, PAIRS, CELL, f, byTram, byCab, ring };

if (require.main === module) {
  const say = (s = '') => console.log(s);
  say(`${f(look('cab', SETS[2]).plots)} plots, ${f(ROUND)} m round, a tram line every ${LINE} m`);
  for (const [n, at] of Object.entries(SETS)) {
    const gaps = at.map((c, i) => ((at[(i + 1) % at.length] - c + PATHS) % PATHS || PATHS) * PATH);
    say(`\n${n} centre${n > 1 ? 's' : ''} a ring, on cross paths ${at.join(', ')} (${at.filter((c) => c % EVERY === 0).length} on a tram line): ${f(Math.min(...gaps))}${Math.min(...gaps) === Math.max(...gaps) ? '' : ' to ' + f(Math.max(...gaps))} m apart; nobody more than ${f(Math.max(...homes.map((h) => nearest(h.z, at))))} m round from one`);
    for (const [id, w] of Object.entries(WAYS)) { const r = look(id, at); say(`  ${w.name.padEnd(40)} longest ${f(r.max, 1).padStart(5)}   nine in ten within ${f(r.most, 1).padStart(5)}   average ${f(r.mean, 1).padStart(5)}   within 15 minutes ${f(r.in15 * 100).padStart(3)}%`); }
  }
  // the fixed part of the trip: what is left when every tram line has a centre of its own
  const worst = homes.reduce((a, h) => { const t = byTram(h.x, h.z, SETS[2]); return t > a.t ? { t, h } : a; }, { t: 0 });
  say(`\nthe longest trip with two centres and the trams: ${f(worst.t, 1)} minutes, from x ${f(worst.h.x)}, z ${f(worst.h.z)}`);
  for (const n of [1, 2, MANY]) { const near = (way, m) => homes.filter((h) => WAYS[way].go(h.x, h.z, SETS[n]) <= m).reduce((a, h) => a + h.plots, 0), foot = homes.filter((h) => onFoot(h.x, h.z, SETS[n]) <= 15).reduce((a, h) => a + h.plots, 0); say(`${n} centre${n > 1 ? 's' : ''}: ${f(foot)} plots within 15 minutes on foot, ${f(near('ebike', 5))} within 5 by electric bicycle`); }
  say(`a visit across the ring, from the farthest home to the farthest home: by electric bicycle ${f(1 + (ROUND / 2 + 2 * 18 * PAIR) / S.ebike / 60, 1)} minutes; by cab ${f(S.lift + S.call + S.turns + ROUND / 2 / S.round / 60 + 2 * 18 * PAIR / S.along / 60 + S.lift, 1)} minutes; by tram ${f(2 * (490 / S.walk / 60) + S.down + S.wait + 4 + S.change + 19 * ROUND / 14364 + S.change + 4 + S.up, 1)}`);
  // how many cabs, at the busiest hour of a day
  const PEOPLE = Math.round(16577 / 63 * PATHS / 35 * 36), BUSY = 0.1, IN = 1.2, EMPTY = 1.6, BOARD = 1, STAND = 1;               // homes of one; rides a day each, their share in the busiest hour, people in a cab, driving empty between two rides, minutes to get in and out (all J)
  say('\nTHE CABS, at the busiest hour');
  for (const [n, RIDES] of [[2, 2], [2, 4], [MANY, 2], [MANY, 4]]) {
    const at = SETS[n], ride = look('cab', at).mean - S.lift - S.call - S.square, rides = PEOPLE * RIDES * BUSY / IN, cabs = rides * (ride + BOARD) * EMPTY / 60, each = rides / n, bays = each * STAND / 60;
    say(`  ${n} centres, ${RIDES} rides a person a day: ${f(rides)} rides an hour of ${f(ride, 1)} minutes, so about ${f(Math.ceil(cabs / 10) * 10)} cabs a ring; ${f(each)} an hour come to or leave each centre, ${f(bays, 1)} bays full at a time`);
  }
  // the halls a cab crosses on its lane along the ship
  const halls = 18, top = 40 / 3.6, craft = 2 * PEOPLE / 36 / 24, PEAK = 3, blocked = PEAK * craft / 2 * 15 / 3600;                   // three times the day's average, as master plan 3.22.16 counts craft
  say(`  from the far end a cab crosses ${halls} hangar halls, two fire walls each. At ${f(top, 1)} m/s without slowing ${f(18 * PAIR / top / 60, 1)} minutes, at ${S.along} m/s ${f(18 * PAIR / S.along / 60, 1)}; stopping at every hall adds about ${f(halls * (top / 1.2 + 2) / 60, 1)}. If every home's craft went out and in once a day, ${f(craft * PEAK)} would taxi in each hall in the busiest hour, half of them past a given lane, 15 s each: a lane is shut ${f(blocked * 100)}% of the time, so ${f(halls * blocked, 1)} stops a trip, about ${f(halls * blocked * 12 / 60, 1)} minutes, which is what ${S.along} m/s allows`);
  // trams that turn onto the round line by themselves, to save the change
  say(`  why no tram runs straight through to a centre: with two centres ${Math.floor(LINES / 4) * 2} half lines of ${60 / 3} cars an hour would share one track, a car every ${f(3600 / (Math.floor(LINES / 4) * 2 * 20))} s; a platform needs about 60`);
  // SMALL RIDES (2026-12-25): what you can carry indoors is not parked. Speeds in km/h on a street with people on it: an electric scooter averaged 18.4 and an electric
  // skateboard 19.3 on one ride through a town (S9); skates 16, the low end of 16 to 24 (S10); a balance board 14 of the 16 it can do (S11, J)
  const at8 = SETS[MANY], SPIN = Math.sqrt(9.81 * ROUND / 2 / Math.PI);
  say(`\nSMALL RIDES, to the nearest of ${MANY} centres, and to a hall there is only one of`);
  for (const [name, kmh, park] of [['an electric bicycle', 20, 1], ['a bicycle', S.bike * 3.6, 1], ['an electric scooter or skateboard', 19, 0], ['skates', 16, 0], ['a balance board', 14, 0]]) { const r = look('ebike', at8, { ...S, ebike: kmh / 3.6, park }); say(`  ${name.padEnd(36)} longest ${f(r.max, 1).padStart(4)}   average ${f(r.mean, 1).padStart(4)}   the one hall ${f(park + (ROUND / 2 + PAIRS / 2 * PAIR) / kmh * 3.6 / 60, 1)}`); }
  for (const [name, walk] of [['on foot', S.walk], ['with a board under your arm', 5]]) { const r = look('tram', at8, { ...S, walk }), one = look('tram', SETS[1], { ...S, walk }); say(`  the trams, ${name}: longest ${f(r.max, 1)}, average ${f(r.mean, 1)}; the one hall ${f(one.max, 1)}, average ${f(one.mean, 1)}`); } // the board ridden to and from the stops at 18 km/h, and all the way where that is quicker
  // the push at a steady speed on the flat: rolling (J: 0.006 for a bicycle's tyres, 0.015 for small ones) and air (J: 0.6 m2 for somebody standing), 75% of the battery reaching the wheel (J)
  const push = (kg, roll, kmh) => kg * 9.81 * roll + 0.5 * 1.2 * 0.6 * (kmh / 3.6) ** 2; for (const [name, kg, roll, kmh] of [['electric bicycle', 100, 0.006, 20], ['skateboard', 85, 0.015, 19]]) { const n = push(kg, roll, kmh); say(`  ${name}: a push of ${f(n)} N, ${f(n / 0.75 / 3.6, 1)} Wh a kilometre`); }
  say(`  if everybody on a ring rode 10 km a day at 12 Wh a kilometre: ${f(16005 * 10 * 12 / 1e6, 1)} MWh a day, ${f(16005 * 10 * 12 / 24 / 1000)} kW all day`);
  say(`  your weight round the ring: at 15 km/h ${[15, 20, 25, 40].map((k) => `${k}: +${f((1 + k / 3.6 / SPIN) ** 2 * 100 - 100, 1)}% with the spin, ${f((1 - k / 3.6 / SPIN) ** 2 * 100 - 100, 1)}% against it`).join('; ').replace(/^15: /, '')}`);
  // a board that floats: magnets over a metal sheet are lifted v / w times as hard as they are held back, w = 2 / (mu0 x conductivity x thickness)
  for (const mm of [6, 12, 25]) { const w = 2 / (4e-7 * Math.PI * 3.5e7 * mm / 1000), v = 25 / 3.6; say(`  a board on still magnets over ${mm} mm of aluminum at 25 km/h: held back by ${f(w / v * 100)}% of the weight, ${f(125 * 9.81 * w / v * v / 1000, 1)} kW for 125 kg; a lane 2 m wide round the ring is ${f(2 * ROUND * mm / 1000 * 2.7)} t`); }
  // how sure: each judged number made worse by half
  say(`\nHOW MUCH THE JUDGED NUMBERS MATTER (the longest trip by cab, two centres and ${MANY})`);
  for (const [k, v] of [['along', 18 * PAIR / 60 / (18 * PAIR / top / 60 + halls * (top / 1.2 + 2) / 60)], ['along', S.along / 1.5], ['round', S.round / 1.5], ['call', 5], ['turns', 1.5], ['square', 3]]) say(`  ${k} ${S[k]} to ${f(v, 1)}: ${f(look('cab', SETS[2], { ...S, [k]: v }).max, 1)} and ${f(look('cab', SETS[MANY], { ...S, [k]: v }).max, 1)}`);
}
