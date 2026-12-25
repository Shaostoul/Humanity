// outside-lamps.js (2026-12-24): the lamps on the ship's outside, so that anybody finds their way round it "in pitch black with no sun" (D, the operator): strings of lamps along its cords and edges, steady, never flashing.
// Run: node outside-lamps.js. A colour says what a thing is, and so does the pattern, for those who can't tell the colours apart. view.js draws every lamp in this list. Metres; x along the ship toward its stern, r out from its axis, th round it. D: decided; J: judged; S: a source in README.md
const G = require('./ships.js'), A = require('./sail.js'), C = require('./flower.js'), { arc } = require('./flower-draw.js'), LO = require('./lotus.js'), { f, S, OURS } = G, PI = Math.PI, D = S.ours.disc, B = G.BACK, back = D.x + G.DISC.deep;
const EVERY = 50, SEES = 2e-7;                                                                        // D: a lamp every 50 m of a string; S40: the least light at the eye, lux, that ships' lamps are reckoned by
// candela: J, a string's lamp is what a small boat carries to be seen 3 miles off (S40: 12); a tip's or a door's is brighter, for it ends something
const KINDS = {
  white: { means: 'the shape of the ship: what stands still', pattern: 'one by one', cd: 10 },
  amber: { means: 'it moves or turns', pattern: 'two by two', cd: 10 },
  green: { means: 'an open dock or door', pattern: 'two rows that run in toward it', cd: 30 },
  red: { means: 'keep away: engines, thrusters, mirrors', pattern: 'four in a square', cd: 30 },
}, TIP = 200, LMW = 100, MAST = 785;                                                                              // J: candela on every tip; lumens a watt; D: the mast's length (1.26)
// Every lamp: where it is, its colour, how bright, and what it turns with ('still', 'ring 0', 'crown 1', 'leaf 2'). side: metres to one side of th
const list = [], put = (k, x, r, th, on = 'still', side = 0, cd = KINDS[k].cd) => list.push({ k, x, r, th, on, side, cd });
const round = (k, x, r, on) => { if (k === 'amber') { const n = Math.round(2 * PI * r / EVERY / 2); for (let i = 0; i < n; i++) for (const e of [-3, 3]) put(k, x, r, i / n * 2 * PI, on, e); } else { const n = Math.round(2 * PI * r / EVERY); for (let i = 0; i < n; i++) put(k, x, r, i / n * 2 * PI, on); } };
const along = (k, x0, x1, r, th, on, side = 0) => { const n = Math.round((x1 - x0) / EVERY / (k === 'amber' ? 2 : 1)); for (let i = 0; i <= n; i++) for (const e of k === 'amber' ? [-3, 3] : [0]) put(k, x0 + (x1 - x0) * i / n + e, r, th, on, side); };
const outward = (k, x, r0, r1, th, side) => { const n = Math.round((r1 - r0) / EVERY); for (let i = 0; i <= n; i++) put(k, x, r0 + (r1 - r0) * i / n, th, 'still', side); };
const square = (x, r, th, half) => { for (const e of [-half, half]) for (const u of [-half, half]) put('red', x, r + u, th, 'still', e); };

// ---- What turns: both ends of each ring and eight lines along its hull; the crowns' tracks and every tower's tip ----
S.ours.made.forEach((g, i) => { for (const x of [g.x - 2, g.x + g.len + 2]) round('amber', x, g.hull + 4, `ring ${i}`); for (let q = 0; q < 8; q++) along('amber', g.x + 60, g.x + g.len - 60, g.hull + 4, q * PI / 4, `ring ${i}`); });
LO.CROWNS.forEach((c, i) => round('amber', c.x - 5, LO.HANG, `crown ${i}`));
for (const t of LO.towers()) put(t.way ? 'amber' : 'white', t.x + t.deep / 2, t.r0 + t.len * 1.03 + 13, t.th, t.way ? `crown ${t.layer}` : 'still', 0, TIP);
// ---- The flower: a white ring where its leaves stand, for that stands still; a pair of amber lamps every LEAF m along each leaf's keel and a brighter one on its end, for a leaf can move. The bow's petals too. flower-draw.js draws those that move ----
const LEAF = 1000; round('white', C.FOOT.x, C.FOOT.r + 6, 'still'); C.CROWNS.forEach((c, i) => { for (let k = 0; k < c.n; k++) { const th = (k + i / 3) / c.n * 2 * PI; for (let s = LEAF; s < c.L - LEAF / 2; s += LEAF) { const q = arc(c, s); for (const e of [-3, 3]) put('amber', q.x, q.r, th, `leaf ${i}`, e); } const q = arc(c, c.L); put('amber', q.x, q.r, th, `leaf ${i}`, 0, TIP); } });
for (let k = 0; k < C.BOW.n; k++) put('amber', -C.BOW.near - C.BOW.thick / 2, C.BOW.r + C.bowL, (k + 0.5) / C.BOW.n * 2 * PI, 'petal', 0, TIP); round('white', -C.BOW.near, C.BOW.r + 6, 'still');
// ---- What stands still: the spine, the towers in the gap, the mast, the rims, the piers ----
for (let q = 0; q < 4; q++) along('white', 40, D.x - 30, 153, q * PI / 2 + PI / 4, 'still');
for (let q = 0; q < 8; q++) for (const e of [-18, 18]) outward('white', OURS.len + G.GAP / 2, 200, OURS.crown - 30, q * PI / 4, e);
for (let q = 0; q < 2; q++) along('white', 0, 1, 21.5, q * PI + 0.7, 'mast'); for (const x of [D.x - 2, back + 2]) round('white', x, D.R, 'still'); for (const r of [400, 1220, 1760]) round('white', back + 14, r, 'still');
for (let i = 0; i < 8; i++) for (const e of [-22, 22]) outward('white', back + B.piers.h + B.piers.deep + 3, B.piers.r0, B.piers.r1, i * PI / 4, e);
// ---- Docks: green when a berth is free and open; dark when it isn't. Red: the engine banks, the thrusters, the mast's mirror ----

for (let i = 0; i < 8; i++) for (const e of [-1, 1]) for (let q = 0; q < 6; q++) for (const u of [-1, 1]) list.push({ k: 'green', x: back + B.piers.h + B.piers.deep, r: B.piers.r1 + 20 + 30 * q, th: i * PI / 4, on: `berth ${i} ${e}`, side: e * 62 + u * (32 + 7 * q), cd: KINDS.green.cd });
for (let i = 0; i < 8; i++) { square(back + B.drives.h + 4, B.drives.r, i * PI / 4 + PI / 8, 55); for (const u of [-0.03, 0.03]) square(back + 50, B.jets.r, i * PI / 4 + u, 16); }
for (const e of [-1, 1]) square(A.CONE + e * 300, 300, e > 0 ? PI : 0, 10);
const mastN = 2 * Math.round(MAST / EVERY), all = list.length - 4 + mastN, light = list.reduce((a, e) => a + e.cd, 0) + (mastN - 4) * KINDS.white.cd, watts = 4 * PI * light / LMW, seen = (cd) => Math.sqrt(cd / SEES);
module.exports = { EVERY, KINDS, TIP, list, seen, light, watts, all };

if (require.main === module) {
  const say = (t) => console.log(t); say('THE LAMPS ON THE OUTSIDE'); for (const [k, e] of Object.entries(KINDS)) { const q = list.filter((l) => l.k === k), tips = q.filter((l) => l.cd === TIP).length; say(`  ${k}, ${e.pattern}: ${e.means}: ${f(q.length - tips + (k === 'white' ? mastN - 4 : 0))} on strings${tips ? `, ${f(tips)} on tips` : ''}`); }
  say(`  a string has a lamp every ${EVERY} m. One of 10 candela is seen by itself from ${f(seen(10) / 1e3)} km, one of 30 from ${f(seen(30) / 1e3)}, a tip's of ${TIP} from ${f(seen(TIP) / 1e3)}`);
  say(`  all ${f(all)} together take ${f(watts / 1e3)} kW. About half of them are hidden behind the ship, so by its lamps alone it can be made out from about ${f(seen(light / 2) / 1e3, 0)} km, as a glow wider than a full Moon; from ahead, by the face, from about ${f(seen(light / 2 + LO.faceCd) / 1e3)}, as a star`);
}
