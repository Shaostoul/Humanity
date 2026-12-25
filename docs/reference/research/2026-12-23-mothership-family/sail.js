// sail.js (2026-12-24, cut to this on the 25th): how large a sail must be to move a ship, and the star's light that every study here counts with. The flower that stands ahead of the bow is cup.js.
// (Before it the sail was a bell of live ribbons, then three wheels of blades; README.md says why neither.) Run: node sail.js. D: a decision or a figure of the plan. S19: a source in README.md. J: a judgement of this study.
const G = require('./ships.js'), { f } = G, PI = Math.PI, bad = [];
const C = 299792458, SUN = 1361, REACTORS = 68, EACH = 302e6, LAMPS = 2 * 28 * EACH, CONE = -400;                                      // S19: watts a m2 at the Earth's distance; D (1.25): the ship's reactors, and the 28 a ring that an ordinary day by lamps everywhere takes; where the mast's mirror stands
const P = SUN / C, SHIP = G.WEIGHT.all * 1e9, year = 3.156e7, sailFor = (mass, dv, gsm = 5) => { const a = dv / year, per = 2 * 0.9 * P - gsm / 1e3 * a; return Math.sqrt(mass * a / per / PI); }, inYear = (r, mass) => 2 * 0.9 * P * PI * r * r / mass * year;   // flat to the light, 90% thrown back; its own film to carry too. dv: m/s gained in a year
module.exports = { sailFor, inYear, SHIP, SUN, REACTORS, EACH, LAMPS, CONE };
if (require.main === module) {
  const say = (t) => console.log(t), km = (v, d = 0) => f(v / 1000, d); say('A SAIL AS AN ENGINE');
  for (const [n, m] of [['our whole ship, 0.95 Gt', SHIP], ['the nested ship with its spine, disc and full tanks, 1.50 Gt', 1.5e12], ['the disc alone, 0.11 Gt', 0.113e12], ['the factory ship without its rock, 0.1 Gt', 0.1e12], ['a freighter of 200,000 t', 2e8], ['a yacht of 2 t', 2e3]]) { const r = sailFor(m, 1000); say(`  ${n}: 1 km/s in a year takes a sail ${r > 2000 ? km(2 * r) + ' km' : f(2 * r) + ' m'} across, ${m < 1e4 ? f(PI * r * r * 5 / 1e3) + ' kg' : f(PI * r * r * 5 / 1e12, r > 1e5 ? 1 : 4) + ' million t'} of film`); }
  say(`  the Moon is 3,475 km across; a sail that size gives our ship ${f(inYear(1737.4e3, SHIP) / 1000, 1)} km/s a year`);
  { const F = SHIP * 1000 / year, ve = 30e3, prop = SHIP * 1000 / ve; say(`  1 km/s a year is a pull of ${f(F / 1e6)} MN; electric engines (30 km/s) would throw away ${f(prop / 1e9)} million t and take ${f(0.5 * prop * ve * ve / year / 1e9)} GW all year to do the same`); }
  if (bad.length) { console.error('\nDOES NOT FIT:\n  ' + bad.join('\n  ')); process.exit(1); } say('\neverything fits');
}
