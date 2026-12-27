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
row(TOWNS, 35, 'one of those a town');
{ const cut = HALLS * LOCK.clear / LONG; say(`  along one line ${f(100 * cut)}% of the hoops are cut, so the steel between two openings carries ${f(1 / (1 - cut), 2)} times its share`); }
say(`  a hatch 1.2 m wide for people: ${f(collar(1.2))} t. Between two of the narrow roof's girders there are ${f(27.5 - 1.6, 1)} m; the lock with its walls takes ${f(LOCK.round + 1.2, 1)}`);

head('THE WAY FROM A HOME');
{ const way = BLOCK * TOWNS / 2, HEAD = 10, busy = 3 * HOMES / 24;
  say(`  under a plain cross path (${BLOCK - 4 * 55} m) the nearest pods stand ${f(55 - 48.8, 1)} m back on each side (D home_pod.ron; the rows face each other half turned): ${f(BLOCK - 4 * 55 + 2 * (55 - 48.8), 1)} m free`);
  say(`  the farthest home is ${f(way)} m from its town's line, the middling one ${f(way / 2)}: ${f(way / 1.33 / 60, 1)} and ${f(way / 2 / 1.33 / 60, 1)} minutes on foot, ${f(way / (25 / 3.6) / 60, 1)} by a mover at 25 km/h`);
  say(`  every home out and back once a day: ${f(HOMES / 24)} craft each way an hour in a ring, ${f(busy)} in a busy one (three times, P 3.22.16). Carriages from the still hoop, one every ${HEAD} s (J): ${3600 / HEAD}, enough if a home flies every ${f(busy / (3600 / HEAD), 1)} days`); }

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
{ const boats = PEOPLE / 100; say(`  EVERYONE OUT, ${f(PEOPLE)} a ring. In the homes' craft, 4 seats, ${2 * HALLS * TOWNS} doors in a hurry: ${f(PEOPLE / 4 / (2 * HALLS * TOWNS) * 117 / 60)} minutes`);
  say(`  boats of 100: ${f(boats)} a ring, ${f(boats / TOWNS)} a line, one every ${f(LONG / (boats / TOWNS))} m; at 25 t each (J) ${f(boats * 25)} t`);
  const walk = BLOCK * TOWNS / 2 / 0.8 / 60; say(`  alarm 5 min, stairs 2, the farthest slow walker ${f(walk)}, boarding 100 through one hatch at 3 s each 5: ${f(5 + 2 + walk + 5)} minutes, then one turn, ${f(TURN)} s`);
  say(`  let go where the ship's still lamp stands, all of them fly the same way: a flock ${f(RIM * TURN / 1000, 1)} km long, ${f(RIM * 3.6)} km out after an hour. Let go anywhere, a circle ${f(2 * RIM * 3.6)} km across`); }
{ const E = 1.41e12; say(`  a ring holds 1.41 TWh. The worst drag the family study found, 4.7 GW, takes ${f(E / 4.7e9 / 24, 1)} days to stop it, ${f(0.75 * E / 4.7e9 / 24, 1)} to half speed and a quarter of the weight; an hour of it slows it by ${f(50 * 4.7e9 / E, 2)}%`);
  say(`  all of one town's craft gone, 20 t each: the ring's middle moves ${f(ATOWN * CRAFT.t * HULL / (RING_MT * 1e6) * 100)} cm. Opposite lines launching alike: nothing`); }
{ const dv = 50, back = TURN * RIM, t = back / dv; say(`  A TUG let go one turn after a dead craft, from the same line, flies ${f(back / 1000, 1)} km behind it at the same speed; ${dv} m/s more and it is there in ${f(t / 60, 1)} minutes, ${f((TURN + t) * RIM / 1000)} km out`);
  const ve = 320 * g, end = 30 + CRAFT.t, stop = end * (Math.exp(RIM / ve) - 1), chase = 30 * (Math.exp(2 * dv / ve) - 1); say(`  a 30 t tug (J) burns about ${f(chase, 1)} t to catch it, ${f(stop, 1)} to stop the two of them and as much again to bring them back as fast as they left: ${f(chase + 2 * stop, 1)}`); }

// ---- Everything outside flies straight at an even speed, so two craft are two straight lines in time ----
const TOUCH = 150, FAR = 100, CRAFT_R = CRAFT.long / 2, dirOf = (a, spin) => [-Math.sin(a) * spin, Math.cos(a) * spin];
// lengthwise 0 is the ring's end at the gap, plus into our ring. `spin` 1 is our ring's way, -1 the other's
const deckIn = { p: [DECK, 0, TOUCH], v: [0, vd, V] };   // touches at time 0; before that it comes in, after that it is a craft that missed
const letGo = (a, spin, x, r = HULL) => { const d = dirOf(a, spin), s = at(r); return { p: [r * Math.cos(a), r * Math.sin(a), x], v: [s * d[0], s * d[1], 0] }; };
// the least distance between A and B from time `from` to `to`; B is where it says at time `td`
const least = (A, B, td, from, to) => { if (from >= to) return Infinity; const q = [0, 1, 2].map((i) => A.p[i] - B.p[i] + B.v[i] * td), u = [0, 1, 2].map((i) => A.v[i] - B.v[i]), uu = u.reduce((s, c) => s + c * c, 0), t = Math.min(to, Math.max(from, uu ? -(q[0] * u[0] + q[1] * u[1] + q[2] * u[2]) / uu : from)); return Math.hypot(...[0, 1, 2].map((i) => q[i] + u[i] * t)); };
const near = (A, B, td, from, to) => least(A, B, td, Math.max(from, td), to);
// one door `side` metres along the turn from the deck's middle, `x` in from the ring's end, let go at any moment: nearest to a craft coming in, and to one that missed
const door = (side, x, r = HULL) => { let coming = Infinity, past = Infinity; for (let td = -FAR; td <= FAR; td += 0.05) { const B = letGo(w * td + side / HULL, 1, x, r); coming = Math.min(coming, near(deckIn, B, td, -FAR, 0)); past = Math.min(past, near(deckIn, B, td, 0, FAR)); } return [coming, past]; };

head('THE FALL');
{ const lag = (t) => HULL * (w * t - Math.atan(w * t)), fallen = (t) => Math.hypot(HULL, RIM * t) - HULL; say(`  behind the hull by ${[1.6, 2, 3, 4, 5, 10].map((t) => `${f(lag(t), t < 5 ? 1 : 0)} m after ${t} s (${f(fallen(t), t < 3 ? 1 : 0)} fallen)`).join(', ')}`);
  let t = 0; while (lag(t) / HULL < 2 * PI / TOWNS) t += 0.01; say(`  the next town is over it after ${f(t)} s, ${f(fallen(t) / 1000, 1)} km away`); }

head('IN AT THE MIDDLE, OUT AT THE SIDES');
for (const side of [130, 912]) for (const s of [-side, side]) say(`  doors ${side} m ${s < 0 ? 'behind the deck' : 'ahead of it'} as the ring turns: ${[43, 117, 191, 265, 413, 1000].map((x) => { const [a, b] = door(s, x); return `${x} m in from the end ${f(a)} and ${f(b)}`; }).join('; ')} m from a craft coming in and from one that missed`);
const all = (side) => { let m = [Infinity, Infinity]; for (let k = 2; k < HALLS; k++) for (let t = 0; t < TOWNS; t++) m = door(side + t * 2 * PI * HULL / TOWNS, 43 + k * PAIR).map((d, i) => Math.min(d, m[i])); return m; };
for (const side of [130, 912]) for (const s of [-side, side]) { const [a, b] = all(s); say(`  every town's doors ${side} m ${s < 0 ? 'behind' : 'ahead'}, from the third street in: never nearer than ${f(a)} and ${f(b)} m`); }
for (const s of [-30, 30]) { let a = Infinity, b = Infinity; for (let x = 550; x < 2480; x += 74) { const d = door(s, x, DECK); a = Math.min(a, d[0]); b = Math.min(b, d[1]); } say(`  over the deck's own edge, 30 m ${s < 0 ? 'behind' : 'ahead of'} the lane, from 400 m past the touch: ${f(a)} and ${f(b)} m`); }

head('THE OTHER RING\'S CRAFT');
{ const other = (deg, s) => { const a = deg * PI / 180, d = dirOf(a, -1); return { p: [DECK * Math.cos(a), DECK * Math.sin(a), -GAP - TOUCH], v: [vd * d[0], vd * d[1], -V], s }; };
  for (const s of [0, 0.5, 1.25]) { let m = Infinity, w0 = 0; for (let deg = -180; deg < 180; deg += 0.1) { const B = other(deg), d = least(deckIn, B, s, -FAR, 0); if (d < m) { m = d; w0 = deg; } } say(`  two craft, one for each ring, that touch ${s} s apart: at the worst place (${f(Math.abs(w0))} degrees between them) they pass at ${f(m)} m`); }
  let barred = 0, own = 0; const N = 20000; let seed = 1; const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;   // war: every deck takes a craft every 2.5 s
  for (let i = 0; i < N; i++) { const B = letGo(rnd() * 2 * PI, -1, -GAP - 43 - Math.floor(rnd() * HALLS) * PAIR); let hit = false; for (let n = 0; n < 40 && !hit; n++) for (let k = 0; k < TOWNS && !hit; k++) { const T = 2.5 * n, a = w * T + k * 2 * PI / TOWNS, d = dirOf(a, 1), A = { p: [DECK * Math.cos(a) - vd * T * d[0], DECK * Math.sin(a) - vd * T * d[1], TOUCH - V * T], v: [vd * d[0], vd * d[1], V] }; if (near(A, B, 0, 0, T) < 100) hit = true; } if (hit) barred++; }
  say(`  letting go from the other ring while all 8 decks take a craft every 2.5 s: ${f(100 * barred / N, 1)}% of the moments would bring it within 100 m of one, so a computer must hold the door for a second`); }

head('SPOTS, by the Orchestrator\'s cross-section: 8 rows of 22 m, 4 spots of 14.8 and a lane in each 74 m, two floors');
const STREET = ATOWN / HALLS;
{ say(`  homes in a town's street: ${f(STREET, 1)}; 64 spots leave ${f(64 - STREET, 1)} for guests, ${f((64 - STREET) * HALLS)} a town`);
  const wide = 8 * 22 + 84; say(`  the line is ${wide} m wide, ${f(100 * wide / (BLOCK * TOWNS))}% of the town. But of each 74 m only ${HALL_LONG} are hall: the other 19 hold the pods, lifts and refuges of the homes above, ${f(wide / 55 * 2 * HALLS)} homes a town`);
  const free = HALL_LONG - 7.3, spots = Math.floor((free - 14.8) / 14.8); say(`  with those left alone, and the hall's road: ${spots} spots and the lane in ${f(free, 1)} m, ${spots * 8 * 2} a street. 64 then need ${64 / spots / 2} rows, a line ${64 / spots / 2 * 22 + 84} m wide, ${f(100 * (64 / spots / 2 * 22 + 84) / (BLOCK * TOWNS))}% of the town`);
  say(`  two floors in 13 m: ${f(13 - 2 * CRAFT.high, 1)} m left for a floor that carries craft, two movers and the air above them`);
  say(`  another storey all round the ring: ${f(2 * PI * FLOOR * LONG * 0.2 / 1e6, 1)} million t of floor alone (0.2 t a square metre, the ring frame study), ${f(100 * 2 * PI * FLOOR * LONG * 0.2 / 1e6 / RING_MT, 1)}% of a ring`); }

head('THE LOCKS, for the hangars hold air and the deck does not');
const vent = empty(10), DOOR = 15, inS = 4 * DOOR + 22 + 20 + 2 * vent, outS = 4 * DOOR + 20 + 3 + 2 * vent, TWO = 2 * HALLS;
say(`  in a hurry, the air thrown away through 10 m2 of valves in ${f(vent)} s, each door in ${DOOR} (J): a craft in every ${f(inS)} s, out every ${f(outS)}. With pumps 10 minutes (P 3.22.16)`);
say(`  ${TWO} doors a town, two for each street: ${f(TWO * 3600 / outS)} craft an hour, all ${f(ATOWN)} in ${f(ATOWN / (TWO * 3600 / outS) * 60)} minutes and ${f(ATOWN * airT)} t of air; all 8 towns ${f(100 * HOMES * airT / (AIR_M3 * 1.225 / 1000), 1)}% of the ring's air. With pumps ${f(ATOWN / TWO / 6, 1)} hours`);
say(`  ${TWO} lifts take in ${f(TWO * 60 / inS)} a minute`);
say(`  pumping at that pace: ${f(125 * TWO * 3600 / outS / 1000)} MW a town, where a ring's 34 reactors make 1,020`);
{ const busy = 3 * HOMES / 24 / TOWNS; say(`  an ordinary day's busy hour: ${f(busy)} craft each way a town: ${f(busy / 6)} lifts and ${f(busy / 6)} doors with pumps, and ${f(busy / 60, 1)} landings a minute`); }

head('THE DECK IN A WAR');
{ const lane = 5, exit = 120, vx = 10, br = 0.4 * gd, t1 = (V - vx) / br, s1 = (V * V - vx * vx) / 2 / br; say(`  one lane of 40 m, a craft every ${lane} s: the next is ${f(Math.hypot(V * lane, low(lane)))} m behind. On wheels it is down to ${vx} m/s after ${f(s1)} m and ${f(t1, 1)} s, and turns off ${exit} m on after ${f(t1 + (exit - s1) / vx, 1)}; the next needs ${f(V * V / 2 / br)} m to stop`);
  say(`  two lanes on 40 m: ${f((20 - CRAFT.wide) / 2, 1)} m either way, ${f((20 - CRAFT.wide) / 2 / vd, 3)} s. Two lanes on 80 m: ${f(sideways, 1)} m and ${f(sideways / vd, 3)} s each`);
  const rate = 2 * 60 / lane, end = 200, long = LONG - TOUCH + 10 - end, pits = 2 * Math.floor((long - 400) / 14.8); say(`  two lanes: ${rate} a minute a town, ${rate * TOWNS * 2} on the ship; all ${f(ATOWN)} of a town's craft in ${f(ATOWN / rate)} minutes. Of these every one would need a lift for ${f(inS)} s: ${f(rate * inS / 60)} lifts`);
  say(`  a deck 80 m wide and ${f(long)} m long: past the first 400 m two lanes of 17 m and a row of spots on each side, ${pits} spots. At ${rate} a minute each may stand ${f(pits / rate, 1)} minutes. It weighs ${f(80 * long * 0.4)} t at 0.4 t a square metre (J), all eight ${f(100 * 8 * 80 * long * 0.4 / 1e6 / RING_MT, 1)}% of a ring`);
  say(`  the ${pits} standing there roll over the edge: all gone in one turn of the ring, ${f(TURN)} s, if each spot lets one go`);
  say(`  a hurt pilot: ${f((LONG / 2 - TOUCH - 100) / (40 / 3.6) + 228 / (25 / 3.6) + 60)} s to the town centre by cab, one minute of it the lift (J)`); }

head('THE OPENINGS, two lifts in the middle and two doors at the sides for each street');
{ const m = WALL * STEEL, two = LOCK.clear * (6 + 3 * LOCK.clear) * m, street = two + 2 * collar(LOCK.clear); say(`  a second opening right behind the first, 6 m on round the ring, stands on the same hoops: the two take ${f(two)} t, not ${f(2 * collar(LOCK.clear))}`);
  say(`  a street ${f(street)} t, a ring ${f(street * HALLS * TOWNS / 1e6, 1)} million t, ${f(100 * street * HALLS * TOWNS / 1e6 / RING_MT, 1)}% of its weight; one lift and one door a street ${f(200 * collar(LOCK.clear) * HALLS * TOWNS / 1e6 / RING_MT, 1)}%`); }

head('A CATAPULT');
for (const v of [27, 40]) { const t = (TOUCH + CLEAR - CRAFT_R) / v; say(`  lengthwise at ${v} m/s: ${f(Math.hypot(RIM, v))} m/s in all instead of ${f(RIM)}; it leaves room for docks ${f(DROP - 6 + low(t) - CRAFT.high - 10)} m deep on the hoop`); }
{ const v = RIM + 50; say(`  the way the ring turns, 50 m/s more: ${f(v)} m/s, ${f(2500 / 2 / (2 * g))} m of track at 2 g, ${f(v * v / HULL / g, 1)} g downward at its end`); }

head('THE DECK IS BLOCKED AT THE LAST MOMENT');
{ const lip = 10, UNDERSIDE = 3, need = UNDERSIDE + CRAFT.high + 1, aim = 12, T = 4, a = 4 * aim / T / T, tl = (lip + CRAFT_R) / V;   // J: it touches 10 m past the edge, the deck is 3 m deep
  say(`  the craft flies to pass ${aim} m under the deck, and only in the last ${T} s pushes itself up onto it: ${f(a / g, 2)} g, ${f(a * T)} m/s, ${f(100 * share(a * T), 1)}% of its weight. Doing nothing, it passes with ${f(aim - UNDERSIDE - CRAFT.high, 1)} m between them and falls away`);
  const plan = (t) => { const s = T + t; return s <= 0 ? [aim, 0] : s < T / 2 ? [aim - a * s * s / 2, -a * s] : [a * t * t / 2, a * t]; };   // t before the touch, below 0: metres under where it should be, and how fast that changes
  for (const push of [0.3, 0.5, 1]) { let last = NaN; for (let s = -T; s < 0; s += 0.01) { const [d, v] = plan(s); let ok = true; for (let t = Math.max(s, -tl); t < 6; t += 0.02) { const y = gd * t * t / 2 + d + v * (t - s) + push * g * (t - s) ** 2 / 2; if (y < need) { ok = false; break; } } if (ok) last = s; else break; } say(`  pushing away with ${push} g it can still pass under if it starts ${f(-last, 1)} s before the touch`); }
  say(`  its nose is at the deck's edge ${f(tl, 1)} s before the touch. Later than that it lands: on the cable it stops ${f(V * V / 2 / (2 * g) + lip)} m from the edge`);
  for (const b of [0.5, 0.2]) say(`  then it stops itself at ${b} g: ${f(vd / b / g)} s, ${f(vd * vd / 2 / b / g / 1000, 1)} km out, ${f(100 * share(vd), 1)}% of its weight, and docks at the still hoop; to try the deck again costs ${f(100 * share(2 * vd), 1)}%`); }

head('WINDOWS');
{ const room = 100 * 6 * 4, pane = 2 * 3; say(`  a viewing room 100 x 6 x 4 m that loses one pane of ${pane} m2 has no air to breathe after ${f(room * Math.log(101.3 / 37.6) / (119 * pane), 1)} s; ten rooms of 10 m, one of them after ${f(room / 10 * Math.log(101.3 / 37.6) / (119 * pane), 1)}`);
  say(`  under the hull and over the craft there are ${f(DROP - CRAFT.high, 1)} m: a room 5 m high fits there with ${f(DROP - CRAFT.high - 5, 1)} m to spare`); }

head('ROOM FOR GUESTS, AND A SAFE HAVEN');
// S the study of 2026-12-23, how many people the ship can hold: 1.22 million in the hangars at 45 m2 each, 550,000 fed for 30 days, 19 t of carbon dioxide a day a ring taken out by the backup scrubbers, 112 MW for 33 times that
{ const long = LONG - TOUCH + 10 - 200, park = long - 400, strip = 2 * 22 + 17, row = 2 * Math.floor(park / 14.8), n = 4, slot = 40, spots = row * (1 + n), t = strip * park * 0.4, SHIP = 2 * TOWNS;
  say(`  one more strip, a taxi lane with a row on each side: ${strip} m wide, ${row} spots, ${f(t)} t; one at every town ${f(100 * t * TOWNS / 1e6 / RING_MT, 3)}% of a ring. The doors stand 912 m from the deck's middle, so there is room for ${f(2 * Math.floor((912 - 40 - slot - 150) / strip))} strips a town (150 m kept free at the doors, J)`);
  { const need = 3 + CRAFT.high, t0 = Math.sqrt(2 * need / gd), roll = 3; say(`  the strips stand ${slot} m off the middle deck, so its own craft can still roll over the edge: one that leaves at ${roll} m/s is ${f(need, 1)} m down, clear under a deck 3 m deep, after ${f(t0, 1)} s and ${f(roll * t0, 1)} m; ${CRAFT.long} m long, it keeps ${f(slot - CRAFT.long - roll * t0)} m`); must(slot - CRAFT.long - roll * t0 > 10, 'the slot is too narrow'); }
  say(`  ${n} strips: ${80 + n * strip + 2 * slot} m wide in all, its two gaps counted, ${f(spots)} spots a town, ${f(row * n)} of them for guests; ${f(row * n * SHIP)} guests' spots on the ship, ${f(100 * n * t * TOWNS / 1e6 / RING_MT, 2)}% of a ring; all full after ${f(row * n * SHIP / 384)} minutes at 384 landings a minute, ${f(row * n * SHIP * 4)} people at 4 a craft`);
  const seats = 40, trip = 8, people = 24 * 4, perMin = people / seats; say(`  people off the deck: ${people} a minute a town, ${f(perMin, 1)} buses of ${seats} seats a minute, ${f(perMin * trip)} buses with a round of ${trip} minutes (J), ${f(perMin * 10)} of ${2 * HALLS} lifts with pumps`);
  const at5 = 5000, ships = 32, disc = 16, car = 360 * 100 * 2; say(`  big ships: ${ships} at the hoop and ${disc} in the disc, ${f(at5)} people each (J): ${f((ships + disc) * at5)} at once. Carriages of 100 seats every 10 s for each ring: ${f(car)} an hour, ${f((ships + disc) * at5 / car, 1)} hours; ${f(360 / TOWNS / 6, 1)} lifts a town with pumps`);
  const home = 1.22e6 * 45 / (2 * HOMES), left = home - 14.8 * 22; say(`  a home's half of its hangar with the streets it stands on: ${f(home)} m2; its own ship takes ${f(14.8 * 22)}, so ${f(left / 45 * 2 * HOMES)} people still fit`);
  const G = 500000, dry = 2100 / 3500, food = G * 365 * dry / 1000; say(`  ${f(G)} guests eat ${f(G * dry / 1000)} t of dry food a day (2,100 kcal at 3,500 a kg, J); a year ${f(food)} t, ${f(100 * food / 1e6 / 2 / RING_MT, 3)}% of the two rings, in ${f(food / 0.6 * 2 / (55 * 55 * 13))} hangars of 55 x 55 x 13 m (0.6 t a cubic metre, as much again for the ways between, J)`);
  const co2 = G / 2 * 0.92 / 1000, ppm = AIR_M3 * 1e-6 * 1.83 / 1000; say(`  they breathe out ${f(co2)} t of carbon dioxide a day a ring, ${f(co2 / 19)} times what the backup scrubbers take; without more of them NASA's limit of 3,300 ppm comes after ${f((3300 - 400) / ((co2 - 19) / ppm))} days. Scrubbers for all of it: ${f(112 / 33 / 19 * co2)} MW a ring`);
  say(`  boats for them: ${f(G / 2 / 100)} more a ring, ${f(G / 200 / TOWNS)} a town, ${f(G / 200 * 25)} t; for ${f(G / 200 / TOWNS)} in two rows one every ${f(2 * long / (G / 200 / TOWNS), 1)} m`); }
