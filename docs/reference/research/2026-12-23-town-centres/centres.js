// centres.js: the eight town centres of a ring, and the two levels of a full-size one, in metres, with every sum README.md quotes.
// Run: node centres.js. It ends with an error when anything overlaps or stands outside its place. sheets.js draws it.
//
// x runs along the ship toward the stern, from the fore edge of the town hall's pair. z runs round the ring from Main
// Street's edge. Up is 0 at the street; the level below has its floor at -18 (home-grid.md section 7).
const f = (v, d = 0) => v.toLocaleString('en-US', { maximumFractionDigits: d, minimumFractionDigits: d }), g = 9.80665, rad = Math.PI / 180;
const box = (level, id, name, x0, x1, z0, z1, h0 = 0, h1 = 3, more = {}) => ({ level, id, name, x0, x1, z0, z1, h0, h1, ...more });

// ---- the grid (data/ship/gen_rules.ron and the steel ship): plots 34 x 55 m, streets 6 m, cross paths 8 m, four plots between
// (64 cross paths since 2026-12-23, so eight centres stand evenly; the ring was 2,286 m in radius with 63 until then)
const R = 2322.4, HULL = 2342.4, LONG = 2670, CELL = 55, PATH = 8, PATHS = 64, BLOCK = 4 * CELL + PATH, ROUND = PATHS * BLOCK;
const HALL = { x0: 43.5, x1: 98.5 }, HALL20 = { x0: 117.5, x1: 172.5 }, ROAD = 7.3, LINE = 14, WALL = 0.3;       // the hangar halls under Street 19 and Street 20
const STRIP = { x0: HALL.x1, x1: HALL20.x0 };                                                                    // the works strip under the mall
const barracks = { dx: 113.5 };                                                                                  // where barracks.js's x 0 stands (../2026-12-23-how-many-people)

// ---- what stands on the street: the first plots stand today (data/ship/shared_places.ron); `plan` is drawn, not built
const street = [
  box('street', 'town-hall', 'Town hall', 0, 34, 0, 48, 0, 3.4), box('street', 'square', 'The square', 34, 68, 0, 55, 0, 0),
  box('street', 'station-head', 'Down to the trams', 39.7, 43, 10, 21.8, 0, 3.25, { opening: true }),
  box('street', 'mall-shops', 'Shops', 74, 104, 0, 55, 0, 4), box('street', 'arcade', 'The mall', 104, 112, 0, 110, 0, 0), box('street', 'market', 'Market', 112, 136, 0, 55, 0, 4),
  box('street', 'yard', 'Service yard', 136, 142, 0, 110, 0, 0), box('street', 'barracks-head', 'Down to the barracks', 136.1, 139.3, 29.6, 42.9, 0, 3.25, { opening: true, plan: true }),
  box('street', 'goods-lift', 'Goods lift', 113, 117, 60, 67, 0, 3.25, { opening: true, plan: true }), box('street', 'ramp-square', 'Ramp', 36, 62, 55.6, 57.6, 0, 0, { plan: true }), box('street', 'ramp-mall', 'Ramp', 104.2, 106.2, 55.5, 81, 0, 0, { plan: true }),
  box('street', 'ring-hall', "The ring's hall", 34, 66, 60, 108, 0, 8, { plan: true }), box('street', 'clinic', 'Clinic', 0, 32, 60, 92, 0, 3.4, { plan: true }), box('street', 'shops-2', 'More shops', 74, 104, 55, 110, 0, 9, { plan: true }), box('street', 'stores-2', 'Large shop', 112, 136, 55, 110, 0, 9, { plan: true }),
];
// ---- the level below: floor at -18, 13 m high
const CRAFT = { long: 18.9, wide: 13.6, high: 5.1 }, berths = [], below = [];                                     // the F-22's size, the plan's measure of a small craft (master plan 1.12)
below.push(box('below', 'station', 'Central station', 34.4, 43, 2, 23.5, 0, 4), box('below', 'platform', 'Platform', 24.5, 43.4, -1, 2, 0, 0));
// The cabs' stand (trips.js), in the empty strip under the town hall: they come in from the road along hall 18, which is its aft edge like every hall's.
// In by the gate at z 26, out by the one at z 100, both in the fire wall at x 24.5. A bay is a cab and 1.5 m beside it for a wheelchair.
const cabBays = [...Array(20).keys()].map((i) => 32.4 + i * 3.4).filter((z) => ![[40, 42], [76, 78]].some(([a, b]) => z < b + 0.3 && z + 3.4 > a - 0.3)).flatMap((z) => [25.6, 37.6].map((x) => ({ x, z, long: 4.6, wide: 1.6 }))), cabs = box('below', 'cabs', 'Cabs', 24.8, 43, 25, 107, 0, 0); below.push(cabs, box('below', 'road-18', 'Road', 24.5 - ROAD, 24.2, 0, 110, 0, 0));
below.push(box('below', 'round-line', 'Round tram', HALL.x0, HALL.x0 + LINE, 0, 110, 0, 0));
const X0 = HALL.x0 + LINE, LANE = [74, HALL.x1 - ROAD], walk = box('below', 'walk', 'Walk', HALL.x0, STRIP.x1, 0.5, 7.5, 0, 4); below.push(walk);   // the hall's road stays open beside the lane
// Craft never turn here: a flat mover carries each one sideways out of its berth, then straight along the lane into the lock.
for (let i = 0; i < 4; i++) { const b = box('below', `berth-${i + 1}`, `Berth ${i + 1}`, X0 + 0.5, LANE[0] - 0.5, 8.2 + i * 19.8, 8.2 + (i + 1) * 19.8, 0, 0); berths.push(b); below.push(b); }
const lock = box('below', 'lock', 'The lock', 72.6, LANE[1], 87.6, 110, 0, 12.6, { inside: [17.4, 21.2, 12], clear: [15.6, 21.2], leaf: 0.9 }); below.push(lock);   // the hatch's two leaves are hinged on the long sides and stand up against the walls
below.push(box('below', 'machines', 'Pumps and air', X0 + 0.5, 72.2, 87.8, 110, 0, 8), box('below', 'lane', 'Lane', LANE[0], LANE[1], 8, 87.6, 0, 0), box('below', 'road-19', 'Road', LANE[1], HALL.x1, 7.5, 110, 0, 0));
const ARM = { stages: 5, each: 5.2, lap: 0.8 }, reach = ARM.stages * ARM.each - (ARM.stages - 1) * ARM.lap, HOOP = 0.745, collar = (lock.clear[0] * (lock.clear[1] + 3 * lock.clear[0]) - lock.clear[0] * lock.clear[1]) * HOOP * 7.85;   // the hull's hoop steel in m (../2026-12-23-ring-frame); the strip it cuts is laid beside it, one and a half openings longer at each end (judgement)
below.push(box('below', 'arrivals', 'Arrivals', STRIP.x0 + WALL, STRIP.x1 - WALL, 7.5, 20, 0, 4), box('below', 'stop-2', 'Tram stop, planned', 99, 117, -1, 0.5, 0, 0));
const refuges = [20.4, 24.8, 32.2, 36.6].map((z, i) => box('below', `refuge-${i + 1}`, 'Refuge', 99.6, 111.6, z, z + 4.2, 0, 3)); below.push(...refuges);   // the gap leaves room for a column of the narrow roof
below.push(box('below', 'passage', 'Passage', 113, STRIP.x1 - WALL, 20, 41, 0, 0), box('below', 'stores', 'Stores', STRIP.x0 + WALL, STRIP.x1 - WALL, 41, 55, 0, 4));
below.push(box('below', 'goods', "The mall's goods yard", STRIP.x0 + WALL, STRIP.x1 - WALL, 55, 110, 0, 0));
// The doors in the fire walls, by the wall's x: [from, to]. The plan asks one every 40 m (home-grid.md 12.5).
const doors = { 24.5: [[4, 6], [26, 32], [40, 42], [76, 78], [100.6, 106.6]], 43.35: [[1, 7], [38, 40], [70, 72], [102, 104]], 98.5: [[0.5, 7.5], [44, 46], [84, 86]], 117.5: [[3, 5], [22.7, 24.3], [56, 58], [90, 92]], 172.5: [[22, 25], [58, 60], [94, 96]] };
below.push(box('below', 'barracks', 'The barracks', HALL20.x0, HALL20.x1 - ROAD, 0, 55, 0, 6.6), box('below', 'shelter', 'Shelter for 500', HALL20.x0, HALL20.x1 - ROAD, 55, 110, 0, 0), box('below', 'road-20', 'Road', HALL20.x1 - ROAD, HALL20.x1, 0, 110, 0, 0));

// ---- does it all fit? ----
const bad = [], over = (a, b) => Math.min(a.x1, b.x1) - Math.max(a.x0, b.x0) > 0.01 && Math.min(a.z1, b.z1) - Math.max(a.z0, b.z0) > 0.01;
for (const list of [street, below]) list.forEach((a, i) => list.slice(i + 1).forEach((b) => { if (!over(a, b)) return; const pair = [a.id, b.id].sort().join(' '); if (['square station-head', 'barracks-head yard', 'round-line walk', 'goods-lift stores-2', 'arcade ramp-mall'].includes(pair)) return; bad.push(`${a.name} (${a.id}) overlaps ${b.name} (${b.id})`); }));
if (LANE[1] - LANE[0] < CRAFT.wide + 3) bad.push('the lane is too narrow for a craft with 1.5 m each side');
for (const b of berths) if (b.x1 - b.x0 < CRAFT.wide + 1.2 || b.z1 - b.z0 < CRAFT.long + 0.8 || b.z1 > lock.z0 + 0.01) bad.push(`${b.name} is too small, or has no lane beside it`);
if (lock.clear[0] < CRAFT.wide + 2 || lock.clear[1] < CRAFT.long + 2 || lock.inside[0] < lock.clear[0] + 2 * lock.leaf || lock.x1 - lock.x0 < lock.inside[0] + 1.2 - 0.01 || lock.z1 - lock.z0 < lock.inside[1] + 1.2 - 0.01) bad.push('the lock is too small');
if (lock.inside[2] < lock.clear[0] / 2 + 1 || lock.inside[2] < CRAFT.high + 1 + ARM.each || reach < lock.inside[2] + (HULL - R - 18 + 0.35) + 8 || lock.h1 > 13) bad.push("the lock's leaves or its arm do not fit");
{ const yard = [[26, 28.4], [44, 46.4]], h = street.find((o) => o.id === 'barracks-head'); if (yard.some(([a, b]) => h.z0 < b + 1 && h.z1 > a - 1)) bad.push("the barracks' stair stands before a goods door of the market"); }
for (const [x, list] of Object.entries(doors)) for (let i = 0; i < list.length; i++) { const from = list[i][1], to = i + 1 < list.length ? list[i + 1][0] : 110; if (to - from > 40) bad.push(`the fire wall at ${x} has no door for ${f(to - from)} m`); }
for (const z of [3, 30.5, 58, 85.5]) for (const o of below) if (!['walk', 'goods', 'stop-2'].includes(o.id) && o.x0 < 108.8 && o.x1 > 107.2 && o.z0 < z + 0.8 && o.z1 > z - 0.8) bad.push(`a column of the narrow roof would stand in ${o.name}`);
{ const h = street.find((o) => o.id === 'barracks-head'); if (Math.abs(h.x0 - barracks.dx - 22.6) > 1e-6 || h.z0 !== 29.6 || h.z1 !== 42.9) bad.push("the barracks' shaft does not meet its opening above"); }
{ const gates = doors[24.5].filter(([a, b]) => b - a >= 3.66), side = cabBays.filter((b) => b.x < 30);
  if (gates.length < 2) bad.push('the cabs have no way in and out of their stand');
  if (cabBays.some((b) => b.z < cabs.z0 || b.z + 3.4 > cabs.z1) || 37.6 - 25.6 - 4.6 < 7) bad.push('the cabs do not fit in their stand');
  for (const [a, b] of doors[24.5]) if (side.some((c) => c.z < b && c.z + 3.4 > a)) bad.push(`a cab stands before the door at z ${a}`); }
{ const y = street.find((o) => o.id === 'yard'), h = street.find((o) => o.id === 'barracks-head'); if (y.x1 - h.x1 < 2.5) bad.push('no way past the lifts in the service yard'); }

// ---- 1. eight centres on a ring of 64 cross paths and 16 tram lines: two full size, opposite each other, and six small
const EVERY = 4, lines = PATHS / EVERY, gap = EVERY * BLOCK, CENTRES = 8, step = PATHS / CENTRES, apart = step * BLOCK, FULL = [0, PATHS / 2], PLOTS = { full: 8, small: 4 };
if (step % 1 || step % EVERY) bad.push('the centres do not all stand on a tram line, evenly spaced');
if (Math.abs(2 * Math.PI * R - ROUND) > 0.5) bad.push('the grid does not close round the ring');
// how long the trips take, and how many centres would shorten them: trips.js
// ---- balance: what moves the ring's balance point, and what water answers it
const HOMES = 16841, RING = 0.446e9, move = (t) => t * R / RING * 1000, two = 0;                       // t; mm; two equal weights opposite each other leave nothing
// ---- 2. arriving: matched with the rim, then caught
const w = Math.sqrt(g / R), T = 2 * Math.PI / w, vr = w * (HULL + 8), ar = w * w * (HULL + 8), below_ = (t) => Math.hypot(HULL + 8, vr * t) - (HULL + 8), inWindow = (d) => 2 * Math.sqrt(2 * d / ar), share = (isp, v) => 1 - Math.exp(-v / (isp * g)), ahead = (t) => Math.hypot(HULL + 8, vr * t) * Math.sin(w * t - Math.atan(w * t));
// ---- 4. windows
const deg = w / rad, earth = 2 * Math.asin(6378.137 / 42164) / rad, earthHours = (a) => a / 15;

module.exports = { R, HULL, ROUND, CELL, PATH, HALL, HALL20, STRIP, ROAD, LINE, X0, LANE, street, below, cabs, cabBays, berths, lock, refuges, doors, ARM, CRAFT, ahead, barracks, walk, CENTRES, apart, step, FULL, T, vr, ar, gapAt: below_, bad, f };
if (require.main === module) {
  const say = (t) => console.log(t);
  say(`THE GRID: ${f(ROUND)} m round, ${PATHS} cross paths, ${lines} tram lines ${gap} m apart`);
  say(`eight centres, ${f(apart)} m apart, on cross paths ${[...Array(CENTRES).keys()].map((i) => i * step).join(', ')}, each on a tram line; the full-size ones on ${FULL.join(' and ')}, half a turn apart; ${2 * PLOTS.full + (CENTRES - 2) * PLOTS.small} plots in all, ${(CENTRES - 2) * PLOTS.small} more than the 16 of one centre's plan`);
  const HALL_NOW = 16 * 14 + 13.5 * 9 + 10 * 13 + 8 * 7, prog = { 'town hall': 2000, "the ring's hall": 1500, clinic: 1850, library: 1260, 'sports hall': 1532, 'hearing room': 190, 'faith rooms': 250, 'food court': 1000, mall: 15600 }, sum = Object.values(prog).reduce((a, b) => a + b, 0), one = 2000 + 1500 + 925, other = 1260 + 1532 + 190 + 250 + 925 + HALL_NOW;   // the second centre's town hall is a copy of the one that stands (shared_places.ron: foyer, offices, chamber, meeting room)
  say(`one programme shared by both: ${f(sum)} m2 in all; rooms round the first square ${f(one)}, round the second ${f(other)}, on ${f(3 * 34 * 55)} m2 of plots each; half the mall and food court ${f(16600 / 2)} m2: ${f(54 * 55)} in the one storey that stands and ${f(2 * 54 * 55)} in two storeys behind it`);
  say(`\nBALANCE: a ring is ${f(RING / 1e6)} million t`);
  const craft = berths.length * 38, all = HOMES * 0.075, homes = HOMES * 20 / 2 * 2 / Math.PI;
  for (const [n, t] of [['a square crowded with 1,870 people', 1870 * 0.075], ['the visitors\' hangar full of craft at 38 t', craft], ["the barracks at 0.5 t a m2, and its 144 people", 2688 * 0.5 + 144 * 0.075], ['everyone on the ring in one square', all], [`the steel that leads the hull's hoops round one lock (below)`, collar], ['a whole centre 1 t a m2 heavier than the homes it replaces', 8 * 34 * 55 + 6 * 110 * 1], ['the same, with its twin opposite', (8 * 34 * 55 + 660) * two], ['every craft gone from the homes on one half of the ring (20 t each)', homes]]) say(`  ${n}: ${f(t)} t, moves the balance point ${f(move(t), move(t) < 10 ? 1 : 0)} mm; ${f(t / 2)} t of water moved across answers it`);
  say(`\nARRIVING: the ring turns once in ${f(T, 1)} s; where the arm waits, 8 m under the hull, it moves at ${f(vr, 1)} m/s and ${f(ar / g, 2)} g`);
  say(`  a coasting craft is ${[4, 3, 2, 1, 0.5].map((t) => `${f(below_(t), 1)} m below ${t} s before`).join(', ')}; it stays within half a metre of the top for ${f(inWindow(0.5), 2)} s, within a metre for ${f(inWindow(1), 2)} s`);
  say(`  too high by 1 m, it would touch at ${f(Math.sqrt(2 * ar), 1)} m/s, as if dropped from a metre; missed, it falls clear and is ${f(vr * T / 1000, 1)} km off after one turn`);
  say(`  matching costs ${f(vr)} m/s: ${f(100 * share(320, vr), 1)}% of the craft's weight in storable propellant (320 s), ${f(100 * share(450, vr), 1)}% in hydrogen and oxygen (450 s); holding itself under the lock costs ${f(ar, 1)} m/s more each second: 30 s is ${f(100 * share(320, 30 * ar), 1)}%`);
  say(`  not matched at all, 20 t at ${f(vr)} m/s carries ${f(0.5 * 20000 * vr * vr / 1e6)} MJ, ${f(0.5 * 20000 * vr * vr / 4.184e9 * 1000)} kg of TNT; leaving, the rim throws it off at that speed for nothing`);
  const v = lock.inside.reduce((a, b) => a * b, 1); say(`  the lock holds ${f(v)} m3, ${f(v * 1.225 / 1000, 1)} t of air, pumped into tanks and back; getting it out takes ${f(v * 101325 / 3.6e6)} kWh before losses; at 10 minutes for one out and one in it passes 6 an hour each way; ${berths.length} berths a centre, ${berths.length * 2} a ring, ${berths.length * 4} a ship`);
  say(`  before the catch it is ${[4, 3, 2, 1].map((t) => `${f(ahead(t), 1)} m ahead at ${t} s`).join(', ')}, and must pitch ${f(w / rad, 2)} degrees a second to stay level with the hull; the arm moves ${f(vr / 100, 1)} m in a hundredth of a second`);
  say(`  a miss, stopped and flown again, costs ${f(2 * vr)} m/s, ${f(100 * share(320, 2 * vr), 1)}%; matched to the other ring by mistake it meets this one at ${f(2 * vr)} m/s, ${f(0.5 * 20000 * 4 * vr * vr / 1e6)} MJ; 8 m too high it meets the hull at ${f(Math.sqrt(2 * ar * 8), 1)} m/s`);
  say(`  the arm: ${ARM.stages} stages of ${ARM.each} m reach ${f(reach, 1)} m; the hatch: two leaves ${f(lock.clear[0] / 2, 1)} m wide, each held shut by ${f(lock.clear[0] / 2 * lock.clear[1] * 0.101325, 1)} MN of air; the hole cuts ${f(lock.clear[0] * HOOP, 1)} m2 of the hull's hoop steel, ${f(lock.clear[0] * HOOP * 355 / 1000, 1)} GN at 355 MPa, and about ${f(collar)} t more steel leads that round it`);
  const rail = 2 * Math.sqrt(2730 / (0.1 * g)) / 60, disc = 5 + 2 + rail + 0.5 + 1 + 2220 / 5 / 60 + 1 + 0.7 + 3 + 1.5 + 4 + 1; say(`  by the still disc: dock 5 min, wait 2, spine rail ${f(rail, 1)}, transfer 1.5, spoke lift ${f(2220 / 5 / 60, 1)}, change 1, edge lift 0.7, walk 3, wait 1.5, along line 4, up 1: about ${f(disc)} minutes to the square; by the lock about ${f(5 + 2 + 2 + 1 + 1)}`);
  say(`\nWINDOWS: a real one in the rim turns ${f(deg, 2)} degrees a second, once round in ${f(T)} s. Earth from the one-day orbit is ${f(earth, 1)} degrees across`);
  process.argv.push('below'); const B = require('../2026-12-23-how-many-people/barracks.js'), pane = B.boxes.filter((o) => o.kind === 'glass').map((o) => [Math.max(o.x1 - o.x0, o.z1 - o.z0) * (o.h1 - o.h0), o]), outer = (o) => o.x1 < 4.4 || o.x0 > B.E + B.DEEP - 0.4 || o.z0 > B.Z.end - 0.4 || o.z1 < B.Z.hall + 0.4, scr = pane.filter(([, o]) => outer(o)), a = scr.reduce((s, [m]) => s + m, 0), gl = pane.length - scr.length, shut = pane.filter(([, o]) => !outer(o) && o.z0 > B.Z.studio && Math.abs(o.z1 - o.z0 - 1.2) < 0.01).length;
  say(`  the barracks: ${scr.length} screens, ${f(a)} m2, in its outside walls, ${f(a * 0.1, 1)} kW at a television's 100 W a m2; ${gl} windows of glass onto the garden, ${shut} of them beside bunks, whose shutters are screens too: ${f(shut * 1.2 * 1.4 * 0.1, 1)} kW more`);
  const eye = 1.75, l = Math.atan((1.15 - 0.55) / eye) / rad, r = Math.atan((2.35 - 0.55) / eye) / rad; say(`  from the pillow, 1.75 m away and to one side, a bed's window is ${f(r - l)} degrees wide: Earth fills ${f(100 * earth / (r - l))}% of its width`);
  if (bad.length) { console.error('\nDOES NOT FIT:\n  ' + bad.join('\n  ')); process.exit(1); } say('\neverything fits, nothing overlaps');
}
