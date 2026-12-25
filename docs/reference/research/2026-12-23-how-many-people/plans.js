// plans.js: the barracks (barracks.js) drawn flat and to scale, the shelter hall under its street, and how many people the
// ship's stores feed for how long (capacity.js). Run: node plans.js <folder>: four .svg files, at once.
const fs = require('fs'), path = require('path'), B = require('./barracks.js'), dir = process.argv[2] || '.', E = B.E, C2 = E + 8;
const INK = '#23262b', SOFT = '#5d6470', LINE = '#c9cdd3', BACK = '#fbfaf7';
const FILL = { wall: '#3a3f47', glass: '#8fc1d6', screen: '#b08a5a', bed: '#6f97bb', locker: '#8aa79a', desk: '#d3b48c', counter: '#c9ab84', table: '#c08a55', bench: '#d9b78f', sofa: '#cf7d63', shelf: '#9c7449', white: '#ffffff', tray: '#bfe0ea', stair: '#d6d3cc', lift: '#a9b1ba', steel: '#b9c0c6', rail: '#7b6a58', planter: '#a9cf8a', soil: '#c7a276', crop: '#8fbf63' };
const ROOM = { Studio: '#f3e6d2', Washing: '#dbeaee', Welcome: '#efe7d8', Landing: '#efe7d8', Terrace: '#ebe8e0', Kitchen: '#eceae4', 'Mess hall': '#f1e2cd', Workshop: '#e6e5e1', Lounge: '#f0ddd6', 'Sick room': '#e1ece6', 'Quiet room': '#dfe3ee', Passage: '#efe7d8', Lift: '#e4e4e4', Stair: '#eeece6', 'The garden': '#e3efd4', Greenhouse: '#d9ecdf', Down: '#d0d3d8', Up: '#d0d3d8' };
const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;'), n2 = (v) => +v.toFixed(2);
function sheet(w, h, title, sub) {
  const o = [`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${h}" width="${w}" height="${h}" font-family="Arial, Segoe UI, sans-serif">`, `<rect width="${w}" height="${h}" fill="${BACK}"/>`];
  const s = {
    rect: (x, y, a, b, fill, stroke = 'none', sw = 1, op = 1) => o.push(`<rect x="${n2(x)}" y="${n2(y)}" width="${n2(a)}" height="${n2(b)}" fill="${fill}" stroke="${stroke}" stroke-width="${sw}" fill-opacity="${op}"/>`),
    line: (a, b, c, d, stroke = SOFT, sw = 1, dash = '') => o.push(`<line x1="${n2(a)}" y1="${n2(b)}" x2="${n2(c)}" y2="${n2(d)}" stroke="${stroke}" stroke-width="${sw}"${dash ? ` stroke-dasharray="${dash}"` : ''}/>`),
    circle: (x, y, r, fill, stroke = 'none', op = 1) => o.push(`<circle cx="${n2(x)}" cy="${n2(y)}" r="${n2(r)}" fill="${fill}" stroke="${stroke}" fill-opacity="${op}"/>`),
    text: (x, y, t, size = 14, o2 = {}) => o.push(`<text x="${n2(x)}" y="${n2(y)}" font-size="${size}" fill="${o2.fill || INK}" text-anchor="${o2.anchor || 'middle'}"${o2.bold ? ' font-weight="600"' : ''}${o2.turn ? ` transform="rotate(${o2.turn} ${n2(x)} ${n2(y)})"` : ''}>${esc(t)}</text>`),
    label: (x, y, t, size, note) => { const wd = Math.max(t.length * size * 0.56, (note || '').length * (size - 3) * 0.52) + 10; s.rect(x - wd / 2, y - size, wd, size * (note ? 2.25 : 1.45), BACK, 'none', 1, 0.86); s.text(x, y, t, size, { bold: true }); if (note) s.text(x, y + size * 0.98, note, size - 3, { fill: SOFT }); },
    path: (d, stroke, sw, fill = 'none') => o.push(`<path d="${d}" stroke="${stroke}" stroke-width="${sw}" fill="${fill}"/>`),
    raw: (t) => o.push(t),
    save: (name) => { o.push('</svg>'); fs.writeFileSync(path.join(dir, name), o.join('\n')); console.log(name); },
  };
  s.text(28, 38, title, 24, { anchor: 'start', bold: true }); s.text(28, 60, sub, 14, { anchor: 'start', fill: SOFT });
  return s;
}
const bar = (s, x, y, k, m) => { s.rect(x, y, m * k, 5, INK); s.text(x + m * k / 2, y + 20, `${m} m`, 13); };
// One storey of the place: x to the right, away from Main Street upward.
function storey(s, level, X0, Y0, k, big, words = true) {
  const x = (v) => X0 + v * k, y = (v) => Y0 + (55 - v) * k;
  const R = (a, b, c, d, f, st, sw) => s.rect(x(a), y(d), (b - a) * k, (d - c) * k, f, st, sw);
  B.BELOW ? (R(4, 51.7, 0, 55, '#f2efe8', LINE), R(51.7, 59, 0, 55, '#dcdcda')) : R(0, 68, 0, 55, level === 'ground' ? '#eef3e4' : '#f3f3f0', LINE);
  const mine = (o) => o.level === level || (level === 'ground' && o.level === 'garden');
  for (const r of B.rooms) if (mine(r)) R(r.x0, r.x1, r.z0, r.z1, ROOM[r.name] || '#eee');
  if (level === 'ground' && B.BELOW) for (const p of [[26.3, 29.4, 0, 55], [20, E, 22.6, 24.4], [29.6, 34, 33, 39.2], [25.8, 26.4, 31, 35]]) R(...p, '#efece4');
  else if (level === 'ground') { R(32, 36, 0, 42, '#efece4'); for (const p of [[20, 32, 22.6, 24.4], [36, 48, 22.4, 24.4], [37.6, 43.8, 32.6, 39.4], [27.8, 32, 31, 35], [64, 68, 22.4, 24.6], [0, 4, 22.4, 24.6]]) R(...p, '#efece4'); }
  for (const o of B.boxes) if (mine(o) && !(o.kind === 'wall' && o.h0 > 2) && !['post', 'leg'].includes(o.kind)) R(o.x0, o.x1, o.z0, o.z1, FILL[o.kind] || '#999', ['bed', 'table', 'soil', 'white', 'locker', 'counter', 'sofa'].includes(o.kind) ? '#6b6f76' : 'none', 0.5);
  if (level === 'ground') {
    if (!B.BELOW) { s.rect(x(B.house.x0), y(B.house.z1), 24 * k, 12 * k, 'none', '#4e7d8c', 2); R(33, 35, 41.85, 42.15, '#efece4'); }
    for (const [a, b, r] of B.trees) s.circle(x(a), y(b), r * k, '#6fa04d', '#4d7a34', 0.55);
    for (const [a, b] of B.columns) s.circle(x(a), y(b), 0.8 * k, '#4b3f35');
    R(B.down.x0, B.down.x1, B.down.z0, B.down.z1, '#b9bec6', INK, 1);
  }
  if (!words) return { x, y };
  const t = big ? 15 : 12, L = (a, b, w, note) => s.label(x(a), y(b), w, t, note);
  for (const [cx, seat] of [[12, 1], [C2, -1]]) { L(cx, 43.7, 'Studio', '36 people'); L(cx + seat * 3.4, 28.6, 'Washing'); L(cx, 23.2, level === 'ground' ? 'Welcome' : 'Landing'); }
  if (level === 'ground') { L(12, 14.6, 'Mess hall', '144 seats'); L(12, 6.3, 'Kitchen'); L(C2, 6.4, 'Workshop'); L(E + 5, 14.6, 'Lounge'); L(E + 12.6, 12.8, 'Sick room'); L(E + 12.6, 18.6, 'Quiet room'); if (B.BELOW) { L(27.85, 48, 'Garden, under lamps'); L(27.85, 14.5, 'Garden beds'); L(31.8, 36, 'Tables'); L(24.2, 33.6, 'Up', 'lifts, stair'); } else { L(34, 48, 'Greenhouse'); L(41.5, 16.5, 'Garden beds'); L(26.5, 14.5, 'Garden beds'); L(41.1, 36, 'Tables', 'under fruit trees'); L(26.2, 33.6, 'Down', 'lifts, stair'); } }
  else for (const cx of [12, 56]) L(cx, 12.5, 'Terrace');
  return { x, y };
}
module.exports = { sheet, storey, bar, FILL, ROOM, INK, SOFT, LINE, BACK };   // ../2026-12-23-town-centres/sheets.js draws with these
if (require.main !== module) return;
if (B.BELOW) { // ---- the same barracks in the hangar, and a cut through the deck to show where it stands ----
  const k = 17, s = sheet(1500, 1090, 'The barracks below, in the hangar under the street beside the mall', '144 people in the same four studios, two of them upstairs. The windows in the outside walls are screens that show space.');
  const { x, y } = storey(s, 'ground', 0, 90, k, true); s.rect(x(4) - 3, y(55), 6, 55 * k, FILL.wall); s.rect(x(59) - 3, y(55), 6, 55 * k, FILL.wall);
  for (const [v, a, b] of [[4, 22.7, 24.3], [4, 3, 5], [59, 22, 25], [59, 41, 43]]) s.rect(x(v) - 4, y(b), 8, (b - a) * k, BACK);
  s.text(x(55.4), y(27.5), "THE HALL'S ROAD, KEPT CLEAR", 14, { bold: true, fill: SOFT, turn: -90 }); bar(s, 68, 1046, k, 10); s.text(270, 1056, 'The next hangar round the ring is the shelter for 500 people.', 14, { anchor: 'start', fill: SOFT });
  const q = 7, X0 = 1065, Y0 = 330, u = (v) => X0 + v * q, w = (h) => Y0 - h * q, H = (a, b, h0, h1, c, st) => s.rect(u(a), w(h1), (b - a) * q, (h1 - h0) * q, c, st);   // the cut: metres along the ship and up from the street
  s.text(u(0), w(14) - 6, 'Cut through, looking round the ring', 15, { anchor: 'start', bold: true });
  H(-1, 57, -5, 0, '#cfcac0'); H(-1, 57, -18.6, -18, '#8a8f97'); H(0, 0.6, -18, -5, FILL.wall); H(54.4, 55, -18, -5, FILL.wall); H(47.7, 54.4, -18, -17.7, '#9aa0a8');
  H(-1, 24.5, 0, 6, '#d9d2c4', LINE); s.text(u(11.7), w(2.2), 'The mall', 14); H(30.5, 57, 0, 3, '#d9d2c4', LINE); s.text(u(43.7), w(0.7), 'A home', 14); s.text(u(27.5), w(8), 'street', 13, { fill: SOFT }); s.line(u(27.5), w(7.4), u(27.5), w(0.4), SOFT);
  for (const a of [0.6, 31.7]) { H(a, a + 15.6, -18, -11, '#f3e6d2', '#6b6f76'); s.line(u(a), w(-14.4), u(a + 15.6), w(-14.4), '#6b6f76', 1.5); for (const h of [-16.7, -13.1]) for (let i = 0; i < 4; i++) H(a + 1.5 + i * 3.6, a + 3.6 + i * 3.6, h, h + 1.4, '#1c2a4a'); }
  for (let i = 0; i < 5; i++) H(17.4 + i * 2.7, 19.6 + i * 2.7, -5.7, -5.2, '#ffe9a8', '#c9a33b'); for (const a of [25.6]) H(a, a + 4.2, -18, -17.3, FILL.crop); H(18.6, 21.8, -18, 3, '#b9bec6', '#6b6f76');
  s.text(u(27.5), w(-22), '55 m of hangar, 13 m high, 18 m under the street', 14, { fill: SOFT });
  const T = (i, t, bold) => s.text(X0 - 7, 560 + i * 24, t, 15, { anchor: 'start', bold, fill: bold ? INK : SOFT });
  ['What is different from the one on the street', 'It takes no plot, so every plot stays a home.', 'No roof column stands in it.', 'The refuges are on the same floor.', 'The garden is under half the size, under lamps.', 'No daylight: the lifts come up in the mall.', 'One home parks its craft in the next hangar.', 'Craft cannot pass it: they go round the other way.'].forEach((t, i) => T(i, t, i === 0));
  s.save('barracks-underground.svg');
  process.exit(0);
}
{ // ---- 1. the ground floor ----
  const k = 19, s = sheet(1400, 1240, 'The barracks, ground floor', '144 people in four big studios round a garden. It fills the pair of plots just past the mall, on Main Street: 68 x 55 m.');
  const { x, y } = storey(s, 'ground', 54, 96, k, true);
  s.text(x(34), y(0) + 24, 'MAIN STREET', 15, { bold: true, fill: SOFT }); s.text(x(68) + 26, y(23), 'STREET', 14, { bold: true, fill: SOFT, turn: 90 }); s.text(x(0) - 14, y(27), 'STREET, AND THE MALL ACROSS IT', 14, { bold: true, fill: SOFT, turn: -90 });
  bar(s, 54, 1180, k, 10); s.circle(300, 1183, 0.8 * k * 0.6, '#4b3f35'); s.text(320, 1188, 'a roof column, if the roof with a vault over each street is chosen; a tree if not', 14, { anchor: 'start', fill: SOFT });
  s.text(54, 1224, 'Each bunk is two high, with a curtain, a locker and a small desk for each pair. Each studio has its own kitchen corner, washing room and two ways out.', 14, { anchor: 'start', fill: SOFT });
  s.save('barracks-ground.svg');
}
{ // ---- 2. upstairs, and below ----
  const k = 10, s = sheet(1500, 760, 'The barracks, upstairs and below', 'Left: two more studios, each with a terrace on the roof of the hall below. Right: 18 m down, the first shelter hall and the refuges.');
  storey(s, 'upper', 28, 90, k, false); s.text(28 + 340, 664, 'UPSTAIRS', 14, { bold: true, fill: SOFT });
  const X0 = 790, x = (v) => X0 + (v + 30.5) * k * 0.94, y = (v) => 90 + (55 - v) * k, R = (a, b, c, d, f, st = 'none', sw = 1) => s.rect(x(a), y(d), (b - a) * k * 0.94, (d - c) * k, f, st, sw);
  R(24.5, 43.5, 0, 55, '#ececea', LINE); R(-30.5, 24.5, 0, 55, '#f2efe8', LINE);
  for (const r of B.refuges) { R(r.x0, r.x1, r.z0, r.z1, '#f6d9a8', '#7a5a24', 3); s.text(x((r.x0 + r.x1) / 2), y((r.z0 + r.z1) / 2) + 5, 'Refuge, 36', 13, { bold: true }); }
  R(B.down.x0, B.down.x1, B.down.z0, B.down.z1, '#b9bec6', INK); s.text(x(26.6), y(33.2), 'Lifts, stair', 11, { turn: -90 });
  R(25.3, 42.7, 3, 19, '#e2dccf', LINE); s.label(x(34), y(11), 'Stores', 13, 'food, bedding, tools'); R(25.3, 42.7, 44, 53, '#dfe7ea', LINE); s.label(x(34), y(48.6), 'Water, air, power', 13);
  hall(s, x, (v) => y(v), -30.5, k * 0.94, k, 11); for (const [v, gaps] of [[-30.5, [[26.8, 28.2]]], [24.5, [[22, 25], [41, 43]]]]) { s.rect(x(v) - 2, y(55), 4, 55 * k, FILL.wall); for (const [a, b] of gaps) s.rect(x(v) - 2.5, y(b), 5, (b - a) * k, BACK); }
  s.text(x(34), 664, 'WORKS STRIP', 14, { bold: true, fill: SOFT }); s.text(x(-3), 664, 'THE HANGAR UNDER THE STREET, AS A SHELTER', 14, { bold: true, fill: SOFT });
  bar(s, 28, 700, k, 10); s.text(160, 712, 'No home stands over this hangar, only the barracks and the mall, so no home pod needs it and it can always be ready.', 14, { anchor: 'start', fill: SOFT });
  s.save('barracks-upstairs-and-below.svg');
}
function hall(s, x, y, at, kx, kz, size, big) {                         // 500 people in one hangar, 55 x 55 m
  const R = (a, b, c, d, f, st = 'none', sw = 0.6) => s.rect(x(at + a), y(d), (b - a) * kx, (d - c) * kz, f, st, sw);
  R(0, 6, 0, 26.7, '#dbeaee', LINE); R(0, 6, 28.3, 44, '#e1ece6', LINE); R(0, 6, 44, 55, '#e2dccf', LINE); R(7.5, 47.7, 0, 8.6, '#f1e2cd', LINE); R(47.7, 55, 0, 55, '#dcdcda');
  // The bays stand in pairs, back to back, so each opens on a lane 1.5 m wide or on the hall's road.
  const A = [7.5, 16.44, 23.88, 32.82, 40.26], Zs = [8.6, 18.78, 27.46, 37.64, 46.32];
  A.forEach((a, i) => Zs.forEach((c) => { const right = i === 2 || i === 4; R(a, a + 7.44, c, c + 8.68, '#f6efe2', '#b08a5a', 0.8); R(right ? a + 7.34 : a - 0.1, right ? a + 7.54 : a + 0.1, c + 3.6, c + 5.1, '#f2efe8'); for (let p = 0; p < 5; p++) for (let q = 0; q < 4; q++) { const w = 1.2 + p * 1.24, at0 = right ? a + 7.44 - w - 0.8 : a + w; R(at0, at0 + 0.8, c + 0.2 + q * 2.12, c + 2.1 + q * 2.12, FILL.bed, 'none'); } }));
  for (let i = 0; i < 7; i++) for (let j = 0; j < 3; j++) R(8.4 + i * 5.6, 8.4 + i * 5.6 + 4.8, 1.2 + j * 2.6, 2.1 + j * 2.6, FILL.table, 'none');
  for (let i = 0; i < 25; i++) { const big = i > 22, c = i > 22 ? 22.4 + (i - 23) * 2.1 : 0.2 + i * 0.96; R(0.1, big ? 2.3 : 1.6, c, c + (big ? 2 : 0.92), '#ffffff', '#6b6f76'); } for (let i = 0; i < 12; i++) R(4.6, 5.9, 0.2 + i * 1.05, 1.2 + i * 1.05, FILL.tray, '#6b6f76'); for (let i = 0; i < 25; i++) R(5.3, 5.85, 13.2 + i * 0.52, 13.64 + i * 0.52, '#ffffff', '#6b6f76');   // two toilets are wide enough for a wheelchair
  for (let i = 0; i < 10; i++) R(i % 2 ? 3.7 : 0.4, i % 2 ? 5.6 : 2.3, 29 + Math.floor(i / 2) * 3.1, 28.9 + Math.floor(i / 2) * 3.1, '#e59c86', '#6b6f76');
  if (!big) { s.label(x(at + 27.6), y(29), '500 people', 14, 'in 25 bays of 20 beds'); return; }
  const L = (a, b, t, n) => s.label(x(at + a), y(b), t, size, n);
  L(23.88, 32, '25 bays of 20 beds', 'screens 2 m high round each'); L(27.6, 4.2, 'Tables: 250 seats, two sittings'); s.text(x(at + 51.4), y(27.5), "THE HALL'S ROAD, KEPT CLEAR", 15, { bold: true, fill: SOFT, turn: -90 });
}
{ // ---- 3. the shelter hall ----
  const k = 17, s = sheet(1330, 1080, 'A hangar as a shelter: 500 people', 'One 55 x 55 m hangar. 3.7 m2 of bed space each, a toilet for every 20, two sittings a meal, fresh air at 4 m3 a second.');
  const x = (v) => 355 + v * k, y = (v) => 90 + (55 - v) * k; s.rect(x(0), y(55), 55 * k, 55 * k, '#f2efe8', INK, 3); hall(s, x, y, 0, k, k, 16, true); for (const [v, gaps] of [[0, [[26.8, 28.2]]], [55, [[22, 25], [41, 43]]]]) for (const [a, b] of gaps) s.rect(x(v) - 3, y(b), 6, (b - a) * k, BACK);
  const key = [[14, '25 toilets, 12 showers, 25 basins', 'along the wall where the drains are'], [35, 'First aid, 10 beds', ''], [49, 'Front desk, food and bedding', ''], [27.5, 'Doors in both fire walls', 'at most 40 m apart, as planned']];
  for (const [z, t, n] of key) { s.line(x(0) - 24, y(z), x(0) - 6, y(z), SOFT, 1); s.text(x(0) - 30, y(z) + 5, t, 15, { anchor: 'end', bold: true }); if (n) s.text(x(0) - 30, y(z) + 24, n, 13, { anchor: 'end', fill: SOFT }); }
  bar(s, 355, 1046, k, 10); s.text(555, 1056, '34 of these in each ring would hold everyone from the other ring.', 15, { anchor: 'start' });
  s.save('shelter-hall.svg');
}
{ // ---- 4. how many for how long: one line, so it is named where it runs and needs no key ----
  const { feeds, most, homes, foodDay } = require('./capacity.js'), W = 1100, H = 640, s = sheet(W, H, 'How many people the ship can feed, and for how long', "A year of dry food in every home, shared at 2,100 kcal a day, with what the gardens grow today. Everyone aboard is counted.");
  const L = 96, Rr = 1060, Tt = 100, Bb = 560, x = (d) => L + (d - 5) / 175 * (Rr - L), y = (p) => Bb - p / 1.8e6 * (Bb - Tt), f = (v) => v.toLocaleString('en-US');
  for (const p of [0, 0.5e6, 1e6, 1.5e6]) { s.line(L, y(p), Rr, y(p), p ? '#e4e4e0' : SOFT, 1); s.text(L - 10, y(p) + 5, p ? `${p / 1e6} million` : '0', 13, { anchor: 'end', fill: SOFT }); }
  for (const d of [9, 30, 60, 90, 120, 150, 180]) { s.line(x(d), Bb, x(d), Bb + 6, SOFT); s.text(x(d), Bb + 24, f(d), 13, { fill: SOFT }); } s.text((L + Rr) / 2, Bb + 50, 'days', 13, { fill: SOFT });
  let d = ''; for (let t = 9; t <= 180; t += 0.5) d += `${d ? 'L' : 'M'}${n2(x(t))} ${n2(y(Math.min(most, feeds(t))))}`; s.path(d, '#2a78d6', 2.5);
  for (const [t, words, dx, dy] of [[9, `${f(Math.round(most / 1e5) / 10)} million for 9 days, the most the homes' toilets serve at one for 50`, 16, 4], [30, `${f(Math.round(feeds(30) / 5e3) * 5e3)} for 30 days`, 16, -4], [90, `${f(Math.round(feeds(90) / 5e3) * 5e3)} for 90 days`, -30, 26], [120, `${f(Math.round(feeds(120) / 5e3) * 5e3)} for 120 days: long enough to bring in a new harvest`, 8, -40]]) { const px = x(t), py = y(Math.min(most, feeds(t))); if (dy < -20) s.line(px, py - 7, px, py + dy + 6, SOFT); s.circle(px, py, 5, '#2a78d6', BACK); s.text(px + (dy < -20 ? 0 : dx), py + dy + (dy > 0 ? 1 : 0), words, 15, { anchor: t === 120 ? 'middle' : 'start' }); }
  s.line(x(14), y(homes * 40), x(foodDay), y(homes * 40), INK, 1.5, '6 4'); s.text(x(foodDay) + 10, y(homes * 40) - 6, 'from two weeks on, one toilet for 20: more than 660,000 people need field toilets', 13, { anchor: 'start', fill: SOFT });
  s.line(L, y(33154), Rr, y(33154), INK, 1.5, '6 4'); s.text(Rr, y(33154) - 7, 'the crew, 33,154', 13, { anchor: 'end' });
  s.save('food-and-days.svg');
}
