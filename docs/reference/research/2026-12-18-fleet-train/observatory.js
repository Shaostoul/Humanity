// observatory.js: how many people the glass observatory on the mast holds, and how they get out (master plan 1.26,
// 2026-12-24). Run: node observatory.js. S sourced (README section 22), D derived elsewhere, J judgement.
const log = require.main === module ? console.log : () => {};  // spec.js of the mothership family takes only the numbers of people
const PI = Math.PI, f = (x, d = 0) => x.toLocaleString('en-US', { minimumFractionDigits: d, maximumFractionDigits: d });
const min = (s) => (s < 100 ? `${f(s)} s` : s < 7200 ? `${f(s / 60, s < 600 ? 1 : 0)} min` : s < 172800 ? `${f(s / 3600)} h` : `${f(s / 86400)} days`);

// ---- The place (bow-mast.js) ----
const R = 25, MAST_R = 20, MAST_LONG = 725, STOP = 765;       // D: ball and mast radius; the mast's plain part; the cars' stop, m ahead
const cut = Math.sqrt(R * R - MAST_R * MAST_R), cap = R - cut; // D: the steel fifth is the last 10 m of the ball
const ball = 4 / 3 * PI * R ** 3, capV = PI * cap ** 2 * (3 * R - cap) / 3, glass = 2 * PI * R * (R + cut);
const mastV = PI * MAST_R ** 2 * MAST_LONG - capV;            // the ball's end bulges into the mast
const PANE = Math.sqrt(3) / 4 * 3.3 ** 2, BARS = 6900;        // D: the biggest pane, m2; the bars' whole length, about, m
// ---- People ----
const N = [300, 500];
const CO2_AWAKE = 7.2e-4 * 60, CO2_DAY = 0.91 / 24;           // S1: kg an hour, awake and still; and over a day, sleep counted
const PPM = 1.839e-3;                                         // kg of CO2 in a m3 for each 1,000 ppm at 20 C (D)
const FAN = [4.57 / 60, 36.58 / 60], LIMIT = 3 / 760 * 1e6;   // S2: air speeds that stop pockets forming, m/s; 3 mmHg, ppm
// ---- Air through a hole (sealing.js) ----
const P0 = 101.325, CD = 0.6, Rg = 287.05, T = 293.15, rho = P0 * 1e3 / (Rg * T), g = 1.4;
const q = CD * P0 * 1e3 * Math.sqrt(g / (Rg * T)) * (2 / (g + 1)) ** ((g + 1) / (2 * (g - 1))) / rho; // m3/s for each m2 of hole
// sealing.js's sum: the air stays at 20 C and the hole passes 0.6 of the ideal. Over minutes the air left behind cools as it spreads, and a sharp
// hole into a vacuum passes nearer 0.84 (S, from memory), so each time is given from the worst sum (both of those) to sealing.js's own.
const FAST = 0.84 / CD, slow = (V, A, kpa) => V / (q * A) * Math.log(P0 / kpa), fast = (V, A, kpa) => V / (FAST * q * A) * ((P0 / kpa) ** (1 / 7) - 1) / 0.2;
const until = (V, A, kpa) => `${min(fast(V, A, kpa))} to ${min(slow(V, A, kpa))}`;
const after = (V, A, s) => [P0 * (1 + 0.2 * FAST * q * A * s / V) ** -7, P0 * Math.exp(-q * A * s / V)], high = (p) => f(-8430 * Math.log(p / P0));
// ---- Chosen here (J) ----
const OPEN_D = 9, OPEN_AT = 13;                               // two round openings in the steel fifth, their middles 13 m off the axis
const MOVE = 0.5, LANES = 8, EVERY = 4;                       // hand over hand along a rail, m/s; lines through one opening, a person every 4 s in each
const CAR = 50, BOARD = 120, PUSH = 0.981;                    // people in a car; s to fill or empty it; D: the rail's 0.1 g
const HUB = 2670 + 40 + STOP;                                 // D: from the middle of the hub to the stop, m
const FAR = [0, 77, 62];                                      // D: the longest way along the ball's own rails to an opening, by one opening and by two, m
const FLAP = 25;                                              // m2 of flaps in the wall between the two tunnels

log('--- the place ---');
log(`the ball ${f(ball)} m3, ${f(capV)} of it in the steel fifth; glass ${f(glass)} m2; the mast behind it ${f(mastV)} m3, ${f(mastV * rho / 1e6, 1)} kt of air`);
log(`the air pulls the mast's 25 mm wall with ${f(P0 * 1e3 * MAST_R / 0.025 / 1e6)} MPa round and ${f(P0 * 1e3 * MAST_R / 0.05 / 1e6)} along, of 355`);
const near = 2 * PI * (R - 2) * (R - 2 + cut);                // a shell 2 m in from the glass, where people look out
for (const n of N) log(`${n} people: ${f((ball - capV) / n)} m3 each; two meters from the glass ${f(near / n, 1)} m2 each, a circle ${f(2 * Math.sqrt(near / n / PI), 1)} m across; they hide ${f(100 * n * 0.7 / near)}% of the sky from its middle`);
log(`300 at a time, an hour each, 12 hours a day: 125,000 people have each been once in ${f(125000 / 3600)} days`);

log('\n--- the air they breathe ---');
for (const n of N) {
  const up = n * CO2_AWAKE / (ball * PPM) * 1000, day = n * CO2_DAY / (ball * PPM) * 1000;
  log(`${n}: carbon dioxide rises ${f(up)} ppm an hour awake (${f(day)} on a day's average) with the air well mixed and nothing fresh; from 1,000 ppm to NASA's 3 mmHg (${f(LIMIT)}) in ${f((LIMIT - 1000) / up)} h; 8 L/s each is ${f(n * 0.008, 1)} m3/s of fresh air`);
}
log(`nothing rises without weight: with no fans an hour's breath is a bubble of 3% air ${f(2 * (CO2_AWAKE / (30 * PPM) * 3 / 4 / PI) ** (1 / 3), 1)} m across round one's own head`);

log('\n--- a person adrift in the middle ---');
const drag = 0.5 * rho * 0.7 / 75;                            // J: 0.7 m2 across the wind, 75 kg, a drag of 1
const adrift = (u) => { let v = 0, x = 0, t = 0; while (x < R) { v += drag * (u - v) ** 2; x += v; t++; } return t; };
for (const u of FAN) log(`fans at ${f(u, 2)} m/s carry them to the glass in ${min(adrift(u))}`);
const inside = 3.3 * Math.sqrt(3) / 6;
log(`rails along every bar: ${f(BARS / 1000, 1)} km, and no part of the glass over ${f(inside, 2)} m from one`);

log('\n--- the ways out ---');
const each = PI * OPEN_D ** 2 / 4, both = 2 * each;
log(`two openings ${OPEN_D} m across, ${f(each)} m2 each, ${2 * OPEN_AT} m between their middles (half the ball is ${R}); ${f(MAST_R - OPEN_AT - OPEN_D / 2, 1)} m of steel outside each and ${f(2 * OPEN_AT - OPEN_D)} between`);
log(`the code's width for 500 on the level: ${f(500 * 0.2 * 0.0254, 1)} m in all`);
const out = (n, doors) => FAR[doors] / MOVE + n * EVERY / (LANES * doors);
for (const n of N) log(`${n} out in ${min(out(n, 2))}, by one opening ${min(out(n, 1))}, the farthest coming ${FAR[2]} or ${FAR[1]} m along the rails at ${MOVE} m/s`);
log(`through the one 0.9 x 2 m door there was, a person every ${EVERY} s: 300 in ${min(300 * EVERY)}, 500 in ${min(500 * EVERY)}`);

log('\n--- a whole pane gone, all 27 cm of it ---');
for (const [who, V] of [['the ball alone, its door shut', ball], ['the ball with the mast open behind it', ball + mastV]])
  log(`${who}: ${f(q * PANE)} m3/s through ${f(PANE, 1)} m2; 70 kPa after ${until(V, PANE, 70)}, 37.6 after ${until(V, PANE, 37.6)}`);
for (const [n, d] of [[300, 2], [500, 2], [300, 1], [500, 1]]) {
  const s = out(n, d), p = after(ball + mastV, PANE, s);
  log(`  ${n} by ${d}: all out after ${min(s)}, the air then ${f(p[0])} to ${f(p[1])} kPa, like ${high(p[0])} to ${high(p[1])} m up; the wind in the openings ${f(q * PANE / (d * each), 1)} m/s, a push of ${f(drag * 75 * (q * PANE / (d * each) + MOVE) ** 2)} N`);
}
for (const r of [2, 3, 5, 10]) { const w = q * PANE / (2 * PI * r * r); log(`  ${r} m from the hole: ${f(w, 1)} m/s, a pull of ${f(drag * 75 * w * w, 1)} N on someone not holding on`); }
for (const k of [3, 10]) log(`  ${k} panes at once: 70 kPa after ${until(ball + mastV, k * PANE, 70)}, 37.6 after ${until(ball + mastV, k * PANE, 37.6)}, ${f(k * q * PANE / both)} m/s in the openings`);
log(`the refuge is the mast: ${f(mastV)} m3, ${f(mastV / 500)} each for 500, 3% carbon dioxide after ${min(mastV * 29.6 * PPM / (500 * CO2_DAY) * 3600)}`);
const across = (A) => (q * PANE / 2 / (CD * A)) ** 2 * rho / 2; // half the pane's air crosses the wall when one opening is blocked
log(`flaps of ${FLAP} m2 in the wall between the tunnels hold it to ${f(across(FLAP) / 1000, 2)} kPa when one opening is blocked; with none, one tunnel alone would feed the ball: ${f(P0 * Math.exp(-q * PANE * out(500, 1) / (ball + mastV / 2)))} kPa after ${min(out(500, 1))}, and the wall would carry the rest of an atmosphere`);
log(`if it is the mast that is holed, the ball shut: ${f(ball / 500)} m3 each, 3% after ${min(ball * 29.6 * PPM / (500 * CO2_DAY) * 3600)}`);
const E = 210e9, thick = R * Math.sqrt(1.5 * P0 * 1e3 / (1.21 * 0.2 * E)); // a smooth shell pushed on its outside: 0.2 of the ideal buckling load (S, from memory), and 1.5 over
log(`then the mast's air pushes on the steel fifth from its outside: ${f(thick * 1000)} mm if smooth, ${f(2 * PI * R * cap * thick * 7850 / 1e6, 1)} kt; ribs would make it lighter`);
log(`the air pushes a shut door ${OPEN_D} m across with ${f(P0 * each / 9.80665 / 1000 * 1000)} t`);

log('\n--- the rail ---');
const ride = 2 * Math.sqrt(HUB / PUSH), round = 2 * (ride + BOARD);
log(`${f(HUB)} m from the hub at 0.1 g: ${min(ride)}, ${f(Math.sqrt(HUB * PUSH))} m/s at most; there, back and two stops ${min(round)}`);
for (const n of N) for (const tracks of [2, 1]) {
  const trips = Math.ceil(n / CAR / tracks);
  log(`${n} people, ${tracks} track${tracks > 1 ? 's' : ''}, one car of ${CAR} on each: the last is at the hub after ${min(BOARD + (trips - 1) * round + ride)}`);
}
log(`hand over hand down the mast's ${STOP} m to the spine: ${min(STOP / MOVE)}`);
log(`a light wall down the middle, 30 kg a m2 (J): ${f(MAST_LONG * 2 * MAST_R * 30 / 1e6, 1)} kt`);

module.exports = { usual: N[0], event: N[1] };
