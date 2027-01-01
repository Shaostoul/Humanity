// The sums behind docs/design/ship-network.md: what moves on one ring, what it asks of a way, how often a
// hanging tram would have to stop traffic if it stood on the floor, and what the network weighs in memory.
// `node network.js` prints them. Every number a person might argue with stands here at the top, with where it is from.
'use strict';

// The ring, as the generator has it (docs/design/home-grid.md sections 7, 8 and 12).
const RING = { around_m: 14592.1, along_m: 2670, avenues: 64, streets: 36, across: 256, homes: 16005, halls: 37, tram_lines: 16, tram_stops: 10, towns: 8 };
const YARD_EVERY_M = 57; // one yard between each two pods round the floor: 14,592 m over 256
// What moves (judgements, each marked so in the document).
const WEEK_H = 168, DAY_H = 24;
const CRATES_A_WEEK = 2;       // a home: one out, one back (the fleet study's traffic.js)
const CRATE = { l: 0.6, w: 0.4, h: 0.28 }; // a Euro container (KLT), high: 600 x 400 x 280 mm
const PALLET = { l: 1.2, w: 0.8, high_m: 1.12 }; // four crates to a layer, four layers
const CART = { speed: 1.7, pallets: 1, stop_s: 45, long_m: 2.2, wide_m: 1.2 }; // 1.7 m/s: an automated tow truck that pulls 5 t (STILL)
const TRAM = { headway_s: 180, speed: 20, car_m: 18 };
const GATE = { warn_s: 20, opens_s: 5 };   // 49 CFR 234.225: never less than 20 s
const NEXT_RING = { boxes_a_day: 2259 };   // traffic.js: what of the next ring goes in boxes of 25 t

const f = (x, d = 0) => x.toLocaleString('en-US', { maximumFractionDigits: d, minimumFractionDigits: d });
const say = (...a) => console.log(...a);

say('THE HOMES OF ONE RING');
const crates_day = RING.homes * CRATES_A_WEEK / 7;
const crates_pallet = Math.floor(PALLET.l / CRATE.l) * Math.floor(PALLET.w / CRATE.w) * Math.floor(PALLET.high_m / CRATE.h);
say(`  ${f(crates_day)} crates a day, one every ${f(86400 / crates_day, 1)} s; ${crates_pallet} to a pallet: ${f(crates_day / crates_pallet)} pallets a day`);
say(`  a town's hall: ${f(crates_day / RING.towns)} crates, ${f(crates_day / RING.towns / crates_pallet)} pallets a day, half in and half out`);
say(`  one street's hall: ${f(crates_day / RING.halls)} crates a day, ${f(crates_day / RING.halls / crates_pallet, 1)} pallets`);

say('ONE CART ON ITS ROUND');
const arc_m = RING.around_m / RING.tram_lines; // between two tram lines
for (const arcs of [1, 2, 4]) {
  const m = arc_m / arcs, yards = Math.round(m / YARD_EVERY_M), homes = RING.homes / (RING.halls - 1) / RING.tram_lines / arcs;
  const round_s = 2 * m / CART.speed + yards * CART.stop_s;
  say(`  ${f(m)} m of a hall, ${yards} yards, ${f(homes, 1)} homes: a round takes ${f(round_s / 60)} min; ${f(homes * CRATES_A_WEEK / 7, 1)} crates a day to carry; ${f((RING.halls - 1) * RING.tram_lines * arcs)} carts a ring`);
}
say(`  all the homes' freight in carts of one pallet, all day, needs ${f(crates_day / crates_pallet / (DAY_H * 3600 / (2 * 1200 / CART.speed + 600)), 1)} carts at 1,200 m a trip: waiting sets their number, not load`);

say('A TRAM ON THE FLOOR, ACROSS A HALL');
const shut_s = GATE.warn_s + (TRAM.car_m + 7.3) / TRAM.speed + GATE.opens_s;
say(`  gates shut ${f(shut_s, 1)} s for one car; both ways every ${TRAM.headway_s} s: shut ${f(200 * shut_s / TRAM.headway_s)}% of the time at worst`);
say(`  such crossings a ring: ${RING.tram_lines * RING.halls}`);

say('THE RIM CAR, from a turning ring to the still one');
const rim = 150.9, r = 2322.4;
for (const a of [1.0, 1.2]) say(`  at ${a} m/s2: ${f(rim / a)} s and ${f(rim * rim / 2 / a / 1000, 1)} km of ${f(2 * Math.PI * r / 1000, 1)} round, ${f(rim * 3.6)} km/h; weight ${f(rim * rim / r / 9.81, 2)} g to none`);
say(`  there and on to the other ring at 1.0: ${f(2 * rim / 60, 1)} min`);

say('  the same car at 1 m/s2 in rings of other sizes (weight 1 g at each floor): the part of a turn is always the same');
for (const blocks of [64, 48, 32, 16]) { const rr = r * blocks / 64, v = Math.sqrt(9.81 * rr); say(`    ${blocks} blocks: ${f(v)} s, ${f(100 * v * v / 2 / (2 * Math.PI * rr))}% of a turn`); }

say('THROUGH THE STERN RING to the bow one (the still rings do not touch each other)');
say(`  freight: ${f(crates_day / crates_pallet)} pallets a day, both ways together, one every ${f(86400 * crates_pallet / crates_day / 60, 1)} min`);
const along_s = RING.along_m / TRAM.speed + TRAM.speed / 1.2;
say(`  a person, moving: disc to stern ring ${f(rim / 60, 1)} min, along it ${f(along_s / 60, 1)} without a stop, on to the bow ring ${f(2 * rim / 60, 1)}: ${f((3 * rim + along_s) / 60, 1)} min`);

say('THE NEXT RING, on the still side only');
say(`  ${f(NEXT_RING.boxes_a_day)} boxes of 25 t a day each way, one every ${f(86400 / NEXT_RING.boxes_a_day, 1)} s, or every ${f(86400 / NEXT_RING.boxes_a_day / 2, 1)} s counting both`);

say('HOW FAR ONE SEES IN A HALL, before its own ceiling hides the rest');
const floor_r = 2322.4 + 18, ceil_r = floor_r - 13, eye_r = floor_r - 1.7;
say(`  ${f(Math.sqrt(eye_r ** 2 - ceil_r ** 2) + Math.sqrt(floor_r ** 2 - ceil_r ** 2))} m`);

say('SHAPES: 30 parts of 3,000 corners');
say(`  ${f(30 * (3000 * 32 + 4500 * 4) / 1048576, 1)} MB (32 bytes a corner, 4 an index)`);

say('THE NETWORK IN MEMORY, a ring');
const nodes = RING.homes * 3 + RING.avenues * (RING.streets + RING.halls) + RING.tram_lines * RING.tram_stops;
const edges = RING.homes * 3 + 2 * RING.avenues * (RING.streets + RING.halls);
say(`  written out: ${f(nodes)} places, ${f(edges)} ways, ${f((nodes * 32 + edges * 48) / 1048576, 1)} MB; as a rule worked out where it is asked: none`);
say(`  the crossings a long route is searched over: ${f(RING.avenues * (RING.streets + RING.halls))}`);
