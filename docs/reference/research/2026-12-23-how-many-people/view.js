// view.js: plain scale pictures of the barracks (barracks.js), to judge by eye until the ship itself draws it.
// Run: node view.js <over|studio|garden> <width in pixels> <out.png>. A few seconds each.
// The walls, bunks, tables, beds and people-sized things are the right size. The colours, trees, crops and light are stand-ins,
// and the ship's glass roof is left out. "over" takes the roofs off: upstairs on the left, the ground floor on the right.
const fs = require('fs'), zlib = require('zlib'), B = require('./barracks.js');
const [, , VIEW, Wd, OUT] = process.argv, SS = 2, W = +Wd * SS, H = Math.round(+Wd * 9 / 16) * SS, rad = Math.PI / 180;
const cam = { over: { p: [-17, 47, -31], to: [34, 0, 26], fov: 50 }, studio: { p: [59.9, 1.8, 49.4], to: [50.2, 0.95, 41], fov: 80 }, garden: { p: [35.4, 2.0, 5.5], to: [32.9, 2.3, 30], fov: 80 } }[VIEW], BELOW = B.BELOW, E = B.E;
if (BELOW) { if (VIEW === 'over') { cam.p = [-15, 44, -27]; cam.to = [29, 0, 26]; } if (VIEW === 'studio') { cam.p[0] += E - 48; cam.to[0] += E - 48; } if (VIEW === 'garden') { cam.p = [28.6, 1.9, 1]; cam.to = [27.6, 3.6, 30]; } }
const sub = (a, b) => a.map((v, i) => v - b[i]), dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], unit = (a) => { const l = Math.hypot(...a); return a.map((v) => v / l); };
// World: x along the ship, y up, z round it. Main Street (z 0) is nearest in every picture.
const F = unit(sub(cam.to, cam.p)), X = unit(cross([0, 1, 0], F)), U = cross(F, X), fpx = W / 2 / Math.tan(cam.fov / 2 * rad), SUN = unit([-0.45, 1.25, -0.6]);
const zb = new Float32Array(W * H), rgb = new Float32Array(W * H * 3), nor = new Float32Array(W * H * 3), glassy = [];
const SM = 2600, smap = new Float32Array(SM * SM).fill(-1e9), smk = SM / 150, sx = (p) => [(p[0] - p[1] * SUN[0] / SUN[1] + 40) * smk, (p[2] - p[1] * SUN[2] / SUN[1] + 45) * smk, p[1]];   // the light's own picture: how high the thing that shades each spot stands
function fill([a, b, c], w, h, put) {
  const ar = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]); if (Math.abs(ar) < 1e-6) return;
  const x0 = Math.max(0, Math.ceil(Math.min(a[0], b[0], c[0]) - 0.5)), x1 = Math.min(w - 1, Math.floor(Math.max(a[0], b[0], c[0]) - 0.5)), y0 = Math.max(0, Math.ceil(Math.min(a[1], b[1], c[1]) - 0.5)), y1 = Math.min(h - 1, Math.floor(Math.max(a[1], b[1], c[1]) - 0.5));
  for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) {
    const px = x + 0.5 - a[0], py = y + 0.5 - a[1], u = (px * (c[1] - a[1]) - py * (c[0] - a[0])) / ar, v = ((b[0] - a[0]) * py - (b[1] - a[1]) * px) / ar;
    if (u >= 0 && v >= 0 && u + v <= 1) put(y * w + x, a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2]));
  }
}
function tri(a, b, c, col, glass, casts = true) {
  let n = unit(cross(sub(b, a), sub(c, a))); if (dot(n, sub(cam.p, a)) < 0) n = n.map((v) => -v);
  if (casts && !glass) fill([a, b, c].map(sx), SM, SM, (i, y) => { if (y > smap[i]) smap[i] = y; });
  let q = [a, b, c].map((v) => { const d = sub(v, cam.p); return [dot(d, X), dot(d, U), dot(d, F)]; }); const N = 0.05;
  if (q.some((v) => v[2] < N)) { const o = []; q.forEach((p, i) => { const r = q[(i + 1) % 3]; if (p[2] >= N) o.push(p); if ((p[2] >= N) !== (r[2] >= N)) { const k = (N - p[2]) / (r[2] - p[2]); o.push(p.map((v, j) => v + k * (r[j] - v))); } }); q = o; }
  if (q.length < 3) return;
  const s = q.map((v) => [W / 2 + v[0] / v[2] * fpx, H / 2 - v[1] / v[2] * fpx, 1 / v[2]]);
  for (let i = 1; i + 1 < s.length; i++) { if (glass) { glassy.push([[s[0], s[i], s[i + 1]], col]); continue; } fill([s[0], s[i], s[i + 1]], W, H, (k, z) => { if (z <= zb[k]) return; zb[k] = z; for (let j = 0; j < 3; j++) { rgb[3 * k + j] = col[j]; nor[3 * k + j] = n[j]; } }); }
}
const quad = (a, b, c, d, col, g, s) => { tri(a, b, c, col, g, s); tri(a, c, d, col, g, s); };
function cube(x0, x1, y0, y1, z0, z1, col, g, s) { const v = (i, j, k) => [i ? x1 : x0, j ? y1 : y0, k ? z1 : z0]; for (const f of [[[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0]], [[0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]], [[0, 0, 0], [0, 0, 1], [0, 1, 1], [0, 1, 0]], [[1, 0, 0], [1, 0, 1], [1, 1, 1], [1, 1, 0]], [[0, 1, 0], [1, 1, 0], [1, 1, 1], [0, 1, 1]], [[0, 0, 0], [1, 0, 0], [1, 0, 1], [0, 0, 1]]]) quad(...f.map((q) => v(...q)), col, g, s); }
function ball(x, y, z, r, col, seed, n = 12) { const pt = (i, j) => { const t = i / n * Math.PI, p = j / (n * 2) * 2 * Math.PI, w = r * (1 + 0.13 * Math.sin(7 * p + seed) * Math.sin(5 * t + seed)); return [x + w * Math.sin(t) * Math.cos(p), y + w * Math.cos(t), z + w * Math.sin(t) * Math.sin(p)]; }; for (let i = 0; i < n; i++) for (let j = 0; j < 2 * n; j++) quad(pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1), col); }
function pole(x, z, r, y0, y1, col, n = 16) { for (let i = 0; i < n; i++) { const p = (k) => [x + r * Math.cos(k / n * 2 * Math.PI), z + r * Math.sin(k / n * 2 * Math.PI)], [a, b] = p(i), [c, d] = p(i + 1); quad([a, y0, b], [c, y0, d], [c, y1, d], [a, y1, b], col); tri([x, y1, z], [a, y1, b], [c, y1, d], col); } }
const lin = (r, g, b) => [r, g, b].map((v) => (v / 255) ** 2.2);
const C = { wall: lin(226, 218, 200), screen: lin(188, 150, 108), bed: lin(92, 128, 160), post: lin(80, 72, 64), locker: lin(120, 146, 134), desk: lin(176, 134, 92), counter: lin(196, 176, 150), table: lin(170, 122, 78), bench: lin(150, 106, 68), leg: lin(96, 78, 60), sofa: lin(188, 96, 74), shelf: lin(138, 100, 66), white: lin(240, 240, 238), tray: lin(170, 200, 210), stair: lin(150, 144, 136), lift: lin(130, 138, 146), steel: lin(168, 174, 180), rail: lin(110, 92, 74), planter: lin(96, 144, 70), soil: lin(134, 104, 72), crop: lin(98, 150, 62), glass: lin(168, 208, 214) };
const FLOOR = { Studio: lin(196, 164, 126), Washing: lin(176, 196, 200), Welcome: lin(200, 186, 160), Landing: lin(200, 186, 160), Terrace: lin(186, 178, 164), Kitchen: lin(196, 196, 190), 'Mess hall': lin(190, 156, 118), Workshop: lin(170, 168, 162), Lounge: lin(168, 128, 116), 'Sick room': lin(196, 210, 204), 'Quiet room': lin(150, 160, 178), Passage: lin(200, 186, 160), Lift: lin(150, 150, 150), Stair: lin(170, 166, 160) };
const BLANKET = [lin(92, 128, 160), lin(170, 96, 84), lin(110, 140, 96), lin(196, 160, 90), lin(130, 104, 146)], LEAF = [lin(70, 122, 54), lin(88, 134, 58), lin(60, 108, 60)], CROP = [lin(98, 150, 62), lin(76, 132, 66), lin(140, 160, 74), lin(110, 140, 90)];
const over = VIEW === 'over', left = (o) => o.x1 <= 20.5;                // the wing drawn with its upper floor on
const shows = (o) => o.level === 'garden' || (over ? (left(o) ? true : o.level === 'ground') : VIEW === 'studio' ? o.level === 'ground' : true);
const lamps = [], stars = [];                                           // drawn at their own brightness, at the end
// ---- the ground: two streets, Main Street, the plots next door, the garden ----
const grass = lin(122, 160, 82), path = lin(214, 206, 194), y0 = (o) => o.level === 'upper' ? B.UP : 0;
const flat = (x0, x1, z0, z1, y, col) => { const nx = Math.ceil((x1 - x0) / 8), nz = Math.ceil((z1 - z0) / 8); for (let i = 0; i < nx; i++) for (let j = 0; j < nz; j++) { const a = x0 + (x1 - x0) * i / nx, b = x0 + (x1 - x0) * (i + 1) / nx, c = z0 + (z1 - z0) * j / nz, d = z0 + (z1 - z0) * (j + 1) / nz; quad([a, y, c], [b, y, c], [b, y, d], [a, y, d], col, false, false); } };
if (BELOW) { const steel = lin(150, 152, 156); flat(-60, 130, -60, 130, -0.02, steel); flat(20, E, 0, 55, 0, grass); flat(26.3, 29.4, 0, 55, 0.01, path); flat(20, E, 22.6, 24.4, 0.012, path); flat(29.6, 34, 33, 39.2, 0.012, path); flat(25.2, 26.4, 31, 35, 0.012, path); flat(51.9, 59, -20, 110, 0.01, lin(120, 122, 126));
  cube(59, 59.4, 0, over ? 4 : 13, -20, 110, C.wall); if (!over) { cube(3.6, 4, 0, 13, -20, 110, C.wall); cube(4, 59, 13, 13.4, -20, 110, lin(206, 206, 204)); cube(4, 59, 0, 13, 110, 110.4, C.wall); for (let i = 0; i < 5; i++) for (let j = 0; j < 12; j++) lamps.push([21 + i * 2.9, 23.2 + i * 2.9, 12.7, 1 + j * 4.6, 4.6 + j * 4.6]); } }
if (!BELOW) { flat(-60, 130, -60, 130, -0.02, path); flat(0, 68, 0, 55, 0, grass); flat(0, 68, 55.4, 120, 0, grass); flat(-60, -6, 0, 120, 0, lin(206, 196, 178)); flat(74, 130, 0, 120, 0, grass); flat(-60, 130, -60, -8, 0, grass);
flat(32, 36, 0, 42, 0.01, path); flat(20.2, 32, 22.6, 24.4, 0.012, path); flat(36, 47.8, 22.4, 24.4, 0.012, path); flat(37.6, 43.8, 32.6, 39.4, 0.012, path); flat(27.8, 32, 31, 35, 0.012, path); flat(64, 68, 22.4, 24.6, 0.012, path); flat(0, 4, 22.4, 24.6, 0.012, path); }
if (!over && !BELOW) for (const [x0, x1, z0, z1, h] of [[-38, -6, 0, 52, 4.5], [76, 102, 34, 42, 3]]) cube(x0, x1, 0, h, z0, z1, C.wall);   // the mall across the street, a home the other way
for (const r of B.rooms) { if (!shows(r) || !FLOOR[r.name]) continue; if (r.level === 'upper' && r.name !== 'Terrace') cube(r.x0, r.x1, B.UP - 0.5, B.UP, r.z0, r.z1, FLOOR[r.name]); else if (r.level === 'upper') cube(r.x0, r.x1, B.UP - 0.5, B.UP, r.z0, r.z1, FLOOR[r.name]); else flat(r.x0, r.x1, r.z0, r.z1, 0.02, FLOOR[r.name]); }
B.boxes.forEach((o, i) => {
  if (!shows(o)) return; const y = y0(o), cut = over && ['wall', 'glass', 'screen', 'locker'].includes(o.kind) && o.level !== 'garden' && (o.level === 'upper' || !left(o)) ? 1.9 : 99;
  if (over && left(o) && o.level === 'ground' && !['wall', 'glass'].includes(o.kind)) return;
  if (o.h0 >= cut) return; let col = C[o.kind]; if (o.kind === 'bed') col = BLANKET[i % 5]; if (o.kind === 'crop') col = CROP[Math.floor(o.z0 * 3 + o.x0) % 4];
  if (BELOW && o.kind === 'glass') { cube(o.x0, o.x1, y + o.h0, y + Math.min(o.h1, cut), o.z0, o.z1, lin(10, 14, 30)); if (cut === 99) stars.push([o, y]); return; }
  cube(o.x0, o.x1, y + o.h0, y + Math.min(o.h1, cut), o.z0, o.z1, col, o.kind === 'glass');
  if (o.kind === 'bed') { const w = Math.abs(o.x1 - o.x0) > 1.5; if (w) { const wallSide = [15, 0].some(() => (o.x0 > E ? o.x0 - E < 8 : 20 - o.x1 < 8)); const near = o.x0 > E ? (wallSide ? o.x0 : o.x1 - 0.4) : (wallSide ? o.x1 - 0.4 : o.x0); cube(near + 0.03, near + 0.37, y + o.h1, y + o.h1 + 0.09, o.z0 + 0.15, o.z1 - 0.15, C.white); } }
});
B.trees.forEach(([x, z, r], i) => { pole(x, z, 0.13, 0, 2.4, lin(96, 74, 54), 6); ball(x, 3.2, z, r, LEAF[i % 3], i, 14); });
for (const [x, z] of B.columns) pole(x, z, 0.8, 0, over ? 9 : 27.2, lin(86, 73, 60), 24);
if (!BELOW) { const h = B.house, col = C.glass, st = C.rail; for (let k = 0; k < 4; k++) { const a = h.x0 + k * 6, m = a + 3, b = a + 6; quad([a, 3.4, h.z0], [m, 4.6, h.z0], [m, 4.6, h.z1], [a, 3.4, h.z1], col, true); quad([m, 4.6, h.z0], [b, 3.4, h.z0], [b, 3.4, h.z1], [m, 4.6, h.z1], col, true); for (const z of [h.z0, h.z1]) tri([a, 3.4, z], [m, 4.6, z], [b, 3.4, z], col, true); cube(m - 0.05, m + 0.05, 4.55, 4.65, h.z0, h.z1, st); for (let j = 0; j <= 4; j++) { const z = h.z0 + j * 3; for (const [p, q, r, s] of [[a, 3.4, m, 4.6], [m, 4.6, b, 3.4]]) quad([p, q, z - 0.04], [r, s, z - 0.04], [r, s, z + 0.04], [p, q, z + 0.04], st); } }
  for (const z of [h.z0, h.z1]) quad([h.x0, 0, z], [h.x1, 0, z], [h.x1, 3.4, z], [h.x0, 3.4, z], col, true); for (const x of [h.x0, h.x1]) quad([x, 0, h.z0], [x, 0, h.z1], [x, 3.4, h.z1], [x, 3.4, h.z0], col, true);
  for (let k = 0; k <= 8; k++) for (const z of [h.z0, h.z1]) cube(h.x0 + k * 3 - 0.05, h.x0 + k * 3 + 0.05, 0, 3.4, z - 0.05, z + 0.05, st); for (let j = 1; j < 4; j++) for (const x of [h.x0, h.x1]) cube(x - 0.05, x + 0.05, 0, 3.4, h.z0 + j * 3 - 0.05, h.z0 + j * 3 + 0.05, st); }
if (VIEW !== 'over') for (const r of B.rooms) if (r.level === (VIEW === 'studio' ? 'ground' : 'upper') && !['Terrace'].includes(r.name)) cube(r.x0, r.x1, (r.level === 'upper' ? B.UP : 0) + 3, (r.level === 'upper' ? B.UP : 0) + 3.3, r.z0, r.z1, lin(232, 226, 214));
// People, 1.7 m tall, to give the size: a body and a head.
const person = (x, z, y, c) => { const legs = lin(70, 74, 86), skin = lin(176, 130, 100); for (const s of [-0.09, 0.09]) { pole(x + s, z, 0.075, y, y + 0.82, legs, 8); pole(x + s * 2.7, z, 0.05, y + 0.78, y + 1.38, c, 8); } pole(x, z, 0.17, y + 0.8, y + 1.42, c, 12); pole(x, z, 0.055, y + 1.4, y + 1.5, skin, 8); ball(x, y + 1.59, z, 0.115, skin, 0, 10); };
const crew = [[34.8, 12, 0], [31.6, 12.3, 0], [33.4, 9.3, 0], [35.4, 27, 0], [42, 36, 0], [66.4, 24, 0], [55, 23.6, 0], [54, 9.9, 0], [51.6, 44.3, 0], [55.4, 47.2, 0], [53.2, 37.2, 0], [12.5, 45, 3.6], [11, 33, 3.6], [13, 14, 3.6], [34.4, 19, 0], [70.6, 30, 0], [-3, 20, 0], [40, -3, 0], [22, -3.4, 0]];
crew.forEach(([x0, z, y], i) => { const x = !BELOW ? x0 : x0 > 48 ? x0 + E - 48 : x0 > 20 ? 27.85 + (x0 - 34) * 0.45 : x0; if (over || y === 0) person(x, z, y, [lin(60, 90, 130), lin(170, 80, 60), lin(80, 110, 80), lin(190, 150, 70)][i % 4]); });
// ---- light: the sunline from one side, the sky from above, and the dark of corners ----
const indoor = VIEW === 'studio', out = new Float32Array(+Wd * (H / SS) * 3), at = (k) => { const x = k % W, y = (k - x) / W, d = 1 / zb[k], u = (x + 0.5 - W / 2) / fpx, v = (H / 2 - y - 0.5) / fpx; return [0, 1, 2].map((i) => cam.p[i] + d * (F[i] + X[i] * u + U[i] * v)); };
const DIRS = Array.from({ length: 14 }, (_, i) => { const a = i * 2.39996, r = Math.sqrt((i + 0.5) / 14); return [Math.cos(a) * r, Math.sin(a) * r]; });
const lit = new Float32Array(W * H * 3);
for (let k = 0; k < W * H; k++) {
  if (!zb[k]) { const v = (H / 2 - Math.floor(k / W) - 0.5) / fpx, e = Math.max(0, Math.min(1, 0.5 + v)); lit[3 * k] = 0.42 - 0.1 * e; lit[3 * k + 1] = 0.55 - 0.05 * e; lit[3 * k + 2] = 0.62 + 0.05 * e; continue; }
  const p = at(k), n = [nor[3 * k], nor[3 * k + 1], nor[3 * k + 2]], q = sx([p[0] + n[0] * 0.05, p[1] + n[1] * 0.05, p[2] + n[2] * 0.05]), i = Math.floor(q[1]) * SM + Math.floor(q[0]); let sh = 1;
  if (q[0] > 2 && q[1] > 2 && q[0] < SM - 2 && q[1] < SM - 2) { let s = 0; for (const o of [0, 1, -1, SM, -SM]) s += smap[i + o] > p[1] + 0.12 ? 0 : 1; sh = s / 5; }
  let ao = 0; const x = k % W, y = (k - x) / W, rr = Math.min(60, 0.9 * fpx * zb[k]), t = ((x * 7 + y * 13) % 16) / 16 * 6.283, ct = Math.cos(t), st = Math.sin(t);
  for (const [a, b] of DIRS) { const xx = Math.round(x + rr * (a * ct - b * st)), yy = Math.round(y + rr * (a * st + b * ct)); if (xx < 0 || yy < 0 || xx >= W || yy >= H) continue; const m = yy * W + xx; if (!zb[m]) continue; const d = sub(at(m), p), l = Math.hypot(...d), c = dot(d, n) / (l + 1e-6); if (c > 0.12) ao += (c - 0.12) / (1 + l * l * 1.2); }
  const amb = (indoor ? 0.52 + 0.16 * n[1] + 0.06 * Math.abs(n[0]) : 0.40 + 0.16 * n[1] + 0.05 * n[0]) * Math.max(0.25, 1 - 2.1 * ao / DIRS.length), sun = (indoor ? 0.55 : 0.85) * Math.max(0, dot(n, SUN)) * sh;
  lit[3 * k] = rgb[3 * k] * (amb + sun * 1.04); lit[3 * k + 1] = rgb[3 * k + 1] * (amb + sun); lit[3 * k + 2] = rgb[3 * k + 2] * (amb * 1.05 + sun * 0.93);
}
// The lamps, and what the window screens show: stars, and the edge of the Earth across the lower part of some.
{ const put = (a, b, c, d, col) => { for (const t of [[a, b, c], [a, c, d]]) { let q = t.map((v) => { const e = sub(v, cam.p); return [dot(e, X), dot(e, U), dot(e, F)]; }); if (q.some((v) => v[2] < 0.05)) continue; fill(q.map((v) => [W / 2 + v[0] / v[2] * fpx, H / 2 - v[1] / v[2] * fpx, 1 / v[2]]), W, H, (k, z) => { if (z < zb[k] * 0.9999) return; for (let j = 0; j < 3; j++) lit[3 * k + j] = col[j]; }); } };
  for (const [x0, x1, y, z0, z1] of lamps) put([x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1], [1.6, 1.5, 1.25]);
  stars.forEach(([o, y], n) => { const long = o.x1 - o.x0 > o.z1 - o.z0, len = long ? o.x1 - o.x0 : o.z1 - o.z0, hi = o.h1 - o.h0, on = (s, h, w, col) => { for (const side of [0, 1]) { const f = side ? 0.012 : -0.012, p = (ds, dh) => long ? [o.x0 + s + ds, y + o.h0 + h + dh, (side ? o.z1 : o.z0) + f] : [(side ? o.x1 : o.x0) + f, y + o.h0 + h + dh, o.z0 + s + ds]; put(p(0, 0), p(w, 0), p(w, w), p(0, w), col); } };
    const earth = n % 5 === 0, edge = (s) => hi * (0.36 - 0.16 * (2 * s / len - 0.7) ** 2), c = len / 90; if (earth) for (let i = 0; i < 90; i++) for (let h = 0; h < edge(i * c); h += c) { const g = Math.max(0, 1 - (edge(i * c) - h) / (0.1 * hi)); on(i * c, h, c * 1.03, [0.03 + 0.3 * g * g, 0.1 + 0.42 * g * g, 0.3 + 0.6 * g]); }
    for (let i = 0; i < 34; i++) { const r = (m) => { const v = Math.sin((i + 1) * m + n * 7.7) * 43758.5; return v - Math.floor(v); }, h = r(78.2) * hi; if (earth && h < hi * 0.4) continue; const b = 0.4 + r(3.3) * 0.9; on(r(12.9) * (len - 0.02), h * 0.98, 0.008 + 0.014 * r(5.1), [b, b, b * 1.05]); } }); }
for (const [t, col] of glassy) fill(t, W, H, (k, z) => { if (z <= zb[k]) return; for (let j = 0; j < 3; j++) lit[3 * k + j] = lit[3 * k + j] * 0.84 + col[j] * 0.13; });
for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) { const o = (Math.floor(y / SS) * +Wd + Math.floor(x / SS)) * 3; for (let j = 0; j < 3; j++) out[o + j] += lit[3 * (y * W + x) + j] / SS / SS; }
const w = +Wd, hh = H / SS, img = Buffer.alloc((w * 3 + 1) * hh);
for (let y = 0; y < hh; y++) for (let i = 0; i < w * 3; i++) { let v = out[y * w * 3 + i] * 1.3; v = v * (2.51 * v + 0.03) / (v * (2.43 * v + 0.59) + 0.14); img[y * (w * 3 + 1) + 1 + i] = Math.round(255 * Math.min(1, Math.max(0, v)) ** (1 / 2.2)); }
const cT = Array.from({ length: 256 }, (_, k) => { let c = k; for (let i = 0; i < 8; i++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0; }), crc = (b) => { let c = ~0 >>> 0; for (const x of b) c = cT[(c ^ x) & 255] ^ (c >>> 8); return ~c >>> 0; };
const chunk = (t, d) => { const o = Buffer.alloc(12 + d.length); o.writeUInt32BE(d.length, 0); o.write(t, 4, 'ascii'); d.copy(o, 8); o.writeUInt32BE(crc(o.subarray(4, 8 + d.length)), 8 + d.length); return o; }, ih = Buffer.alloc(13); ih.writeUInt32BE(w, 0); ih.writeUInt32BE(hh, 4); ih[8] = 8; ih[9] = 2;
fs.writeFileSync(OUT, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ih), chunk('IDAT', zlib.deflateSync(img)), chunk('IEND', Buffer.alloc(0))])); console.log(OUT);
