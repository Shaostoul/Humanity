// track.js (2026-12-24): a race track right round a ring: how heavy driving makes you, which way races go, how tight it may weave and what the walls must stop.
// Run: node track.js. README.md, "A race track", says what it means. J: a judgement of this study.
const O = require('../2026-12-23-mothership-family/ships.js').OURS, g = 9.80665, PI = Math.PI, f = (v, d = 0) => v.toLocaleString('en-US', { maximumFractionDigits: d, minimumFractionDigits: d }), bad = [], must = (ok, why) => { if (!ok) bad.push(why); };
const R = O.R, ROUND = 2 * PI * R, V = O.w * R, ms = (kmh) => kmh / 3.6;                                                                       // V: how fast the floor itself runs
const weight = (kmh) => ((V + ms(kmh)) / V) ** 2;                                                                                              // minus: against the turn
const rises = (kmh, u) => R * (1 - (V + ms(kmh)) / Math.hypot(V + ms(kmh), u));                                                                 // how high a thing thrown up at u m/s from a moving car gets: it flies straight, and the floor curves up to it
const at = (g1) => (Math.sqrt(g1) - 1) * V * 3.6;                                                                                              // km/h with the turn that gives this weight
// ---- the strip: the first row behind the bow ring's front wall, 34 m deep, the road in a cutting
const ROW = 34, WALL = 1, ROAD = 12, EDGE = 1.5, DEEP = 6, UNDER = 13, DECK = 5, swing = (ROW - 2 * WALL - ROAD - 2 * EDGE) / 2, radius = (L) => L * L / (4 * PI * PI * swing);      // J: 12 m of road and 1.5 m of run-off a side
const grip = 1.0, top = (r) => { const v = Math.sqrt(r * g * grip); return v < V ? v / (1 - v / V) * 3.6 : Infinity; }, topBack = (r) => { const v = Math.sqrt(r * g * grip); return v / (1 + v / V) * 3.6; };   // J: tyres hold as much sideways as they press down. With the turn, faster means heavier means more grip
const ROOF = 66, CAR = 0.9, CARS = 20, RING = O.mass * 1e9;                                                                                    // t; J: twenty cars of 0.9 t with their drivers
must(rises(300, 20) < DEEP + 5, 'a wheel goes over the net'); must(rises(-300, 20) > ROOF, 'against the turn is not as bad as said'); must(DEEP < DECK + UNDER - 6, 'no room left under the road');
console.log(`THE FLOOR runs at ${f(V * 3.6)} km/h; a lap is ${f(ROUND)} m`);
for (const k of [30, 100, 200, 300]) console.log(`  ${k} km/h: ${f(weight(k), 2)} times your weight with the turn, ${f(weight(-k), 2)} against it; a lap in ${f(ROUND / ms(k) / 60, 1)} minutes; a wheel thrown up at 20 m/s rises ${f(rises(k, 20), 1)} m with it, ${f(rises(-k, 20))} against it (20 on Earth)`);
console.log(`  one and a half times your weight comes at ${f(at(1.5))} km/h, twice at ${f(at(2))}`);
console.log(`THE STRIP: ${ROW} m, the road ${ROAD} m with ${EDGE} m to each side, weaving ${f(swing, 1)} m either way in a cutting ${DEEP} m deep (the deck is ${DECK}; with 2 m for the road's own steel ${DECK + UNDER - DEEP - 2} m stay clear below)`);
for (const L of [152, 228, 456]) console.log(`  a weave every ${L} m bends at ${f(radius(L))} m: ${top(radius(L)) > 500 ? 'flat out' : 'up to ' + f(top(radius(L))) + ' km/h'} with the turn, ${f(topBack(radius(L)))} against it, ${f(Math.sqrt(radius(L) * g) * 3.6)} on Earth`);
console.log(`THE RING: ${CARS} cars at 300 km/h weigh ${f(CARS * CAR * weight(300))} t on the road, slow it by ${f(CARS * CAR * ms(300) / RING * 1e6, 1)} millionths of a metre a second and, all in one bunch, move its middle ${f(CARS * CAR * weight(300) * R / RING * 1e3, 2)} mm`);
console.log(`  overhead a car of 5 m is ${f(5 / (2 * R) * 180 / PI * 60, 1)} minutes of arc`);
if (bad.length) { console.error('\nWRONG:\n  ' + bad.join('\n  ')); process.exit(1); } console.log('\nit all fits');
