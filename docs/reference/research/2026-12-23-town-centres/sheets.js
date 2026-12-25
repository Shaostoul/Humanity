// sheets.js: the town centres drawn flat and to scale from centres.js, and the trips of trips.js. Run: node sheets.js <folder>: four .svg files.
if (!process.argv.includes('below')) process.argv.push('below');
const C = require('./centres.js'), P = require('../2026-12-23-how-many-people/plans.js'), { sheet, storey, bar, INK, SOFT, LINE, BACK } = P, f = C.f, k = 9, LEFT = 90, NEW = '#c2410c';
const LOOK = { walk: '#efe3c8', berth: '#e3e8ee', lock: '#f4d8c6', lane: '#d9dbdc', refuge: '#8aa79a', arrivals: '#efe7d8', stores: '#e4e1da', goods: '#e6e5e1', platform: '#e9dcc0', station: '#efe3c8', tram: '#4f7f9b', wall: '#3a3f47', deck: '#cfcac0', soil: '#9c7f5c', hull: '#6b7078', room: '#eadfca', plan: '#f1ece2', grass: '#dfeacb', pave: '#e9e4d8', path: '#d9d4c8', shaft: '#aab1ba' };
const X = (v) => LEFT + (v + 8) * k;
// A small craft from above, nose toward the stern (or the fore end), centred on x, z.
const craft = (s, x, y, scale, col, turn = 0) => { const L = 18.9 * scale, W = 13.6 * scale, p = [[0.5, 0], [0.36, 0.05], [0.1, 0.09], [-0.12, 0.5], [-0.26, 0.5], [-0.22, 0.13], [-0.5, 0.3], [-0.46, 0.05]], pts = [...p, ...p.slice().reverse().map(([a, b]) => [a, -b])].map(([a, b]) => { const u = a * L, v = b * W; return [x + u * Math.cos(turn) - v * Math.sin(turn), y + u * Math.sin(turn) + v * Math.cos(turn)]; }); s.path('M' + pts.map((q) => q.map((v) => v.toFixed(1)).join(' ')).join('L') + 'Z', '#39424c', 1, col); };
const side = (s, x, y, scale, col, op = 1) => { const p = [[-9.4, 1.2], [-8.6, 1.9], [-8.2, 5.1], [-6.4, 5.1], [-4.6, 2.7], [1.6, 2.9], [3.6, 3.6], [5.6, 3.1], [9.4, 1.9], [6.6, 1.2]]; s.path('M' + p.map(([a, h]) => `${(x + a * scale).toFixed(1)} ${(y - h * scale).toFixed(1)}`).join('L') + 'Z', op < 1 ? '#8a949e' : '#39424c', 1, col); };
const tree = (s, x, y, r) => s.circle(x, y, r * k, '#6fa04d', '#4d7a34', 0.6);

// The same craft from the front: 13.6 m across.
const front = (s, x, y, scale, col) => { const p = [[-6.8, 1.9], [-1.4, 2.6], [-2.6, 5], [-2.2, 5], [-0.9, 3], [0, 3.6], [0.9, 3], [2.2, 5], [2.6, 5], [1.4, 2.6], [6.8, 1.9], [1.2, 1.4], [-1.2, 1.4]]; s.path('M' + p.map(([a, h]) => `${(x + a * scale).toFixed(1)} ${(y - h * scale).toFixed(1)}`).join('L') + 'Z', '#39424c', 1, col); };
// The cut through both levels, shared by the two sheets: heights in metres above the street. `top` is the page's y of the street.
function cut(s, top, hi, lo) {
  const Y = (h) => top - h * k, H = (a, b, h0, h1, c, st) => { const q0 = Math.max(h0, lo), q1 = Math.min(h1, hi); if (q1 > q0) s.rect(X(a), Y(q1), (b - a) * k, (q1 - q0) * k, c, st); };
  H(-8, 176, -5, 0, LOOK.deck); H(-8, 176, -1.2, 0, LOOK.soil); for (const [a, b] of [[-6, 0], [34, 74], [104, 112], [136, 148]]) H(a, b, -0.35, 0, LOOK.path);
  H(0, 34, 0, 3.4, LOOK.room, INK); H(74, 104, 0, 4, LOOK.room, INK); H(112, 136, 0, 4, LOOK.room, INK); H(152, 172, 0, 3.2, LOOK.room, INK); H(104, 112, 4, 6, '#dfe8ea', '#8aa'); H(39.7, 43, 0, 3.25, '#cfe3ec', '#4e7d8c'); H(136.1, 139.3, 0, 3.25, '#cfe3ec', '#4e7d8c');
  if (hi > 5) for (const [x, r] of [[37.8, 2], [108, 1.8], [159, 1.8], [174, 1.8]]) { s.line(X(x), Y(0), X(x), Y(2.6), '#6b4f36', 3); tree(s, X(x), Y(3.8), r); }
  if (lo < -6) {
    H(-8, 176, -20.5, -18.5, '#d6d3cc'); H(-8, 176, -20.85, -20.5, LOOK.hull); for (const [a, b] of [[24.5, 57.5], [98.5, 172.5]]) H(a, b, -18.5, -18, '#c9c6be');   // the hangars' floor lies up to 0.8 m lower than the station's
    for (const x of [-11.5 + 0, 24.5 - 0, 43.35, 98.5, 117.5, 172.5]) if (x > -8) H(x - 0.15, x + 0.15, -18.5, -5, LOOK.wall);
    H(34.4, 43, -18, -14, LOOK.station, INK); H(39.8, 42.9, -18, 0, LOOK.shaft, '#6b6f76');                                        // the station and its shafts
    H(43.5, 46.5, -18, -17.65, LOOK.platform, SOFT); H(54.5, 57.5, -18, -17.65, LOOK.platform, SOFT); for (const x of [47.2, 51.2]) H(x, x + 2.55, -17.9, -14.4, LOOK.tram, INK);
    H(57.5, 57.7, -18, -5, '#cfe3ec'); front(s, X(65.5), Y(-18.5), k, '#b9c6d2'); H(C.lock.x0, C.lock.x1, -18.5, -5.9, '#f6ebe3', '#c8aa98'); H(74, 98.5, -18.5, -18.4, LOOK.lane); s.line(X(91.2), Y(-18.4), X(91.2), Y(-17.6), SOFT, 2);
    H(99.6, 111.6, -18, -15, LOOK.refuge, INK);
    for (const a of [117.8, 149.2]) { H(a, a + 15.7, -18, -11.1, LOOK.room, INK); s.line(X(a), Y(-14.4), X(a + 15.7), Y(-14.4), SOFT); for (const h of [-17.1, -13.5]) for (let i = 0; i < 4; i++) H(a + 1.4 + i * 3.6, a + 3.4 + i * 3.6, h, h + 1.4, '#17223f'); }
    for (let i = 0; i < 5; i++) H(134.5 + i * 2.8, 136.7 + i * 2.8, -5.7, -5.2, '#ffe9a8', '#c9a33b'); H(135.4, 139.6, -18, -17.4, '#8fbf63'); H(143.1, 147.3, -18, -17.4, '#8fbf63'); H(136.1, 139.3, -18, 0, LOOK.shaft, '#6b6f76');
    for (const [x, c] of [[45, '#cf7d63'], [107, '#cf7d63'], [106, '#3f6fa3'], [141, '#3f7a56'], [168, '#cf7d63']]) { H(x - 0.25, x + 0.25, -17.9, -16.4, c); s.circle(X(x), Y(-16.2), 0.14 * k + 1, '#8a6248'); }
  }
  for (const [x, c] of [[37, '#3f6fa3'], [55, '#cf7d63'], [58, '#3f7a56'], [71, '#3f6fa3'], [108, '#cf7d63'], [145, '#3f7a56']]) { H(x - 0.25, x + 0.25, 0, 1.5, c); s.circle(X(x), Y(1.65), 0.14 * k + 1, '#8a6248'); }
  return Y;
}
const frame = (s, Y0) => ({ y: (z) => Y0 - z * k, R: (a, b, c, d, col, st, sw, op) => s.rect(X(a), Y0 - d * k, (b - a) * k, (d - c) * k, col, st, sw, op) });

{ // ---- 1. the street ----
  const s = sheet(1760, 1450, 'A full-size town centre, on the street', 'One of two on every ring, beside six small ones. The front half stands today; the back half, marked "planned", is not built. Three shafts come up from the level below.'), Y0 = 1100, { y, R } = frame(s, Y0);
  R(-8, 176, 0, 110, LOOK.grass); R(-8, 176, -8, 0, LOOK.path); for (const a of [-6, 68, 142]) R(a, a + 6, 0, 110, LOOK.path);
  R(148, 176, 0, 55, '#e6efd6', LINE); R(148, 176, 55, 110, '#e6efd6', LINE); for (const z of [0, 55]) { R(152, 172, z + 6, z + 18, LOOK.room, INK); for (let i = 0; i < 6; i++) R(152, 172, z + 23 + i * 4.6, z + 25.4 + i * 4.6, '#8fbf63'); s.label(X(162), y(z + 11.5), 'A home', 15); }
  R(34, 68, 0, 55, LOOK.pave, LINE);
  { const [a, b, c, d] = [46.5, 65.5, 3, 52]; R(a, b, c, d, '#141c3a', '#c9a33b', 3); for (let i = 1; i < 36; i++) s.line(X(a + (b - a) * i / 36), y(c), X(a + (b - a) * i / 36), y(d), '#33406e', 0.8); for (let i = 0; i < 21; i++) s.line(X(a), y(c + (d - c) * i / 21), X(b), y(c + (d - c) * i / 21), '#c9a33b', 1); for (let i = 0; i < 700; i++) { const r = (m) => { const v = Math.sin((i + 1) * m) * 43758.5; return v - Math.floor(v); }; s.circle(X(a + 0.3 + r(12.9) * (b - a - 0.6)), y(c + 0.3 + r(78.2) * (d - c - 0.6)), 1.3, r(3.7) < 0.7 ? '#ffffff' : '#f0a53a'); } s.label(X((a + b) / 2), y(28), 'The floor map', 17, 'the whole ring'); }
  for (const z of [6, 32, 46]) tree(s, X(38), y(z), 2);
  for (const o of C.street) { if (['square', 'arcade', 'yard', 'ramp-square', 'ramp-mall'].includes(o.id)) continue; const wide = o.opening; R(o.x0, o.x1, o.z0, o.z1, wide ? '#cfe3ec' : o.plan ? LOOK.plan : LOOK.room, wide ? NEW : o.plan ? '#9aa0a8' : INK, wide ? 3 : 1.5); if (!wide) s.label(X((o.x0 + o.x1) / 2), y((o.z0 + o.z1) / 2), o.name, 17, o.id.endsWith('-2') ? 'planned, two storeys' : o.plan ? 'planned' : ''); }
  R(104, 112, 0, 110, LOOK.path, LINE); for (let i = 0; i < 9; i++) tree(s, X(108), y((i < 4 ? 6 : 16) + i * 11.5), 1.5); s.label(X(108), y(23), 'The mall', 17); R(136, 142, 0, 110, LOOK.path, LINE); { const o = C.street.find((q) => q.id === 'barracks-head'); R(o.x0, o.x1, o.z0, o.z1, '#cfe3ec', NEW, 3); }
  { const o = C.street.find((q) => q.id === 'ramp-mall'); R(o.x0, o.x1, o.z0, o.z1, '#c8c2b4', SOFT); R(113, 117, 60, 67, '#cfe3ec', NEW, 3); const q = C.street.find((v) => v.id === 'ramp-square'); R(q.x0, q.x1, q.z0, q.z1, '#c8c2b4', SOFT); for (const b of [26, 44]) R(135.6, 136.2, b, b + 2.4, '#8a5a32'); }
  R(34, 142, 54.6, 55.4, '#8a8f97'); s.text(X(23), y(56.5), 'ramps and steps, 2 m up', 14, { fill: SOFT }); s.text(X(139), y(92), 'Service yard', 14, { turn: -90, fill: SOFT });
  s.text(X(58), y(-5.2), 'MAIN STREET', 17, { bold: true, fill: SOFT }); s.text(X(71), y(80), 'STREET 19', 15, { bold: true, fill: SOFT, turn: -90 }); s.text(X(145), y(80), 'STREET 20', 15, { bold: true, fill: SOFT, turn: -90 });
  s.label(X(24), y(9), 'Down to the trams', 15, 'two lifts and a stair, there today'); s.line(X(33.4), y(9.6), X(39.5), y(13), NEW, 2); s.label(X(127), y(38), 'Down to the barracks', 15, 'two lifts and a stair, new'); s.label(X(122), y(71), 'Goods lift', 15, 'new'); s.text(X(134.6), y(49), 'goods door', 13, { anchor: 'end', fill: SOFT }); s.text(X(134.6), y(23.2), 'goods door', 13, { anchor: 'end', fill: SOFT });
  bar(s, X(-8), 1192, k, 20); s.text(X(20), 1206, 'Toward the stern is to the right.', 15, { anchor: 'start', fill: SOFT });
  s.text(X(-8), 1262, 'Cut through, looking round the ring', 18, { anchor: 'start', bold: true }); const Y = cut(s, 1390, 7.5, -5); s.text(X(20), Y(-3.2), 'soil and deck, 5 m', 15); s.label(X(17), Y(1.2), 'Town hall', 15); s.label(X(89), Y(1.5), 'Shops', 15); s.label(X(124), Y(1.5), 'Market', 15); s.label(X(162), Y(1.2), 'A home', 15); s.text(X(58), Y(-3.2), 'the square', 15);
  s.save('centre-street.svg');
}
{ // ---- 2. the level below ----
  const s = sheet(1760, 1600, 'Under the town centre, 18 m down', "The visitors' hangar and the barracks lie on either side of the arrivals hall. The tram station stays where it is, with a stand for cabs beside it.");
  const Y0 = 1100, { y, R } = frame(s, Y0), L0 = (x, z, t, note) => s.label(X(x), y(z), t, 16, note);
  R(-8, 176, -8, 110, '#f2f0ea'); R(-8, 176, -8, 0, '#c9cdd3'); R(-8, 176, -5.9, -5.7, '#7b8087'); R(-8, 176, -4.4, -4.2, '#7b8087'); R(23.5, 41.5, -6.4, -3.7, LOOK.tram, INK);
  for (const o of C.below) { if (o.id === 'barracks' || o.id === 'walk') continue; const c = o.id.startsWith('berth') ? LOOK.berth : o.id.startsWith('refuge') ? LOOK.refuge : { 'round-line': '#dcdfe3', shelter: '#f3ecdc', 'road-20': '#cdd0d2', 'road-19': '#cdd0d2', 'road-18': '#cdd0d2', cabs: '#e6e2ee', passage: LOOK.walk, machines: '#dfe1e4', 'stop-2': LOOK.platform }[o.id] || LOOK[o.id]; R(o.x0, o.x1, o.z0, o.z1, c, ['lane', 'road-20', 'road-19', 'road-18', 'passage', 'round-line'].includes(o.id) ? 'none' : '#9aa0a8', 1); }
  for (const [a, b] of [[43.5, 46.5], [54.5, 57.5]]) R(a, b, 8.5, 46, LOOK.platform, SOFT); for (const x of [47.4, 48.8, 51.4, 52.8]) R(x - 0.08, x + 0.08, -4, 110, '#7b8087'); R(46.9, 49.45, 10, 45, LOOK.tram, INK); R(50.9, 53.45, 62, 97, LOOK.tram, INK);
  R(43.5, 117.2, 0.5, 7.5, LOOK.walk, '#a58f5e', 1); for (let i = 0; i < 4; i++) R(91.6 + i * 1.9, 92.6 + i * 1.9, 0.9, 7.1, '#ffffff'); for (let i = 0; i < 4; i++) R(47.1 + i * 2, 48.2 + i * 2, 0.9, 7.1, '#ffffff'); R(57.5, 91.2, 7.4, 7.7, '#8fc1d6');
  C.berths.forEach((b, i) => { if (i === 2) return; craft(s, X((b.x0 + b.x1) / 2), y((b.z0 + b.z1) / 2), k * [1, 0.72, 1, 0.85][i], ['#b9c6d2', '#d8b48c', '', '#c9b9cf'][i], Math.PI / 2); });
  { const b = C.berths[2], m = (b.z0 + b.z1) / 2, L = (C.LANE[0] + C.LANE[1]) / 2; craft(s, X(L), y(m), k, '#eceff2', Math.PI / 2); for (const [x0, z0, x1, z1, p] of [[67, m - 6, 74.5, m - 6, `M${X(73.4)} ${y(m - 6) - 7}L${X(74.7)} ${y(m - 6)}L${X(73.4)} ${y(m - 6) + 7}`], [L, m + 10.6, L, 86.4, `M${X(L) - 7} ${y(85.2)}L${X(L)} ${y(86.6)}L${X(L) + 7} ${y(85.2)}`]]) { s.line(X(x0), y(z0), X(x1), y(z1), NEW, 3); s.path(p, NEW, 3); } }
  { const o = C.lock; R(o.x0, o.x1, o.z0, o.z1, LOOK.lock, INK, 3); { const m = (o.x0 + o.x1) / 2; R(m - 7.8, m + 7.8, 88.2, 109.4, 'none', NEW, 2); s.line(X(m), y(88.2), X(m), y(109.4), NEW, 1.5); craft(s, X(m), y(98.8), k, '#e9d3c4', Math.PI / 2); s.label(X(m), y(99), 'The lock', 17, 'its floor opens onto space'); } }
  const st = storey(s, 'ground', X(C.barracks.dx), Y0 - 55 * k, k, false, false); void st;
  for (const [x, z0, z1] of [[43.35, -8, 110], [98.5, -8, 110], [117.5, 0, 110], [172.5, 0, 110], [24.5, 0, 110], [-8, 0, 110]]) R(x - 0.2, x + 0.2, z0, z1, LOOK.wall); for (const [x, list] of Object.entries(C.doors)) for (const [z0, z1] of list) R(+x - 0.45, +x + 0.45, z0, z1, LOOK.walk);
  R(98.7, 117.3, 0.5, 7.5, LOOK.walk, '#a58f5e', 1);
  { const o = C.below.find((q) => q.id === 'station'); R(39.8, 42.9, 10.1, 21.4, LOOK.shaft, NEW, 3); void o; } { const b = C.barracks.dx; R(b + 22.6, b + 25.8, 29.6, 42.9, LOOK.shaft, NEW, 3); R(113, 117, 60, 67, LOOK.shaft, NEW, 3); }
  for (const [x, z] of [[104, 11], [104, 14.5], [111, 11], [111, 14.5]]) R(x - 2, x + 2, z - 0.45, z + 0.45, '#cf7d63'); R(101, 104.5, 18, 18.8, '#c9ab84', INK);
  for (let i = 0; i < 25; i++) { const a = 119.5 + (i % 5) * 8.9, z = 60 + Math.floor(i / 5) * 9.6; R(a, a + 7, z, z + 6.4, '#e4d8bd', '#b9a97f'); for (let j = 0; j < 5; j++) for (const q of [0.4, 3.6]) R(a + 0.5 + j * 1.3, a + 1.4 + j * 1.3, z + q, z + q + 2, '#6f97bb'); }
  C.cabBays.forEach((b, i) => { if (i % 5 === 3) return; R(b.x, b.x + b.long, b.z + 0.3, b.z + 0.3 + b.wide, '#7a6aa8', INK, 1); }); L0(33.9, 68, 'Cabs', 'planned');
  const L = (x, z, t, note, size = 16) => s.label(X(x), y(z), t, size, note);
  L(33.6, 5.6, 'Central station', 'there today'); L(50.5, 54, 'Round tram', 'planned'); L(65.5, 57.6, 'Visitors\' hangar', 'four berths'); L(82.6, 28, 'Lane', 'flat movers carry the craft'); L(65, 99, 'Pumps, air'); L(108, 15.6, 'Arrivals hall'); L(105.6, 30.5, 'Refuges', 'four, for 36 each'); L(107, 63.5, 'Goods lift', '', 14); L(108, 48, 'Stores'); L(108, 82, "Goods yard", 'for the mall'); L(67, 4.6, 'The walk to the barracks', '', 15); L(125.5, 43, 'Studio', '36 people'); L(157, 43, 'Studio', '36 people'); L(125.5, 15, 'Mess hall'); L(157, 14, 'Lounge'); L(141.4, 50, 'Garden', 'under lamps'); L(137.8, 27.6, 'Lifts, stair', '', 14); L(141, 84, 'Shelter for 500', "in an emergency; the homes' craft otherwise");
  s.text(X(94.9), y(36), 'ROAD', 15, { bold: true, fill: SOFT, turn: -90 }); s.text(X(168.8), y(36), 'ROAD', 15, { bold: true, fill: SOFT, turn: -90 }); s.text(X(-6), y(-3.2), 'Tram under Main Street', 16, { anchor: 'start', bold: true, fill: SOFT }); s.text(X(4), y(60), "The homes' craft", 16, { fill: SOFT }); s.text(X(4), y(57.4), '(the next hangar)', 14, { fill: SOFT }); s.text(X(20.9), y(66), 'ROAD', 15, { bold: true, fill: SOFT, turn: -90 });
  bar(s, X(-8), 1192, k, 20); s.text(X(20), 1206, 'Orange: the three shafts to the street, and the hatch to space.', 15, { anchor: 'start', fill: SOFT });
  s.text(X(-8), 1262, 'Cut through both levels, looking round the ring', 18, { anchor: 'start', bold: true }); const Y = cut(s, 1370, 7.5, -20.85); s.text(X(12), Y(-3.2), 'soil and deck, 5 m', 15); s.text(X(12), Y(-11), "the homes' hangar", 15, { fill: SOFT }); s.label(X(35.5), Y(-15.4), 'Station', 14); s.label(X(50.4), Y(-11.5), 'Round tram', 14); s.label(X(65.6), Y(-9), "Visitors' hangar", 15); s.label(X(82), Y(-12), 'The lock, behind the lane', 15); s.label(X(105.6), Y(-13), 'Refuges', 14); s.label(X(144.8), Y(-8.2), 'The barracks', 15); s.label(X(56), Y(2.6), 'The square', 15); s.label(X(89), Y(1.5), 'The mall', 15); s.text(X(84), Y(-22.9), 'space', 16, { fill: SOFT }); s.text(X(17), Y(1.2), 'Town hall', 15);
  s.save('centre-below.svg');
}
{ // ---- 3. the ring, and the way in ----
  const s = sheet(1760, 980, 'Eight town centres on every ring, and how a visitor comes in', 'A small craft is caught by an arm under the town centre. Everything larger docks at the still disc and its people ride a lift and a tram.');
  const cx = 480, cy = 540, r = 330, at = (deg, q = r) => [cx + q * Math.sin(deg * Math.PI / 180), cy + q * Math.cos(deg * Math.PI / 180)], arc = (a, b, q) => { const [x0, y0] = at(a, q), [x1, y1] = at(b, q); return `M${x0} ${y0}A${q} ${q} 0 ${Math.abs(b - a) > 180 ? 1 : 0} ${b > a ? 0 : 1} ${x1} ${y1}`; };
  s.circle(cx, cy, r + 8, '#6b7078'); s.circle(cx, cy, r, '#dfeacb'); s.circle(cx, cy, r - 14, '#f6f8f2'); for (let i = 0; i < 16; i++) { const [a, b] = at(i * 22.5, 12), [c, d] = at(i * 22.5, r - 12); s.line(a, b, c, d, '#d5d9dd', 1.5); } s.circle(cx, cy, 12, '#9aa0a8');
  { const each = 360 / C.CENTRES; s.path(arc(180 + 5, 180 + each - 4, r - 40), '#4f7f9b', 3); const [x, z] = at(180 + each / 2, r - 92); s.label(x, z, `${f(C.apart)} m`, 18, 'from each to the next'); }
  for (let i = 0; i < C.CENTRES; i++) { if (i % (C.CENTRES / 2) === 0) continue; const [x, z] = at(i * 360 / C.CENTRES, r - 3); s.circle(x, z, 10, INK); s.circle(x, z, 8, NEW); } { const [x, z] = at(270, r - 112); s.label(x, z, 'Six smaller ones', 17, 'square, town hall, shops'); }
  for (const [d, t, dy] of [[0, 'First centre, on Main Street', -72], [180, 'Second full-size centre', -34]]) { const [x, z] = at(d, r - 3); s.rect(x - 15, z - 10, 30, 20, NEW, INK); s.label(at(d, r - 3)[0], z + dy, t, 17); }
  { const [x, z] = at(0, r + 11); s.path(`M${x - 400} ${z}L${x - 22} ${z}`, NEW, 4); s.path(`M${x - 40} ${z - 9}L${x - 18} ${z}L${x - 40} ${z + 9}`, NEW, 4); s.text(x - 400, z + 26, '1. A craft flies level with the hull, at the ring\'s own speed: 153 m a second', 16, { anchor: 'start', fill: NEW }); }
  { const [a, b] = at(40, 14), [c, d] = at(40, r - 16); s.path(`M${a} ${b}L${c} ${d}`, '#3f6fa3', 4); s.path(arc(40, 5, r - 20), '#3f6fa3', 4); s.label((a + c) / 2 + 40, (b + d) / 2, '2. Lift from the still middle', 16, 'then the tram to the square'); }
  { const [x, z] = at(140, r + 30), [a, b] = at(151, r + 30); s.path(arc(150, 122, r + 30), SOFT, 3); s.path(`M${a + 14} ${b - 10}L${a} ${b}L${a + 18} ${b + 5}`, SOFT, 3); s.text(x + 20, z - 6, `the ring turns once in ${f(C.T)} seconds`, 15, { anchor: 'start', fill: SOFT }); }
  // the lock, cut through along the ring, so a craft flies from left to right with it
  const K = 8.2, LX = 1300, Q = (h) => 352 - h * K, U = (a) => LX + a * K, H = (a, b, h0, h1, c, st, sw) => s.rect(U(a), Q(h1), (b - a) * K, (h1 - h0) * K, c, st, sw), top = -2.35 - 8, i = C.lock.inside;   // heights above the hangar's floor
  s.text(U(-34), 122, '1. The lock, cut through', 18, { anchor: 'start', bold: true });
  H(-34, 40, 13, 18, LOOK.deck); H(-34, 40, -2, 0, '#d6d3cc'); H(-34, 40, -2.35, -2, LOOK.hull); H(-11.2, 11.2, 0, 12.6, INK); H(-10.6, 10.6, 0, 12, '#f8e6da'); H(-10.6, 10.6, 0, 7.8, '#e8b99c', '#8a5a40', 1.5); H(-10.6, 10.6, -2.35, 0, BACK); H(11.2, 11.9, 0, 6.2, '#8a8f97', INK); side(s, U(28), Q(0), K, '#b9c6d2'); H(15, 15.4, 0, 1.7, '#3f6fa3');
  s.text(U(-33), Q(-5.4), 'The hatch\'s two halves stand', 14, { anchor: 'start', fill: SOFT }); s.text(U(-33), Q(-7.5), 'up along the lock\'s sides', 14, { anchor: 'start', fill: SOFT });
  for (const t of [3, 2, 1]) { const h = top - C.gapAt(t), x = U(C.ahead(t)); side(s, x, Q(h - 5.1), K, '#dfe3e7', 0.5); s.text(x + 11.5 * K, Q(h - 2.8), `${t} second${t > 1 ? 's' : ''} before`, 16, { anchor: 'start', fill: SOFT }); s.text(x + 11.5 * K, Q(h - 2.8) + 19, `${f(C.gapAt(t))} m below`, 15, { anchor: 'start', fill: SOFT }); }
  side(s, U(0), Q(top - 5.1), K, '#e2a27c'); for (let n = 0; n < 5; n++) { const a = 12 - n * 4.4, w = 1.1 - n * 0.16; H(-w, w, Math.max(a - 5.2, top + 0.4), a, n % 2 ? '#8d939b' : '#6b6f76', INK, 1); } H(-4, 4, top - 0.1, top + 0.5, '#39424c');
  s.text(U(12), Q(top - 0.6), 'The arm takes it at the top of its rise,', 16, { anchor: 'start', bold: true }); s.text(U(12), Q(top - 3), 'where it stands still for a moment', 16, { anchor: 'start', bold: true });
  s.text(U(14), Q(8.8), 'Lane, 13 m high', 15, { anchor: 'start' }); s.text(U(-33), Q(14.9), 'deck and soil, then the square above', 15, { anchor: 'start' }); s.text(U(-33), Q(6.4), 'the air is pumped', 14, { anchor: 'start', fill: SOFT }); s.text(U(-33), Q(4.3), 'out before the', 14, { anchor: 'start', fill: SOFT }); s.text(U(-33), Q(2.2), 'floor opens', 14, { anchor: 'start', fill: SOFT });
  s.text(U(-33), Q(-30), 'A craft that misses', 15, { anchor: 'start', fill: SOFT }); s.text(U(-33), Q(-32.4), 'falls away from the', 15, { anchor: 'start', fill: SOFT }); s.text(U(-33), Q(-34.8), 'ship, into open space', 15, { anchor: 'start', fill: SOFT });
  s.save('eight-centres-and-the-way-in.svg');
}
{ // ---- 4. how long the trip takes from every home: the floor unrolled, one panel a plan ----
  const T = require('./trips.js'), STEPS = ['#cce3fd', '#9dc8f7', '#6aabf1', '#2370cd', '#1757ac', '#0e3d7e'], W = 1580, m = W / T.ROUND, H = T.PAIRS * T.PAIR * m, gap = 92;
  const PLANS = [['2', 'tram', 'Two centres, by tram: the plan until today'], ['8', 'tram', 'Eight centres, by tram'], ['8', 'ebike', 'Eight centres, by electric bicycle']];
  const s = sheet(1760, 236 + PLANS.length * (H + gap), 'How long it takes to reach a town centre, from every home on a ring', 'Each strip is one ring\'s whole floor laid out flat: 14.6 km round, 2.7 km along the ship. Its two short ends join. A cab from under your house takes about as long as the bicycle.');
  STEPS.forEach((c, i) => { s.rect(90 + i * 118, 118, 118, 16, c); s.text(90 + i * 118 + 59, 154, i < 5 ? `${i * 5} to ${i * 5 + 5}` : 'over 25', 15, { fill: SOFT }); }); s.text(90 + 6 * 118 + 22, 132, 'minutes, door to door', 15, { anchor: 'start', fill: SOFT });
  PLANS.forEach(([n, way, name], j) => {
    const y0 = 246 + j * (H + gap), at = T.SETS[n], r = T.look(way, at), rows = new Map(); for (const h of T.homes) { if (!rows.has(h.x)) rows.set(h.x, []); rows.get(h.x).push([h.z, Math.min(5, Math.floor(T.WAYS[way].go(h.x, h.z, at) / 5 - 1e-9))]); }
    s.text(90, y0 - 16, name, 20, { anchor: 'start', bold: true }); s.text(90 + W, y0 - 16, `longest ${f(r.max)} minutes, average ${f(r.mean)}`, 18, { anchor: 'end' });
    // Main Street stands a quarter of the way in, so no centre is cut in two by the strip's ends
    const px = (z) => 90 + ((z + T.ROUND / 8 / 2) % T.ROUND) * m, half = T.PAIRS * T.PAIR / 2;
    for (const [x, list] of rows) { const a = Math.max(-half, x - T.PAIR / 2), b = Math.min(half, x + T.PAIR / 2); list.sort((p, q) => px(p[0]) - px(q[0])); let from = 90; list.forEach(([z, step], i) => { const next = list[i + 1]; if (next && next[1] === step) return; const to = next ? (px(z) + px(next[0])) / 2 : 90 + W; s.rect(from, y0 + (a + half) * m, to - from + 0.4, (b - a) * m + 0.4, STEPS[step]); from = to; }); }
    for (const l of at) { const cx = px(l * T.PATH); s.circle(cx, y0 + H / 2, 9, '#ffffff'); s.circle(cx, y0 + H / 2, 7, NEW); }
    if (!j) s.text(px(0), y0 + H + 24, 'Main Street', 15, { fill: SOFT });
  });
  s.circle(1330, 126, 9, '#ffffff'); s.circle(1330, 126, 7, NEW); s.text(1346, 132, 'a town centre', 15, { anchor: 'start', fill: SOFT });
  s.save('minutes-to-a-centre.svg');
}
