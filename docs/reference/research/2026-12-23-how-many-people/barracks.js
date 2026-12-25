// barracks.js: the barracks of README.md as numbers: every wall, bunk, table and bed, in metres. plans.js draws it flat
// and view.js draws it standing. `node barracks.js` prints what it holds against what the rules ask.
//
// It stands on the row pair just aft of the mall (pair +2), on Main Street: 68 m along the ship (x, toward the stern)
// and 55 m round it (z, from Main Street). Its door is on its fore street, with the mall across it.
// Two wings that mirror each other, two storeys, with the garden between them. `a` is measured inside a wing from the
// garden side (0) to the street side (16).
// THE SECOND PLACE, `below` as an extra word after any of the three scripts: the same two wings in the hangar under that
// street, 13 m high, with 47.7 m clear beside the hall's road (x 4 to 51.7; the road to 59). The operator, the same evening:
// "the barracks which could be underground with \"fake windows\" that let people see space from within the ship."
const BELOW = process.argv.includes('below'), E = BELOW ? 35.7 : 48;    // where the aft wing begins
const DEEP = 16, UP = 3.6, HIGH = 3.0, T = 0.3;                        // m: a wing's depth; storey to storey; a room's height; outside walls
const Z = { hall: 1.5, core: 21.5, wash: 25.5, studio: 30.5, end: 53.5 };   // where each part of a wing begins, from Main Street
const NOOK = { deep: 2.7, wide: 2.5, each: 9 }, BUNK = [1.95, 0.95, 1.8];   // a bunk two high: data/machines/catalog.ron's
const boxes = [], rooms = [], doors = [];
const box = (level, kind, x0, x1, z0, z1, h0, h1) => boxes.push({ level, kind, x0: Math.min(x0, x1), x1: Math.max(x0, x1), z0: Math.min(z0, z1), z1: Math.max(z0, z1), h0, h1 });
const room = (level, name, x0, x1, z0, z1, note) => rooms.push({ level, name, x0: Math.min(x0, x1), x1: Math.max(x0, x1), z0, z1, note });
// A wall along x or z with gaps: [from, to, 'door' | 'window' | 'open'] along it.
function wall(level, X, a0, z0, a1, z1, t, gaps = [], kind = 'wall') {
  const alongZ = Math.abs(a1 - a0) < 1e-9, from = alongZ ? z0 : a0, to = alongZ ? z1 : a1; let p = from;
  const put = (s, e, h0, h1, k) => { if (e - s < 1e-6) return; alongZ ? box(level, k, X(a0 - t / 2), X(a0 + t / 2), s, e, h0, h1) : box(level, k, X(s), X(e), z0 - t / 2, z0 + t / 2, h0, h1); };
  for (const [s, e, what] of [...gaps].sort((q, r) => q[0] - r[0])) {
    put(p, s, 0, HIGH, kind);
    if (what === 'window') { put(s, e, 0, 0.9, kind); put(s, e, 0.9, 2.3, 'glass'); put(s, e, 2.3, HIGH, kind); }
    if (what === 'door') put(s, e, 2.1, HIGH, kind);
    if (what !== 'window' && what !== 'hatch') doors.push({ level, at: alongZ ? [X(a0), (s + e) / 2] : [X((s + e) / 2), z0], alongZ, wide: e - s });
    p = e;
  }
  put(p, to, 0, HIGH, kind);
}
function wing(name, X) {
  const S = Z.studio;
  for (const level of ['ground', 'upper']) {
    // ---- the studio: 36 people, one room ----
    room(level, 'Studio', X(0), X(DEEP), S, Z.end, '36 people');
    const windows = Array.from({ length: NOOK.each }, (_, i) => [S + 0.25 + i * NOOK.wide + 1.15, S + 0.25 + i * NOOK.wide + 2.35, 'window']);
    wall(level, X, T / 2, S, T / 2, Z.end, T, windows); wall(level, X, DEEP - T / 2, S, DEEP - T / 2, Z.end, T, windows);
    wall(level, X, 0, Z.end - T / 2, DEEP, Z.end - T / 2, T, [[3.2, 4.2, 'door'], [5, 11.4, 'window']]);
    for (const side of [0, 1]) for (let i = 0; i < NOOK.each; i++) {
      const z = S + 0.25 + i * NOOK.wide, at = (d) => X(side ? DEEP - T - d : T + d);
      box(level, 'screen', at(0), at(NOOK.deep), z - 0.03, z + 0.03, 0, 2.2);
      if (i === NOOK.each - 1) box(level, 'screen', at(0), at(NOOK.deep), z + NOOK.wide - 0.03, z + NOOK.wide + 0.03, 0, 2.2);
      box(level, 'bed', at(0.05), at(0.05 + BUNK[0]), z + 0.08, z + 0.08 + BUNK[1], 0.3, 0.55); box(level, 'bed', at(0.05), at(0.05 + BUNK[0]), z + 0.08, z + 0.08 + BUNK[1], 1.35, 1.6);
      for (const [p, q] of [[0.05, 0.12], [1.93, 2]]) for (const s of [0.08, 0.96]) box(level, 'post', at(p), at(q), z + s, z + s + 0.07, 0, 1.8);
      box(level, 'locker', at(2.1), at(2.7), z + 0.08, z + 0.95, 0, 1.9);
      box(level, 'desk', at(0.05), at(0.5), z + 1.2, z + 2.3, 0.7, 0.75);
    }
    box(level, 'counter', X(3.6), X(9), S + 0.15, S + 0.8, 0, 0.92); box(level, 'counter', X(4.6), X(8.6), S + 2.0, S + 2.9, 0, 0.92);   // the studio's own kitchen
    for (const z of [S + 5.4, S + 8.2, S + 11]) table(level, X, 8, z);
    for (const [a0, a1, z0, z1] of [[4.6, 5.5, 14.4, 17.4], [10.5, 11.4, 14.4, 17.4], [6.6, 9.4, 18.3, 19.2]]) { box(level, 'sofa', X(a0), X(a1), S + z0, S + z1, 0, 0.45); }
    box(level, 'desk', X(7), X(9), S + 15.2, S + 16.6, 0.3, 0.4); box(level, 'shelf', X(6), X(10), S + 19.5, S + 20, 0, BELOW ? 0.8 : 1.6);   // low where the wide window behind it shows space
    // ---- the washing room, 36 people: 4 toilets, 5 showers, 5 basins, one of each for a wheelchair ----
    const W = Z.wash; room(level, 'Washing', X(0), X(9.5), W, S, '4 toilets, 5 showers, 5 basins');
    wall(level, X, 0, W, DEEP, W, 0.12, [[9.65, 11.05, 'open'], [13.45, 15.65, 'open']]); wall(level, X, 0, S, DEEP, S, 0.12, [[9.65, 11.05, 'door']]);
    wall(level, X, 9.5, W, 9.5, S, 0.12, [[W + 1.9, W + 3, 'door']]); wall(level, X, T / 2, W, T / 2, S, T, [[W + 1.9, W + 3.1, 'window']]);
    const cell = (a0, a1, z0, z1, what) => { box(level, 'screen', X(a0) , X(a0 + 0.05), z0, z1, 0, 2.1); box(level, 'screen', X(a1), X(a1 + 0.05), z0, z1, 0, 2.1); if (what !== 'shower') { box(level, 'white', X((a0 + a1) / 2 - 0.19), X((a0 + a1) / 2 + 0.21), z0 === W ? W + 0.1 : S - 0.8, z0 === W ? W + 0.8 : S - 0.1, 0, 0.42); } if (what === 'shower') box(level, 'tray', X(a0 + 0.08), X(a1 - 0.03), z0, z1, 0, 0.04); };
    cell(0.3, 2.7, W, W + 2.5, 'both'); box(level, 'screen', X(0.3), X(1.5), W + 2.45, W + 2.5, 0, 2.1); box(level, 'tray', X(0.35), X(1.25), W + 1.2, W + 2.4, 0, 0.04); for (let i = 0; i < 3; i++) cell(2.75 + i * 1.05, 3.75 + i * 1.05, W, W + 1.6, 'toilet');
    for (let i = 0; i < 4; i++) cell(3.3 + i * 1.2, 4.45 + i * 1.2, S - 1.45, S, 'shower');
    box(level, 'white', X(6), X(9), W + 0.08, W + 0.58, 0.6, 0.86); box(level, 'locker', X(8.3), X(9.4), S - 0.7, S - 0.1, 0, 1.8);
    // ---- the stair (two flights of 1.2 m) and the lift ----
    room(level, 'Passage', X(9.55), X(11.15), W, S); room(level, 'Lift', X(11.2), X(13.35), W, S); room(level, 'Stair', X(13.4), X(DEEP - T), W, S);
    for (let i = 0; i < 9; i++) { const h = level === 'ground' ? 0 : -UP, z = W + 1.3 + i * 0.28; box(level, 'stair', X(13.45), X(14.5), z, z + 0.28, h, h + 0.2 * (i + 1)); box(level, 'stair', X(14.6), X(15.65), z, z + 0.28, h + 1.6 + 0.2 * (9 - i), h + 1.8 + 0.2 * (9 - i)); }   // upstairs these are the same flights, seen going down
    if (level === 'upper') box(level, 'rail', X(13.42), X(14.55), W + 1.2, W + 1.28, 0, 1.1);
    box(level, 'lift', X(11.25), X(13.25), W + 0.3, W + 2.7, 0, 2.3); wall(level, X, 11.18, W + 2.8, 11.18, S, 0.12); wall(level, X, 13.38, W, 13.38, S, 0.12); wall(level, X, DEEP - T / 2, W, DEEP - T / 2, S, T, [[W + 1.5, W + 3, 'window']]);
    // ---- the way through: street door, welcome desk, garden door ----
    const C = Z.core; room(level, level === 'ground' ? 'Welcome' : 'Landing', X(0), X(DEEP), C, W);
    wall(level, X, T / 2, C, T / 2, W, T, [[C + 1.2, C + 2.8, level === 'ground' ? 'open' : 'window']]); wall(level, X, DEEP - T / 2, C, DEEP - T / 2, W, T, [[C + 1.2, C + 2.8, level === 'ground' ? 'open' : 'window']]);
    if (level === 'ground') { box(level, 'counter', X(5), X(8), W - 0.75, W - 0.1, 0, 1); box(level, 'sofa', X(1), X(4), C + 0.1, C + 0.75, 0, 0.45); box(level, 'locker', X(10.5), X(14.5), C + 0.1, C + 0.6, 0, 1.8); }
  }
  // ---- the one-storey end toward Main Street, a terrace on its roof ----
  const H = Z.hall, C = Z.core, g = 'ground', win = (from, to, n) => Array.from({ length: n }, (_, i) => { const w = (to - from) / n; return [from + i * w + 0.5, from + (i + 1) * w - 0.5, 'window']; });
  room('upper', 'Terrace', X(0), X(DEEP), H, C, 'on the roof below');
  wall('upper', X, 0, C, DEEP, C, T, [[6.5, 9.5, 'open'], ...win(10, 15.5, 2), ...win(0.5, 6, 2)]);
  for (const [a0, z0, a1, z1] of [[0.05, H, 0.05, C], [DEEP - 0.05, H, DEEP - 0.05, C], [0, H, DEEP, H]]) { a0 === a1 ? box('upper', 'rail', X(a0 - 0.04), X(a0 + 0.04), z0, z1, 0, 1.1) : box('upper', 'rail', X(a0), X(a1), z0, z0 + 0.08, 0, 1.1); }
  for (const [a, z] of [[2, 4], [2, 9], [2, 14], [14, 4], [14, 9], [14, 14]]) box('upper', 'planter', X(a - 0.6), X(a + 0.6), z, z + 3.6, 0, 0.5);
  for (const z of [6, 11, 16]) table('upper', X, 8, z);
  if (name === 'mess') {
    room(g, 'Kitchen', X(0), X(DEEP), H, 8); room(g, 'Mess hall', X(0), X(DEEP), 8, C, '144 seats, everyone at once');
    wall(g, X, T / 2, H, T / 2, C, T, [...win(H, 8, 2), [8.8, 11.6, 'open'], ...win(12, C, 4)]); wall(g, X, DEEP - T / 2, H, DEEP - T / 2, C, T, [[3, 5, 'door'], ...win(8, C, 5)]);
    wall(g, X, 0, H + T / 2, DEEP, H + T / 2, T, win(0.5, 15.5, 5)); wall(g, X, 0, 8, DEEP, 8, 0.12, [[0.6, 1.8, 'door'], [3, 13, 'hatch'], [14.2, 15.4, 'door']]); wall(g, X, 0, C, DEEP, C, 0.12, [[6, 10, 'open']]);
    box(g, 'counter', X(3), X(13), 7.6, 8.4, 0, 0.95); for (const [a0, a1] of [[2, 7], [8.5, 13.5]]) box(g, 'counter', X(a0), X(a1), 4.6, 5.6, 0, 0.92); box(g, 'steel', X(1), X(15), 1.9, 2.7, 0, 0.92); box(g, 'steel', X(0.4), X(1.2), 3.2, 6.6, 0, 2);
    for (let i = 0; i < 3; i++) for (let j = 0; j < 4; j++) table(g, X, 3.1 + i * 4.9, 10.4 + j * 2.95);
  } else {
    room(g, 'Workshop', X(0), X(DEEP), H, 9.5, 'benches, printers, bicycles'); room(g, 'Lounge', X(0), X(10), 9.5, C, 'music, films, games'); room(g, 'Sick room', X(10), X(DEEP), 9.5, 15.5, '3 beds'); room(g, 'Quiet room', X(10), X(DEEP), 15.5, C);
    wall(g, X, T / 2, H, T / 2, C, T, [[4, 7, 'open'], [10.5, 13.5, 'window'], [14.4, 16.4, 'open'], [17.4, 20.6, 'window']]); wall(g, X, DEEP - T / 2, H, DEEP - T / 2, C, T, [...win(H, 9.5, 3), ...win(9.5, 15.5, 2), ...win(15.5, C, 2)]);
    wall(g, X, 0, H + T / 2, DEEP, H + T / 2, T, [[1, 5, 'window'], [6.5, 9.5, 'open'], [11, 15, 'window']]); wall(g, X, 0, 9.5, DEEP, 9.5, 0.12, [[4, 5.5, 'door']]); wall(g, X, 10, 9.5, 10, C, 0.12, [[11.8, 13, 'door'], [18, 19, 'door']]); wall(g, X, 10, 15.5, DEEP, 15.5, 0.12); wall(g, X, 0, C, DEEP, C, 0.12, [[5, 8, 'open']]);
    for (const a of [2.4, 6.6, 10.8]) box(g, 'desk', X(a), X(a + 2.8), 4.4, 5.6, 0.8, 0.9); box(g, 'shelf', X(6.2), X(11), 8.8, 9.35, 0, 1.9); box(g, 'steel', X(12), X(15.4), 8.5, 9.3, 0, 1.4);
    for (const z of [10.1, 12, 13.9]) box(g, 'bed', X(13.6), X(15.6), z, z + 0.95, 0.35, 0.6); box(g, 'sofa', X(14.7), X(15.6), 17.4, 20.4, 0, 0.45); box(g, 'shelf', X(10.8), X(13.8), 20.95, 21.4, 0, 1.9); box(g, 'desk', X(12), X(14.4), 15.7, 16.4, 0.7, 0.75);
    box(g, 'sofa', X(1.6), X(6.6), 16.6, 17.5, 0, 0.45); box(g, 'sofa', X(1.6), X(2.5), 12.8, 15.8, 0, 0.45); box(g, 'sofa', X(7.4), X(8.3), 12.8, 15.8, 0, 0.45); box(g, 'shelf', X(6), X(9), 9.7, 10.1, 0, 1.2); table(g, X, 4.6, 20, 0.8);
  }
  for (let i = 0; i < 18; i++) box('garden', 'stair', X(4.3 + i * 0.3), X(4.6 + i * 0.3), Z.end + 0.1, Z.end + 1.3, UP - 0.2 * (i + 1) - 0.1, UP - 0.2 * (i + 1) + 0.1);   // the upper studio's second way out
  box('garden', 'stair', X(3.1), X(4.3), Z.end + 0.1, Z.end + 1.3, UP - 0.15, UP);
}
function table(level, X, a, z, k = 1) { box(level, 'table', X(a - 1.8 * k), X(a + 1.8 * k), z - 0.45, z + 0.45, 0.68, 0.75); for (const e of [-1.5, 1.42]) { box(level, 'leg', X(a + e * k), X(a + e * k + 0.08), z - 0.35, z + 0.35, 0, 0.68); for (const s of [-0.9, 0.7]) box(level, 'leg', X(a + e * k), X(a + e * k + 0.06), z + s, z + s + 0.2, 0, 0.38); } for (const s of [-0.95, 0.65]) box(level, 'bench', X(a - 1.8 * k), X(a + 1.8 * k), z + s, z + s + 0.3, 0.38, 0.45); }
wing('mess', (a) => 20 - a); wing('work', (a) => E + a);          // the mess hall on the mall's side

// ---- the garden between the wings ----
const beds = [], trees = [], G = 'garden';
room(G, 'The garden', 20, E, 0, BELOW ? 55 : 41, 'everyone tends it');
const [W0, W1, E0, E1] = BELOW ? [21.9, 26.1, 29.6, 33.8] : [22, 31, 37, 46];   // the beds each side of the middle path
for (let i = 0; i < 12; i++) if (i !== 9) beds.push([E0, E1, 4.6 + i * 2, 5.8 + i * 2]);
for (let i = 0; i < 9; i++) beds.push([W0, W1, 4.6 + i * 2, 5.8 + i * 2]);
const house = { x0: 22, x1: 46, z0: 42, z1: 54, h: 4.5 }, inside = [];
for (let i = 0; i < 6; i++) for (const [a, b] of BELOW ? [[W0, W1], [E0, E1]] : [[22.8, 32.6], [35.4, 45.2]]) { const z = BELOW && i === 0 && a === W0 ? 26.9 : 42.7 + i * 1.9; inside.push([a, b, z, z + 1.2]); }
for (const b of [...beds, ...inside]) { box(G, 'soil', ...b, 0, 0.45); box(G, 'crop', b[0] + 0.1, b[1] - 0.1, b[2] + 0.1, b[3] - 0.1, 0.45, 0.6 + 0.12 * ((b[2] * 7 + b[0]) % 4)); }
if (!BELOW) room(G, 'Greenhouse', house.x0, house.x1, house.z0, house.z1);
for (const [x, z, r] of BELOW ? [[30, 32, 1.5], [33.7, 32.4, 1.4], [30, 40, 1.4], [33.7, 39.6, 1.5]] : [[44, 31.5, 1.9], [44, 37.5, 2.1], [38.4, 33.5, 1.8], [38.4, 39.2, 1.6], [22, 28.5, 1.7], [21.8, 37.6, 1.8], [2, 8, 1.4], [2, 18, 1.5], [2, 33, 1.4], [2, 45, 1.5], [66, 8, 1.4], [66, 17, 1.5], [66, 33, 1.4], [66, 45, 1.5]]) trees.push([x, z, r]);
for (const z of [34.4, 37.6]) table(G, (a) => a, BELOW ? 31.8 : 41.2, z, 0.9);
const columns = BELOW ? [] : [[34, 3], [34, 30.5]];                                 // the narrow roof's, 1.6 m across; with today's roof, two trees
// The way down: the central station's own two lifts and stair, 3.2 x 13.3 m (data/ship/shared_places.ron).
const down = BELOW ? { x0: 22.6, x1: 25.8, z0: 29.6, z1: 42.9 } :   // it comes up in the mall's service yard, between the market's two goods doors
  { x0: 24.6, x1: 27.8, z0: 26.6, z1: 39.9 }; room(G, BELOW ? 'Up' : 'Down', down.x0, down.x1, down.z0, down.z1);
box(G, 'wall', down.x0, down.x1, down.z0, down.z1, 0, 3); box(G, 'glass', down.x1, down.x1 + 0.05, down.z0 + 1, down.z1 - 1, 0.1, 2.4);

// ---- below, in the works strip under the middle of the pair (19 m along, from x 24.5) ----
const refuges = [], R = { long: 12, wide: 4.2 };
for (let i = 0; i < 4; i++) refuges.push({ x0: 31.2, x1: 31.2 + R.long, z0: 24.4 + i * 4.4, z1: 24.4 + i * 4.4 + R.wide });

// ---- can everyone get everywhere? A body 0.5 m wide walks the floor plan, then a wheelchair 0.9 m wide ----
const STEP = 0.05, NX = 1360, NZ = 1120, block = (x0, x1, z0, z1) => ({ x0, x1, z0, z1 });
function walk(level, wide, from, more = []) {                          // every spot a body `wide` across reaches from `from`, one byte a spot
  const r = wide / 2 - 0.01, shut = new Uint8Array(NX * NZ), seen = new Uint8Array(NX * NZ), here = (o) => o.level === level || (level === 'ground' && o.level === 'garden');
  const solid = [...boxes.filter((o) => here(o) && o.kind !== 'tray' && o.h1 > 0.1 && o.h0 < 1.9), ...more]; if (level === 'ground') solid.push(...columns.map(([x, z]) => block(x - 0.8, x + 0.8, z - 0.8, z + 0.8)), ...(BELOW ? [] : greenhouse));
  for (const o of solid) for (let i = Math.max(0, Math.ceil((o.x0 - r) / STEP)); i <= Math.min(NX - 1, (o.x1 + r) / STEP); i++) for (let j = Math.max(0, Math.ceil((o.z0 - r) / STEP)); j <= Math.min(NZ - 1, (o.z1 + r) / STEP); j++) shut[j * NX + i] = 1;
  const go = [Math.round(from[1] / STEP) * NX + Math.round(from[0] / STEP)]; if (shut[go[0]]) return seen; seen[go[0]] = 1;
  while (go.length) { const k = go.pop(), i = k % NX; for (const [ok, n] of [[i > 0, k - 1], [i < NX - 1, k + 1], [k >= NX, k - NX], [k < NX * (NZ - 1), k + NX]]) if (ok && !shut[n] && !seen[n]) { seen[n] = 1; go.push(n); } }
  return seen;
}
const beside = (seen, o, d) => { for (let i = Math.max(0, Math.ceil((o.x0 - d) / STEP)); i <= (o.x1 + d) / STEP; i++) for (let j = Math.max(0, Math.ceil((o.z0 - d) / STEP)); j <= (o.z1 + d) / STEP; j++) if (seen[j * NX + i]) return true; return false; };
const through = (seen, o) => [-0.75, 0.75].every((d) => { const [x, z] = o.alongZ ? [o.at[0] + d, o.at[1]] : [o.at[0], o.at[1] + d], m = o.wide / 2; for (let s = -m; s <= m; s += STEP) { const i = Math.round((o.alongZ ? x : x + s) / STEP), j = Math.round((o.alongZ ? z + s : z) / STEP); if (i >= 0 && i < NX && j >= 0 && j < NZ && seen[j * NX + i]) return true; } return false; });   // a body stands just inside and just outside it
const greenhouse = [block(house.x0, 33, house.z0 - 0.1, house.z0 + 0.1), block(35, house.x1, house.z0 - 0.1, house.z0 + 0.1), block(house.x0 - 0.1, house.x0 + 0.1, house.z0, house.z1), block(house.x1 - 0.1, house.x1 + 0.1, house.z0, house.z1), block(house.x0, house.x1, house.z1 - 0.1, house.z1 + 0.1)];   // its door is 2 m wide, on the garden path
function ways() {
  const out = [], bad = [], ends = [[20 - 3.7, 20 - 10.35], [E + 3.7, E + 10.35]], S = Z.studio;   // each wing's outside door at the far end, its passage
  const upper = [[20 - 14.9, Z.wash + 0.6], [E + 14.9, Z.wash + 0.6]];           // the top of each inside stair
  const test = (name, seen, list, d) => { const no = list.filter((o) => !beside(seen, o, d)); out.push(`${name} ${list.length - no.length} of ${list.length}`); if (no.length) bad.push([name, no.map((o) => [o.x0, o.z0].map((v) => +v.toFixed(1)))]); };
  const of = (level, ...kinds) => boxes.filter((o) => (o.level === level) && kinds.includes(o.kind)), wing = (list, w) => list.filter((o) => (w ? o.x0 >= E - 0.1 : o.x1 <= 20.1));
  for (const [who, wide, d] of [['a person', 0.5, 0.32], ['a wheelchair', 0.9, 0.54]]) {
    const seen = walk('ground', wide, [BELOW ? E + DEEP + 2 : 2, 23.5]);
    test(`${who} from the street door, ground floor: bunks`, seen, of('ground', 'bed'), d); test('  seats and sofas', seen, of('ground', 'bench', 'sofa'), d); test('  desks, shelves, lockers, counters', seen, of('ground', 'desk', 'shelf', 'locker', 'counter'), d);
    test('  toilets', seen, of('ground', 'white').filter((o) => o.x1 - o.x0 < 0.6), who === 'a person' ? 0.35 : 1); test('  showers', seen, of('ground', 'tray'), 0); test('  lifts', seen, of('ground', 'lift'), d); test('  garden beds', seen, [...beds, ...inside].map((b) => block(...b)), d);
    { const no = doors.filter((o) => o.level === 'ground' && !through(seen, o)); out.push(`  doorways clear on both sides ${doors.filter((o) => o.level === 'ground').length - no.length} of ${doors.filter((o) => o.level === 'ground').length}`); if (no.length) bad.push(['  doorways', no.map((o) => o.at.map((v) => +v.toFixed(1)))]); }
    for (const w of [0, 1]) { const up = walk('upper', wide, upper[w]); test(`  upstairs, ${w ? 'the workshop' : 'the mess hall'} wing: bunks`, up, wing(of('upper', 'bed'), w), d); test('    the terrace', up, wing(of('upper', 'bench'), w), d); test('    the lift', up, wing(of('upper', 'lift'), w), d); }
  }
  for (const level of ['ground', 'upper']) for (const w of [0, 1]) {   // each studio left by either way alone
    const [end, pass] = ends[w], inStudio = (o) => o.z0 > S; for (const [name, from, shut] of [['its outside door alone', [end, Z.end - 0.9], block(pass - 0.9, pass + 0.9, S - 0.1, S + 0.1)], ['its passage alone', [pass, S - 1], block(end - 0.7, end + 0.7, Z.end - 0.4, Z.end)]]) test(`a studio, ${level}, ${name}: bunks`, walk(level, 0.8, from, [shut]), wing(of(level, 'bed'), w).filter(inStudio), 0.45);
  }
  return { out, bad };
}

module.exports = { BELOW, E, ways, DEEP, UP, HIGH, T, Z, boxes, rooms, beds, inside, trees, columns, house, down, refuges, NOOK };
if (require.main === module) {
  const f = (x, d = 0) => x.toLocaleString('en-US', { minimumFractionDigits: d, maximumFractionDigits: d }), people = 4 * 36, len = Z.end - Z.hall;
  const ground = 2 * DEEP * len, upper = 2 * DEEP * (Z.end - Z.core), studio = DEEP * (Z.end - Z.studio), site = BELOW ? 47.7 * 55 : 68 * 55;
  console.log(`${people} people in 4 studios of 36; ${f(ground + upper)} m2 on two storeys, ${f((ground + upper) / people, 1)} each; it covers ${f(ground)} of ${f(site)} m2 (${f(ground / site * 100)}%)`);
  console.log(`a studio: ${f(studio)} m2, ${f(studio / 36, 1)} each (6.7 is the Army's normal least, 4.6 a labour camp's); a nook ${NOOK.wide} x ${NOOK.deep} m for two; between bunks ${f(NOOK.wide - 0.95, 2)} m (1.22 asked)`);
  console.log(`washing for 36: toilets 4 (${f(36 / 10, 1)} asked), basins 5 (${f(36 / 10, 1)}), showers 5 (${f(36 / 8, 1)})`);
  const bedM2 = [...beds, ...inside].reduce((s, b) => s + (b[1] - b[0]) * (b[3] - b[2]), 0), veg = [131, 174, 75, 82, 149, 55], g = veg.reduce((a, b) => a + b) / veg.length;
  console.log(`garden: ${f(bedM2)} m2 of beds, ${f(inside.reduce((s, b) => s + (b[1] - b[0]) * (b[3] - b[2]), 0))} of them under glass: at ${f(g)} g a m2 a day (lettuce, tomato, carrot, onion, pepper and kale, survival-garden.md) ${f(bedM2 * g / 1000)} kg a day, ${f(bedM2 * g / people)} g each of the 400 the WHO asks`);
  if (BELOW) console.log(`its lamps: 28 mol of light a day on each m2 at 2.8 umol a joule is ${f(bedM2 * 28 / 2.8 / 86.4, 0)} kW on average`);
  console.log(`as the whole diet it would feed ${f(bedM2 / 372, 1)} by soil yields; the rest, ${f(people * 2600)} kcal a day, is what ${f(people * 2600 / 570)} homes grow over the plan's 2,600 (570 each)`);
  console.log(`power ${f(people * 0.43)} kW at the most, on a home's 430 W a person; water ${f(people * 85 / 1000, 1)} t a day at 85 litres each; a year's dry food ${f(people * 0.249, 1)} t, ${f(people * 0.5)} m3`);
  const cots = Math.floor(studio / 3.716), byWc = 4 * 20; console.log(`in an emergency a studio's floor sleeps ${cots} at 3.7 m2; its toilets serve ${byWc} at one for 20: ${byWc * 4} in all`);
  const rf = R.long * R.wide; console.log(`refuges: 4 of ${f(rf, 1)} m2, ${f(rf / 36, 2)} each for 36 (1.39 asked), ${f(rf * 3 / 36, 1)} m3 each (1.7 asked); 4 days for 36: ${f(36 * 4 * 0.644)} kg of oxygen, ${f(36 * 4 * 0.781)} of carbon dioxide on ${f(36 * 4 * 0.781 * 15 / 13.8)} kg of canisters`);
  const w = ways(); console.log('\n' + w.out.join('\n')); if (w.bad.length) { console.log('\nBLOCKED:', JSON.stringify(w.bad)); process.exitCode = 1; }
}
