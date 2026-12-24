// draw.js (2026-12-23): plain scale drawings of the two roofs of README.md, to judge by eye until the ship itself draws both.
// Run: node draw.js <view 1-5> <A|B> <width in pixels> <out.png>. A: a vault over every third street, as now. B: a vault over each street.
// Views: 1 a street, 2 a garden, 3 a cross path near the open end, 4 over the homes, 5 a street between A's columns.
// The homes, gardens, light and planet are stand-ins; the roof, gutters, columns, plots and streets are to scale. About 15 s a picture.
const fs = require('fs'), zlib = require('zlib'), os = require('os'); try { os.setPriority(0, os.constants.priority.PRIORITY_BELOW_NORMAL); } catch (e) {}
const [, , VIEW, ROOF, Wd, OUT] = process.argv, SS = 2, W = +Wd * SS, H = Math.round(+Wd * 9 / 16) * SS;
const R = 2286, SPRING = 30, HALF = 1335, PAIR = 74, BLOCK = 228, PLOT = 55, NB = 63, rad = Math.PI / 180, mod = (a, n) => ((a % n) + n) % n;
const A = ROOF === 'A', span = A ? 222 : 74, rise = A ? 36 : 18.5, first = A ? -1110 : -1295, last = -first, BAR = A ? 0.37 : 0.18, COLR = A ? 1.0 : 0.8;
const Rv = (span * span / 4 + rise * rise) / (2 * rise);
const roofH = (x) => { let a, b; if (x < first) { a = -HALF; b = first; } else if (x >= last) { a = last; b = HALF; } else { a = first + Math.floor((x - first) / span) * span; b = a + span; } const w = (b - a) / 2, u = x - (a + b) / 2; return u * u >= w * w ? SPRING : SPRING + Math.sqrt((Rv - rise) ** 2 + w * w - u * u) - (Rv - rise); };   // the last vault too pulls along the ring as hard as its neighbour
const views = { 1: { x: 1.9, s: 20, h: 1.7, yaw: 90, pitch: 14, fov: 80 }, 2: { x: 12, s: 17, h: 1.7, yaw: 12, pitch: 19, fov: 80 }, 3: { x: 1335 - 300, s: 224, h: 1.7, yaw: 0, pitch: 18, fov: 80 }, 5: { x: 75.9, s: 20, h: 1.7, yaw: 90, pitch: 14, fov: 80 }, 4: { x: -62, s: -60, h: 25, yaw: 40, pitch: -10, fov: 80 } };
const cam = views[VIEW], th0 = cam.s / R;
const world = (x, s, h) => { const r = R - h, a = s / R; return [x, r * Math.sin(a), -r * Math.cos(a)]; };
const P0 = world(cam.x, cam.s, cam.h), al = [1, 0, 0], ro = [0, Math.cos(th0), Math.sin(th0)], up = [0, -Math.sin(th0), Math.cos(th0)];
const mix = (p, q, r) => [0, 1, 2].map((i) => al[i] * p + ro[i] * q + up[i] * r);
const cy = Math.cos(cam.yaw * rad), sy = Math.sin(cam.yaw * rad), cp = Math.cos(cam.pitch * rad), sp = Math.sin(cam.pitch * rad);
const F = mix(cy * cp, sy * cp, sp), X = mix(-sy, cy, 0).map((v) => -v), U = mix(-cy * sp, -sy * sp, cp), tan = Math.tan(cam.fov / 2 * rad), fpx = W / 2 / tan;
const SUN = (() => { const v = [0.40, 0.28, 0.87], l = Math.hypot(...v); return v.map((a) => a / l); })();
// ---- triangles, kept flat ----
const zb = new Float32Array(W * H), rgb = new Float32Array(W * H * 3), kind = new Uint8Array(W * H);    // zb holds 1 / depth
const SM = 2400, SR = 240, smap = new Float32Array(SM * SM);                                             // the light's own picture: how high the thing that shades each spot stands
const sx0 = cam.x - SR, ss0 = cam.s - SR, smk = SM / (2 * SR);
function shadeTri(a, b, c) { const q = [a, b, c].map(([x, s, h]) => [(x - h * SUN[0] / SUN[2] - sx0) * smk, (s - h * SUN[1] / SUN[2] - ss0) * smk, h]); fill(q, SM, SM, (i, h) => { if (h > smap[i]) smap[i] = h; }); }
function fill(q, w, h, put) { const [a, b, c] = q, ar = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]); if (Math.abs(ar) < 1e-6) return;
  const x0 = Math.max(0, Math.ceil(Math.min(a[0], b[0], c[0]) - 0.5)), x1 = Math.min(w - 1, Math.floor(Math.max(a[0], b[0], c[0]) - 0.5)), y0 = Math.max(0, Math.ceil(Math.min(a[1], b[1], c[1]) - 0.5)), y1 = Math.min(h - 1, Math.floor(Math.max(a[1], b[1], c[1]) - 0.5));
  for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) { const px = x + 0.5, py = y + 0.5, u = ((px - a[0]) * (c[1] - a[1]) - (py - a[1]) * (c[0] - a[0])) / ar, v = ((b[0] - a[0]) * (py - a[1]) - (b[1] - a[1]) * (px - a[0])) / ar; if (u < 0 || v < 0 || u + v > 1) continue; put(y * w + x, a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2]), x, y); } }
function tri(a, b, c, col, glass, shade) {
  if (shade !== false && Math.abs(a[0] - cam.x) < SR + 60 && Math.abs(a[1] - cam.s) < SR + 60 && !glass) shadeTri(a, b, c);
  let q = [a, b, c].map((v) => { const p = world(...v), d = [p[0] - P0[0], p[1] - P0[1], p[2] - P0[2]]; return [d[0] * X[0] + d[1] * X[1] + d[2] * X[2], d[0] * U[0] + d[1] * U[1] + d[2] * U[2], d[0] * F[0] + d[1] * F[1] + d[2] * F[2]]; });
  const N = 0.08; if (q.every((v) => v[2] < N)) return; if (q.some((v) => v[2] < N)) { const o = []; for (let i = 0; i < 3; i++) { const p = q[i], r = q[(i + 1) % 3]; if (p[2] >= N) o.push(p); if ((p[2] >= N) !== (r[2] >= N)) { const k = (N - p[2]) / (r[2] - p[2]); o.push(p.map((v, j) => v + k * (r[j] - v))); } } q = o; }
  const e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]], e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]]; let n = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]]; const nl = Math.hypot(...n) || 1; n = n.map((v) => v / nl);
  const toCam = (cam.x - a[0]) * n[0] + (cam.s - a[1]) * n[1] + (cam.h - a[2]) * n[2]; if (toCam < 0) n = n.map((v) => -v);
  const lit = 0.40 + 0.10 * n[2], sun = 0.80 * Math.max(0, n[0] * SUN[0] + n[1] * SUN[1] + n[2] * SUN[2]);
  const s = q.map((v) => [W / 2 + v[0] / v[2] * fpx, H / 2 - v[1] / v[2] * fpx, 1 / v[2]]);
  for (let i = 1; i + 1 < s.length; i++) fill([s[0], s[i], s[i + 1]], W, H, (k, z, x, y) => { if (z <= zb[k]) return; if (glass && ((x >> 0) + (y >> 0)) % 2) return; zb[k] = z; kind[k] = 1; rgb[3 * k] = col[0]; rgb[3 * k + 1] = col[1]; rgb[3 * k + 2] = col[2]; LIT[k] = lit; SUNL[k] = sun; });
}
const LIT = new Float32Array(W * H), SUNL = new Float32Array(W * H);
const lin = (r, g, b) => [r, g, b].map((v) => (v / 255) ** 2.2);
const C = { steel: lin(86, 73, 60), dark: lin(58, 50, 42), wall: [lin(222, 210, 188), lin(204, 212, 212), lin(214, 188, 160), lin(190, 200, 180)], roof: [lin(134, 78, 60), lin(92, 100, 112), lin(120, 98, 74)], glass: lin(168, 208, 214), fence: lin(130, 100, 70), trunk: lin(96, 74, 54), leaf: [lin(70, 122, 54), lin(88, 134, 58), lin(60, 108, 60)], bed: lin(134, 104, 72), crop: lin(98, 150, 62), door: lin(80, 62, 50), win: lin(84, 110, 128) };
const quad = (a, b, c, d, col, g, sh) => { tri(a, b, c, col, g, sh); tri(a, c, d, col, g, sh); };
function box(x0, x1, s0, s1, h0, h1, col, g) { const v = (i, j, k) => [i ? x1 : x0, j ? s1 : s0, k ? h1 : h0]; quad(v(0, 0, 0), v(1, 0, 0), v(1, 0, 1), v(0, 0, 1), col, g); quad(v(0, 1, 0), v(1, 1, 0), v(1, 1, 1), v(0, 1, 1), col, g); quad(v(0, 0, 0), v(0, 1, 0), v(0, 1, 1), v(0, 0, 1), col, g); quad(v(1, 0, 0), v(1, 1, 0), v(1, 1, 1), v(1, 0, 1), col, g); quad(v(0, 0, 1), v(1, 0, 1), v(1, 1, 1), v(0, 1, 1), col, g); }
function tube(x, s, r, h0, h1, k, col) { for (let i = 0; i < k; i++) { const a = i / k * 2 * Math.PI, b = (i + 1) / k * 2 * Math.PI; quad([x + r * Math.cos(a), s + r * Math.sin(a), h0], [x + r * Math.cos(b), s + r * Math.sin(b), h0], [x + r * Math.cos(b), s + r * Math.sin(b), h1], [x + r * Math.cos(a), s + r * Math.sin(a), h1], col); } }
function ball(x, s, h, r, n, col, seed) { const pt = (i, j) => { const t = i / n * Math.PI, p = j / (n * 2) * 2 * Math.PI, w = r * (1 + 0.13 * Math.sin(7 * p + seed) * Math.sin(5 * t + seed)); return [x + w * Math.sin(t) * Math.cos(p), s + w * Math.sin(t) * Math.sin(p), h + w * 0.86 * Math.cos(t)]; }; for (let i = 0; i < n; i++) for (let j = 0; j < 2 * n; j++) { if (i) tri(pt(i, j), pt(i + 1, j), pt(i, j + 1), col); if (i < n - 1) tri(pt(i, j + 1), pt(i + 1, j), pt(i + 1, j + 1), col); } }
// ---- what stands on the floor ----
const TREES = [[7, 6, 2.1], [7, 14, 2.4], [7, 23, 2.0], [13.5, 7, 1.9], [13.5, 24, 2.2], [30, 10, 1.6], [30, 22.5, 1.7]], NEAR = 1300;
for (let bl = -8; bl <= 8; bl++) for (let p = 0; p < 4; p++) for (let row = -17; row <= 18; row++) for (const side of [-1, 1]) {
  const mid = (row - 0) * PAIR, s0 = bl * BLOCK + p * PLOT; if (Math.abs(mid) > 1300) continue; const dist = Math.hypot(mid + side * 20 - cam.x, s0 + 27 - cam.s); if (dist > NEAR) continue;
  const g = (px) => mid + side * (3 + px), seed = mod(bl * 13 + p * 5 + row * 7 + side, 97), bx = (a, b, c, d, e, f, col, gl) => box(Math.min(g(a), g(b)), Math.max(g(a), g(b)), s0 + c, s0 + d, e, f, col, gl);
  bx(29, 33.8, 34, 42, 0, 3, C.wall[seed % 4]); const e0 = 33.6, e1 = 42.4, rc = C.roof[seed % 3], m = g(31.4), o0 = g(28.6), o1 = g(34); for (const o of [o0, o1]) quad([o, s0 + e0, 2.9], [o, s0 + e1, 2.9], [m, s0 + e1, 4.6], [m, s0 + e0, 4.6], rc); for (const e of [34, 42]) tri([g(29), s0 + e, 3], [g(33.8), s0 + e, 3], [m, s0 + e, 4.5], C.wall[seed % 4]);
  if (dist < 300) { bx(28.95, 29, 35, 36, 0, 2.1, C.door); bx(28.95, 29, 37.5, 39, 1, 2.1, C.win); bx(28.95, 29, 40, 41.4, 1, 2.1, C.win); }
  bx(21, 33.8, 42.2, 54.8, 0, 4, C.glass, true); for (let k = 0; k < 3; k++) { const a = 42.2 + k * 4.2; quad([g(21), s0 + a, 4], [g(33.8), s0 + a, 4], [g(33.8), s0 + a + 2.1, 5.05], [g(21), s0 + a + 2.1, 5.05], C.glass, true); quad([g(21), s0 + a + 4.2, 4], [g(33.8), s0 + a + 4.2, 4], [g(33.8), s0 + a + 2.1, 5.05], [g(21), s0 + a + 2.1, 5.05], C.glass, true); }
  if (dist < 260) { for (const e of [42.2, 46.4, 50.6, 54.8]) for (const f of [21, 27.4, 33.8]) bx(f - 0.05, f + 0.05, e - 0.05, e + 0.05, 0, 4, C.steel); }
  if (side > 0 || row === -17) { for (const h of [0.35, 0.85]) bx(33.97, 34.03, 0, 34, h - 0.05, h + 0.05, C.fence); if (dist < 420) for (let z = 0; z <= 34; z += 2) bx(33.95, 34.05, z - 0.05, z + 0.05, 0, 0.9, C.fence); }
  if (dist < 700) for (let k = 0; k < 4; k++) { bx(18 + k * 2.4, 19.2 + k * 2.4, 5, 29, 0, 0.4, C.bed); bx(18.1 + k * 2.4, 19.1 + k * 2.4, 5.1, 28.9, 0.4, 0.6 + 0.12 * ((seed + k) % 5), C.crop); }
  for (const [a, b, r] of TREES) { if (dist < 500) tube(g(a), s0 + b, 0.12, 0, 2.2, 5, C.trunk); ball(g(a), s0 + b, 3.1, r * 0.9, dist < 70 ? 14 : dist < 250 ? 5 : 3, C.leaf[(seed + Math.round(a + b)) % 3], seed + a); }
}
// ---- columns, gutters, the two ends ----
for (let vx = first; vx <= last; vx += span) for (let bl = 0; bl < NB; bl++) { const zs = A ? [...Array(8).keys()].map((k) => 11.75 + 28.5 * k) : [0, 1, 2, 3].flatMap((p) => [p * PLOT + 3, p * PLOT + 30.5]); for (const z of zs) { const s = bl * BLOCK + z, near = Math.hypot(vx - cam.x, mod(s - cam.s + 7182, 14364) - 7182) < 250; tube(vx, near ? cam.s + mod(s - cam.s + 7182, 14364) - 7182 : s, COLR, 0, SPRING - 2.85, near ? 20 : 6, C.steel); } }
for (let vx = first; vx <= last; vx += span) for (let k = 0; k < 1008; k++) { const a = cam.s + (k - 504) * 14.25, b = a + 14.25; for (const x of [vx - 1, vx + 1]) quad([x, a, 27.15], [x, b, 27.15], [x, b, 30], [x, a, 30], C.steel); quad([vx - 1, a, 27.15], [vx + 1, a, 27.15], [vx + 1, b, 27.15], [vx - 1, b, 27.15], C.steel); quad([vx - 1, a, 30], [vx + 1, a, 30], [vx + 1, b, 30], [vx - 1, b, 30], C.dark); }
for (let k = 0; k < 1008; k++) { const a = cam.s + (k - 504) * 14.25, b = a + 14.25; quad([-HALF, a, 0], [-HALF, b, 0], [-HALF, b, 30], [-HALF, a, 30], C.dark); for (const h of [0.4, 10, 20, 29.6]) quad([HALF, a, h - 0.4], [HALF, b, h - 0.4], [HALF, b, h + 0.4], [HALF, a, h + 0.4], C.steel, false, false); if (Math.abs(k - 504) < 90) quad([HALF, a, 0], [HALF, a + 0.5, 0], [HALF, a + 0.5, 30], [HALF, a, 30], C.steel, false, false); }
// ---- each point of the picture: floor, glass roof, the far side, the sky ----
const AVG = [0.15, 0.175, 0.085], GR = [0.115, 0.215, 0.055], GR2 = [0.135, 0.245, 0.065], PATH = [0.40, 0.385, 0.355];
function floorCol(x, s, foot) { if (Math.abs(x) > 1332) return PATH; const px = Math.abs(mod(x + 37, PAIR) - 37) - 3, sb = mod(s, BLOCK), z = sb - Math.min(3, Math.floor(sb / PLOT)) * PLOT, path = px < 0 || sb >= 220; const c = path ? PATH : Math.floor(z / 4) % 2 ? GR : GR2, k = Math.min(1, foot / 7), a = path ? [0.3, 0.29, 0.25] : AVG; return [0, 1, 2].map((i) => c[i] * (1 - k) + (a[i] * (1 - k * 0.4) + AVG[i] * k * 0.4) * k); }
const shadeAt = (x, s, h) => { const i = Math.floor((x - h * SUN[0] / SUN[2] - sx0) * smk), j = Math.floor((s - h * SUN[1] / SUN[2] - ss0) * smk); if (i < 0 || j < 0 || i >= SM || j >= SM) return 1; return smap[j * SM + i] > h + 0.35 ? 0 : 1; };
const sm = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
function space(d) { const a = Math.floor((d[1] + 2) * 420), b = Math.floor((d[2] + 2) * 420), q = Math.sin(a * 127.1 + b * 311.7 + Math.floor(d[0] * 3) * 17) * 43758.5453, f = q - Math.floor(q), st = f > 0.9975 ? (f - 0.9975) / 0.0025 * 0.45 : 0; const ang = Math.acos(Math.min(1, d[0])) / rad;
  if (d[0] > 0 && ang < 9.2) { const n = ang / 8.5; if (n < 1) { const cl = 0.5 + 0.5 * Math.sin(d[1] * 55 + 3 * Math.sin(d[2] * 40)) * Math.sin(d[2] * 47 + 2 * Math.sin(d[1] * 31)), k = sm(0.55, 0.9, cl), e = 0.45 + 0.75 * Math.sqrt(1 - n * n); return [(0.06 + 0.45 * k) * e, (0.16 + 0.4 * k) * e, (0.42 + 0.3 * k) * e]; } const g = Math.max(0, 1 - (n - 1) / 0.08); return [0.1 * g, 0.22 * g, 0.5 * g]; } return [0.004 + st, 0.005 + st, 0.009 + st]; }
const out = new Float32Array(+Wd * (H / SS) * 3);
for (let y = 0; y < H; y++) for (let xq = 0; xq < W; xq++) {
  const u = (xq + 0.5 - W / 2) / fpx, v = (H / 2 - y - 0.5) / fpx, L = Math.hypot(u, v, 1), d0 = (F[0] + X[0] * u + U[0] * v) / L, d1 = (F[1] + X[1] * u + U[1] * v) / L, d2 = (F[2] + X[2] * u + U[2] * v) / L, k = y * W + xq, a = d1 * d1 + d2 * d2, b = P0[1] * d1 + P0[2] * d2, c0 = P0[1] ** 2 + P0[2] ** 2;
  const tf = a > 1e-12 ? (-b + Math.sqrt(b * b - a * (c0 - R * R))) / a : 1e9, te = d0 > 0 ? (HALF - P0[0]) / d0 : d0 < 0 ? (-HALF - P0[0]) / d0 : 1e9, tm = zb[k] > 0 ? L / zb[k] : 1e9, end = Math.min(tf, te, tm);
  const pix = 1 / fpx; let t = 0, T = 1, r = 0, g = 0, bl = 0, inside = 1, it = 0;
  while (t < end && it++ < 260 && T > 0.01) {
    const x = P0[0] + d0 * t, py = P0[1] + d1 * t, pz = P0[2] + d2 * t, rr = Math.hypot(py, pz), h = R - rr;
    if (h > 80) { const rq = R - 76, q = b * b - a * (c0 - rq * rq); t = a > 1e-12 ? Math.max(t + 1, (-b + Math.sqrt(Math.max(0, q))) / a) : end; continue; }
    const gap = roofH(x) - h, now = gap > 0 ? 1 : 0;
    if (now !== inside && Math.abs(x) < HALF) { inside = now; const sl = Math.max(-2, Math.min(2, (roofH(x + 0.05) - roofH(x - 0.05)) / 0.1)), nl = Math.hypot(sl, 1), up1 = -py / rr, up2 = -pz / rr, dn = Math.max(1e-3, Math.abs(-sl * d0 + d1 * up1 + d2 * up2) / nl), dr = d1 * -pz / rr + d2 * py / rr, hy = Math.hypot(dn, dr);
      const wide = BAR * hy / dn, foot = Math.max(1e-4, t * pix * hy / dn), s = Math.atan2(py, -pz) * R, m = mod(s, 2) - 1; let cov = foot > 1.2 || wide > 1.5 ? Math.min(1, wide / 2) : Math.min(1, Math.max(0, Math.min(m + foot / 2, wide / 2) - Math.max(m - foot / 2, -wide / 2)) / foot);
      const lit = now ? 0.62 : 0.40; r += T * cov * C.steel[0] * lit; g += T * cov * C.steel[1] * lit; bl += T * cov * C.steel[2] * lit; T *= 1 - cov; const ref = (1 - Math.min(1, dn)) ** 5; r += T * ref * 0.10; g += T * ref * 0.12; bl += T * ref * 0.085; T *= 1 - ref; }
    t += Math.max(0.12, Math.abs(gap) * 0.55); }
  let c; if (tm <= tf && tm <= te) { const x = P0[0] + d0 * tm, py = P0[1] + d1 * tm, pz = P0[2] + d2 * tm; const sh = tm < 260 ? shadeAt(x, Math.atan2(py, -pz) * R, R - Math.hypot(py, pz)) : 1, e = LIT[k] + SUNL[k] * sh; c = [rgb[3 * k] * e, rgb[3 * k + 1] * e, rgb[3 * k + 2] * e]; }
  else if (te < tf) c = d0 > 0 ? space([d0, d1, d2]) : R - Math.hypot(P0[1] + d1 * te, P0[2] + d2 * te) < 30 ? C.dark.map((q) => q * 0.5) : space([d0, d1, d2]);
  else { const x = P0[0] + d0 * tf, py = P0[1] + d1 * tf, pz = P0[2] + d2 * tf, s = Math.atan2(py, -pz) * R, dn = Math.abs(d1 * py + d2 * pz) / R, sh = tf < 260 ? shadeAt(x, s, 0) : 0.94, e = 0.5 + 0.8 * SUN[2] * sh; c = floorCol(x, s, tf * pix / Math.max(0.05, dn)).map((q) => q * e); }
  const o = (Math.floor(y / SS) * +Wd + Math.floor(xq / SS)) * 3; out[o] += (r + T * c[0]) / SS / SS; out[o + 1] += (g + T * c[1]) / SS / SS; out[o + 2] += (bl + T * c[2]) / SS / SS;
}
const w = +Wd, hh = H / SS, img = Buffer.alloc((w * 3 + 1) * hh); for (let y = 0; y < hh; y++) for (let i = 0; i < w * 3; i++) { let v = out[y * w * 3 + i] * 1.35; v = v * (2.51 * v + 0.03) / (v * (2.43 * v + 0.59) + 0.14); img[y * (w * 3 + 1) + 1 + i] = Math.round(255 * Math.min(1, Math.max(0, v)) ** (1 / 2.2)); }
const cT = Array.from({ length: 256 }, (_, k) => { let c = k; for (let i = 0; i < 8; i++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0; }), crc = (b) => { let c = ~0 >>> 0; for (const x of b) c = cT[(c ^ x) & 255] ^ (c >>> 8); return ~c >>> 0; };
const chunk = (t, d) => { const o = Buffer.alloc(12 + d.length); o.writeUInt32BE(d.length, 0); o.write(t, 4, 'ascii'); d.copy(o, 8); o.writeUInt32BE(crc(o.subarray(4, 8 + d.length)), 8 + d.length); return o; }, ih = Buffer.alloc(13); ih.writeUInt32BE(w, 0); ih.writeUInt32BE(hh, 4); ih[8] = 8; ih[9] = 2;
fs.writeFileSync(OUT, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ih), chunk('IDAT', zlib.deflateSync(img)), chunk('IEND', Buffer.alloc(0))])); console.log(OUT);
