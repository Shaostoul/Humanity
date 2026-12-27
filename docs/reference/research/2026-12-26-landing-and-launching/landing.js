// How craft land on the ship and leave it: every figure of README.md beside this file. `node landing.js`, no downloads.
// Metres, seconds, tonnes. What a line rests on: P the master plan or a study it names, D a data file, J a judgement.
const PI = Math.PI, g = 9.80665, f = (x, n = 0) => x.toLocaleString('en-US', { minimumFractionDigits: n, maximumFractionDigits: n }), say = (s) => console.log(s), head = (s) => say(`\n${s}`);
const must = (ok, why) => { if (!ok) { console.error('WRONG: ' + why); process.exitCode = 1; } };

// ---- The ring of 64 blocks (P 1.28) ----
const FLOOR = 2322.4, UNDER = [5, 18], HULL = FLOOR + 20, LONG = 2670, WALL = 0.745, STEEL = 7.85, RING_MT = 446, AIR_M3 = 2.1e9;   // UNDER: the hangars' level, out from the floor (D gen_rules.ron, stack)
const w = Math.sqrt(g / FLOOR), TURN = 2 * PI / w, at = (r) => w * r, weight = (r) => w * w * r, RIM = at(HULL);
const TOWNS = 8, HALLS = 36, HOMES = 16749, ATOWN = HOMES / TOWNS, PEOPLE = 62500, PAIR = 74, HALL_LONG = 55, BLOCK = 228;   // homes a ring (P 1.28); people a ring at the plan's 125,000 (P 1.27)
const TNT = 4.184e9, ke = (t, v) => 0.5 * t * 1000 * v * v;
// ---- The still hoop between the rings (D still_ring.ron, P 1.31), from the floor, plus outward ----
const GAP = 80, HOOP = { wide: 70, inner: -22.39, outer: 26, slot: [8, 14] }, CLEAR = (GAP - HOOP.wide) / 2;
// ---- A craft: an F-22's size (P 1.12), 20 t (the town centres' study) ----
const CRAFT = { long: 18.9, wide: 13.6, high: 5.1, t: 20 }, share = (dv, isp = 320) => 1 - Math.exp(-dv / (isp * g));

say(`THE RING turns once in ${f(TURN, 1)} s; its hull passes at ${f(RIM, 1)} m/s; weight there ${f(weight(HULL) / g, 3)} g. A town has ${f(ATOWN)} homes on ${f(2 * PI * FLOOR / TOWNS)} m round and ${f(LONG)} m along`);

head('WHAT STANDS BEFORE EVERY END OF A RING');
say(`  the hoop reaches from ${-HOOP.inner} m above the floor to ${HOOP.outer} below it, ${HOOP.outer - 20} m outside the hull, and stands ${CLEAR} m from the wall. The hangars' level is ${UNDER[0]} to ${UNDER[1]} below the floor: covered whole`);
say(`  its slot for the ring's magnet plate is ${HOOP.slot[0]} to ${HOOP.slot[1]} below the floor, in the middle of that level: ${HOOP.slot[0] - UNDER[0]} m are left above the plate and ${UNDER[1] - HOOP.slot[1]} below`);
must(HOOP.inner < UNDER[0] && HOOP.outer > UNDER[1], 'the hoop leaves the hangars\' level open');

head('THE FIGURES ASKED ABOUT');
{ const a = 0.3 * g, t = RIM / a; say(`  the still hoop to the rim's speed at 0.3 g: ${f(t, 1)} s over ${f(RIM * t / 2 / 1000, 1)} km, ${f(100 * RIM * t / 2 / (2 * PI * (FLOOR + HOOP.outer)))}% of the way round`); }
const DROP = 20, DECK = HULL + DROP, gd = weight(DECK), vd = at(DECK);
for (const v of [10, 15, 27, 40]) say(`  ${v} m/s lengthwise: ${f(v * v / 2 / (0.4 * gd))} m on skids that hold with 0.4 of the weight, ${f(v * v / 2 / (0.1 * gd))} m if they hold with 0.1, ${f(v * v / 2 / (2 * g))} m on a cable at 2 g`);
say(`  an aircraft carrier's cable: 130 knots, ${f(130 * 0.5144)} m/s, in 105 m (S1): ${f((130 * 0.5144) ** 2 / 2 / 105 / g, 1)} g`);

head(`THE WAY IN to a deck ${DROP} m under the hull: a straight line that touches the circle the deck runs on`);
const low = (t) => Math.hypot(DECK, vd * t) - DECK, V = 27;
say(`  it moves at ${f(vd, 1)} m/s there, ${f(gd / g, 3)} g`);
for (const t of [1, 2, 3, 5, 10, 60]) say(`  ${t} s before: ${f(V * t)} m ahead and ${f(low(t), low(t) < 20 ? 1 : 0)} m lower`);
const WIDE = 40, sideways = (WIDE - CRAFT.wide) / 2, room = DROP - CRAFT.high;
say(`  a deck ${WIDE} m wide forgives ${f(sideways, 1)} m either way, ${f(sideways / vd, 3)} s; an arm that forgives half a metre, ${f(0.5 / vd, 4)} s: ${f(sideways / 0.5)} times as much`);
say(`  ${f(room, 1)} m between a craft on it and the hull; one that hangs under a rail (6 m of rail, 2 of carriage) reaches ${f(6 + 2 + CRAFT.high, 1)} m down. Too high by 1, 2, 3 m it drops onto the deck at ${[1, 2, 3].map((h) => f(Math.sqrt(2 * gd * h), 1)).join(', ')} m/s`);
for (const inset of [40, 100, 150]) { const t = (inset + CLEAR - CRAFT.long / 2) / V; say(`  touching ${inset} m in from the ring's end it is ${f(low(t))} m under the deck where it leaves the hoop behind: docks on the hoop may hang ${f(DROP - 6 + low(t) - CRAFT.high - 10)} m below it, with 10 m to spare`); }
say(`  FROM THE STERN: the disc's rim, ${55 - 20} m outside the hull, would be clear; but the hinges of the 39 big leaves stand ${f(2570 - HULL)} m outside it, 60 m from the ring's end, and the last 5 of 72 rows let nothing go`);
say(`  FROM THE BOW: the armor's petals stand open there, their outer feet ${f(2404 - HULL)} m outside the hull and 84 m ahead of the ring; at that place the way in is ${f(DROP + low((150 + 84) / V))} m out, among them`);

head('THE LINE OF OPENINGS');
const LOCK = { along: 17.4, round: 21.2, high: 12, clear: 15.6 }, collar = (a) => 3 * a * a * WALL * STEEL;   // the town centres' study: the strip that is cut is laid beside the opening, one and a half openings longer at each end (J)
const row = (n, a, what) => say(`  ${what}: ${f(n)} a ring, ${f(collar(a))} t of steel each, ${f(n * collar(a) / 1e6, 1)} million t, ${f(100 * n * collar(a) / RING_MT / 1e6, 1)}% of a ring`);
row(HALLS * TOWNS, LOCK.clear, `one for each hall and town, open ${LOCK.clear} m along the ship`); row(HALLS * TOWNS, LOCK.round, 'the same turned, the craft pointing along the ship');
for (const n of [4, 10]) { row(HALLS * n, LOCK.clear, `today's plan, ${n} small locks a hall`); row(HALLS * n, 35, `today's plan, ${n} a hall for a C-130, 35 m along the ship`); }
{ const cut = HALLS * LOCK.clear / LONG; say(`  along one line ${f(100 * cut)}% of the hoops are cut, so the steel between two openings carries ${f(1 / (1 - cut), 2)} times its share`); }
say(`  a hatch 1.2 m wide for people: ${f(collar(1.2))} t. Between two of the narrow roof's girders there are ${f(27.5 - 1.6, 1)} m; the lock with its walls takes ${f(LOCK.round + 1.2, 1)}`);

head('BERTHS IN ONE LINE 55 M WIDE, in place of the hangars');
{ const lane = 17, deep = LOCK.round + 1.2, side = 55 - lane - deep, fore = Math.floor((HALL_LONG - 18.6) / 8), full = Math.floor(HALL_LONG / 8), big = 3, small = 2 * (fore + full);   // across: the locks' row, the lane, a row of berths. A strip of pods crosses every 74 m, and only the lane goes through it
  must(side >= CRAFT.wide + 1.2, 'no F-22 berth beside the lane'); must(18.6 + 19.8 <= HALL_LONG && 2 * 19.8 <= HALL_LONG, 'not three F-22s');
  say(`  across: the lock ${f(deep, 1)} m, the lane ${lane}, the berths ${f(side, 1)}. Each ${PAIR} m along holds ${big} craft of an F-22's size, or ${small} small ones (8 x 12 x 4.5 m) in two tiers`);
  say(`  a line: ${big * HALLS} F-22s, one for ${f(ATOWN / big / HALLS)} homes, or ${small * HALLS} small craft, one for ${f(ATOWN / small / HALLS, 1)} homes. The ${f(ATOWN / 2)} hangars it replaces have room for two or three F-22s a home`);
  const rows = Math.ceil((ATOWN / HALLS / 2 - fore) / full); say(`  a small craft for every home: ${rows} rows of berths beside the locks' row, ${f(deep + lane + rows * 12 + Math.ceil((rows - 1) / 2) * 12)} m wide`);
  say(`  under a plain cross path (${BLOCK - 4 * 55} m) the nearest pods stand ${f(55 - 48.8, 1)} m back on each side (D home_pod.ron; the rows face each other half turned): ${f(BLOCK - 4 * 55 + 2 * (55 - 48.8), 1)} m free for the lane`);
  const way = BLOCK * TOWNS / 2; say(`  the farthest home is ${f(way)} m from its line, the middling one ${f(way / 2)}: ${f(way / 1.33 / 60, 1)} and ${f(way / 2 / 1.33 / 60, 1)} minutes on foot, ${f(way / (25 / 3.6) / 60, 1)} by a tug at 25 km/h`); }

head('HOW MANY AN HOUR, a ring');
{ const n = HALLS * TOWNS, day = HOMES / 24, HEAD = 10; say(`  every home out and back once a day: ${f(day)} each way in a middling hour, ${f(3 * day)} in a busy one (three times, P 3.22.16)`);
  say(`  ${n} arms and locks at 6 an hour each way: ${f(n * 6)}; the busy hour wants ${f(3 * day / n, 1)} each`);
  say(`  8 decks, one craft a turn each: ${f(8 * 3600 / TURN)}. Carriages from the still hoop, one every ${HEAD} s (J): ${3600 / HEAD}, enough for a busy hour if a home flies every ${f(3 * day / (3600 / HEAD), 1)} days`);
  say(`  100 craft home before a jump: ${n * 2} arms take them in one turn, ${f(TURN)} s; 16 decks in ${f(Math.ceil(100 / 16) * TURN / 60)} minutes`); }

head('THE CARRIAGE');
{ const m = 2 * CRAFT.t, r = FLOOR + HOOP.outer, v = at(r), a = 0.3 * g; say(`  ${m} t with its craft (J: it weighs as much as the craft): ${f(ke(m, v) / 3.6e6)} kWh to the rim's speed, half of it back when it brakes empty; ${f(m * 1000 * a * v / 1e6, 1)} MW at the end; it pulls out on its rail with ${f(m * 1000 * v * v / r / 1000)} kN`);
  const I = (5.6 + 7.3 + 11.5) * 1e9 * 2348 ** 2 + 42e9 * 2377 ** 2 / 2, one = CRAFT.t * 1000 * v * r / I, more = HOMES * 0.1; say(`  every craft it speeds up pushes the still parts back: ${f(more)} more of 20 t for one ring than for the other would turn them once in ${f(2 * PI / (one * more) / 3600)} hours`); }

head('WHAT THE STILL HOOP CARRIES');
{ const round = 2 * PI * (FLOOR + HOOP.outer), day = 2 * PI / 86400, big = 50000; say(`  ${f(round / 1000, 2)} km round. With a track 15 m wide at each edge (J) the middle ${HOOP.wide - 30} m takes ${f(2 * Math.floor(round / 15.5))} small craft in two rows, or ${f(Math.floor(round / 450))} ships 400 m long lying round it, at most 60 m wide`);
  say(`  a ship of ${f(big)} t pulls with ${f(big * 1000 * day * day * 2348 / 1000, 1)} kN while the mothership turns once a day, ${f(big * 1e-4 * g)} at 0.0001 g. The magnets have ${f(1807 - 666)} kN a metre to spare`); }

head('A CRASH');
{ for (const [t, v, n] of [[CRAFT.t, V, 'too fast on the deck'], [CRAFT.t, RIM, 'not matched at all'], [CRAFT.t, 2 * RIM, 'matched to the other ring']]) say(`  ${n}, ${t} t at ${f(v)} m/s: ${f(ke(t, v) / 1e6)} MJ, ${f(ke(t, v) / TNT * 1000)} kg of TNT`);
  const push = CRAFT.t * 1000 * (2 * RIM) ** 2 / 2 / CRAFT.long, punch = PI * 3 * WALL * 355e6 * 0.577; say(`  the worst of them, crushed along its own length, pushes with ${f(push / 1e6)} MN, three times that at its peak (J); to punch a plug 3 m across out of the hull takes ${f(punch / 1e6)}`);
  const m = 2000, H = 6.2e6 * m, imp = 2 * Math.sqrt(2 * m * H) / (4 * PI * 100); for (const [n, kg, mm] of [['the hull', WALL * 7850, WALL * 1000], ['a tunnel\'s ceiling of 750 kg a square metre', 750, 750 / 7.85]]) { const v = imp / kg; say(`  2 t of propellant going up 10 m away (J: 6.2 MJ a kg) throws ${n} at ${f(v, 1)} m/s: ${f(0.5 * kg * v * v / 1000)} kJ a square metre, and it springs back from ${f((355e6 ** 2) / 2 / 200e9 * mm / 1e6)}`); }
  say(`  a tunnel 40 x 13 m open to space, torn open to the ring: the air is as thin as on a 3,000 m mountain after ${f(Math.log(101.3 / 70) * AIR_M3 / (119 * 520) / 3600, 1)} hours`);
  const q = 101325 + 4270 * g, M = q * 1600 / 8, deep = 3; say(`  that tunnel's ceiling, 40 m between walls, carries ${f(q / 1000)} kPa: chords of ${f(M / deep / 355e6 * 1000)} mm on beams ${deep} m deep; it cuts all ${HALLS} halls, the tram round the ring and every main at ${TOWNS} places`); }

head('THE WORST DAY');
const V_LOCK = LOCK.along * LOCK.round * LOCK.high, airT = V_LOCK * 1.225 / 1000, empty = (A) => V_LOCK / (119 * A) * Math.log(100);
say(`  a lock let out to space through a valve of 2 m2: ${f(airT, 1)} t of air gone, 1% left after ${f(empty(2))} s; the spare 1% of a ring's air pays for ${f(AIR_M3 * 1.225 / 1000 * 0.01 / airT)} of them`);
{ const area = LOCK.clear * LOCK.round, t = area * 0.6; say(`  its hatch: ${f(area)} m2, ${f(area * 101325 / g / 1000)} t of push from the air; about ${f(t)} t itself (J), lifted ${f(LOCK.clear / 4, 1)} m by falling weights: ${f(t * 1000 * g * LOCK.clear / 4 / 3.6e6, 1)} kWh`); }
{ const fall = 8, t = Math.sqrt(2 * fall / weight(HULL)); say(`  let go in the lock it is ${fall} m down after ${f(t, 2)} s and ${f(w * weight(HULL) * t ** 3 / 3, 2)} m behind; ${f((LOCK.round - CRAFT.long) / 2, 2)} m are free at each end`); }
for (const t of [10, 30, 60, 3600]) say(`  ${t} s after letting go: ${f((Math.hypot(HULL, RIM * t) - HULL) / 1000, 1)} km from the hull`);
say(`  in the everyday cup the leaves stand up to 15.7 km from the middle: there after ${f(Math.sqrt(15700 ** 2 - HULL ** 2) / RIM)} s. To stop first costs ${f(100 * share(RIM), 1)}% of the weight in storable propellant, to stop and come back ${f(100 * share(2 * RIM), 1)}%`);
{ const boats = PEOPLE / 100, n = HALLS * TOWNS, own = (locks) => f(PEOPLE / 4 / locks / 7.5, 1); say(`  EVERYONE OUT, ${f(PEOPLE)} a ring. In the homes' craft alone, 4 seats, ${n} locks at 7.5 an hour: ${own(n)} hours; today's halls with 4 to 10 locks: ${own(144)} to ${own(360)}`);
  say(`  boats of 100: ${f(boats)} a ring, ${f(boats / TOWNS)} a line, one every ${f(LONG / (boats / TOWNS))} m; at 25 t each (J) ${f(boats * 25)} t`);
  const walk = BLOCK * TOWNS / 2 / 0.8 / 60; say(`  alarm 5 min, stairs 2, the farthest slow walker ${f(walk)}, boarding 100 through one hatch at 3 s each 5: ${f(5 + 2 + walk + 5)} minutes, then one turn, ${f(TURN)} s`);
  say(`  let go where the ship's still lamp stands, all of them fly the same way: a flock ${f(RIM * TURN / 1000, 1)} km long, ${f(RIM * 3.6)} km out after an hour. Let go anywhere, a circle ${f(2 * RIM * 3.6)} km across`); }
{ const E = 1.41e12; say(`  a ring holds 1.41 TWh. The worst drag the family study found, 4.7 GW, takes ${f(E / 4.7e9 / 24, 1)} days to stop it, ${f(0.75 * E / 4.7e9 / 24, 1)} to half speed and a quarter of the weight; an hour of it slows it by ${f(50 * 4.7e9 / E, 2)}%`);
  say(`  all of one town's craft gone, 20 t each: the ring's middle moves ${f(ATOWN * CRAFT.t * HULL / (RING_MT * 1e6) * 100)} cm. Opposite lines launching alike: nothing`); }
{ const dv = 50, back = TURN * RIM, t = back / dv; say(`  A TUG let go one turn after a dead craft, from the same line, flies ${f(back / 1000, 1)} km behind it at the same speed; ${dv} m/s more and it is there in ${f(t / 60, 1)} minutes, ${f((TURN + t) * RIM / 1000)} km out`);
  const ve = 320 * g, end = 30 + CRAFT.t, stop = end * (Math.exp(RIM / ve) - 1), chase = 30 * (Math.exp(2 * dv / ve) - 1); say(`  a 30 t tug (J) burns about ${f(chase, 1)} t to catch it, ${f(stop, 1)} to stop the two of them and as much again to bring them back as fast as they left: ${f(chase + 2 * stop, 1)}`); }
