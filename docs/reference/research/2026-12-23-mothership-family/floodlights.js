// floodlights.js (2027-01-01): soft floodlights on the drums' hulls (master plan 1.36, rung 3). What a list of lamps does to the steel as the
// game draws it: the same two parts of light as `shown_metal` in assets/shaders/ship_metal.wgsl, the dull one and the sheen of rolled plate. It
// says how bright the hull then is beside its own windows, what the lamps take, and what the open leaves throw on the hull while the star shines.
// Run: node floodlights.js [picture.jpg]   (the picture needs ffmpeg; it is drawn from these sums, it is not the game)
const fs = require('fs'), os = require('os'), path = require('path'), { execFileSync } = require('child_process');
const PI = Math.PI, DEG = PI / 180, STAR = 133000;                     // lux at the Earth's distance from the Sun
// The ship, metres aft of the bow drum's front end (crates/humanity-ship/src/leaves_and_armor/tests.rs, 64 blocks).
const HULL = 2342.4, DRUMS = [[0, 2670], [2750, 5420]], LAST_RING = 5460;
// The steel and the lights of data/ship/outside_look.ron: how much it throws back, how rough round the drum and along it, the glow.
const STEEL = 0.5, DULL = 0.30, ROUGH = [0.17, 0.42], GLOW = 10;
// THE LAMPS, J (judged by eye from the picture this draws). `n` on the still ring at `x`, `r` from the middle line, shining toward the bow along the
// drum `to`. `lx`: on the steel at the brightest place; `fade`: the share of it left at the far end; `half`: half a pool's width round the ship where
// half the light is left, degrees as the middle line sees it, a little over half of that at the lamp; `k`: kelvin.
const LAMPS = [
  { on: 'the 13 posts of the large leaves, before the disc', n: 13, first: 0.25, x: 5460, r: 2570, to: DRUMS[1], lx: 0.6, fade: 0.35, half: 8, k: 3000 },
  { on: '13 masts of 150 m on the middle still ring', n: 13, first: 0.75, x: 2710, r: 2500, to: DRUMS[0], lx: 0.6, fade: 0.35, half: 8, k: 3000 },
];
const KELVIN = { 2700: [1, 0.40, 0.095], 3000: [1, 0.456, 0.147], 3500: [1, 0.55, 0.25], 4000: [1, 0.638, 0.366] };   // linear
const REACHES = 0.6, LM_PER_W = 130, FACE = 1e7;                        // J: of a lamp's light so much falls on the steel; an LED's lumens a watt, and candela a square metre of its face
const lum = (c) => 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
const sub = (a, b) => a.map((v, i) => v - b[i]), dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], norm = (a) => { const l = Math.hypot(...a); return a.map((v) => v / l); };
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];

// The lamps that light the place `x`, `th` of the hull, and what each lays on it, lux. Three of a ring are enough anywhere.
function light(lamps, x, th, each) {
  for (const s of lamps) {
    if (x < s.to[0] || x > s.to[1]) continue;
    const step = 2 * PI / s.n, near = Math.round(th / step - s.first), t = (s.to[1] - x) / (s.to[1] - s.to[0]);
    for (const j of [-1, 0, 1]) {
      const a = (s.first + near + j) * step, off = Math.atan2(Math.sin(th - a), Math.cos(th - a)), wide = s.half * DEG * (0.55 + 0.45 * t);
      const e = s.lx * Math.min(1, t / 0.05) * (1 + (s.fade - 1) * t) * 0.5 ** ((off / wide) ** 2);
      if (e > 1e-4) each(s, a, e);
    }
  }
}
const lampAt = (s, a) => [s.x, s.r * Math.cos(a), s.r * Math.sin(a)], onHull = (x, th) => [x, HULL * Math.cos(th), HULL * Math.sin(th)];
function steel(lamps, x, th, eye) {
  const n = [0, Math.cos(th), Math.sin(th)], round = [0, -n[2], n[1]], p = onHull(x, th), v = norm(sub(eye, p)), sum = [0, 0, 0].map(() => 0.01 * GLOW * STEEL * 0.5);
  light(lamps, x, th, (s, a, e) => {
    const l = norm(sub(lampAt(s, a), p)), falls = dot(n, l);
    if (falls < 1e-3) return;
    const h = norm(l.map((q, i) => q + v[i])), up = Math.max(dot(h, n), 1e-3), o = [dot(h, round) / (ROUGH[0] * up), h[0] / (ROUGH[1] * up)];
    const sheen = Math.exp(-o[0] * o[0] - o[1] * o[1]) / (4 * ROUGH[0] * ROUGH[1]) * Math.min(Math.sqrt(falls / Math.max(dot(n, v), 0.05)), 2);
    const tint = STEEL + (1 - STEEL) * (1 - Math.max(dot(h, v), 0)) ** 5, c = KELVIN[s.k], k = e / falls / PI * (STEEL * DULL * falls + tint * sheen) / lum(c);
    c.forEach((q, i) => { sum[i] += k * q; });
  });
  return sum;
}
// The rows of windows beside the frames that run round a drum, mixed over `foot` metres as a pixel sees them: 1.2 m tall, 2.4 in every 5, 0.6 of them lit.
const covers = (a, half, foot) => Math.max(0, Math.min(1, (half - a) / foot + 0.5)) - Math.max(0, Math.min(1, (-half - a) / foot + 0.5));
function windows(x, foot) {
  const X = x - DRUMS[x < 2710 ? 0 : 1][0], every = 2630 / 3, q = (X - 20) / every, off = Math.abs(q - Math.round(q)) * every;
  return X < 20 || X > 2650 ? 0 : covers(Math.abs(off - 11), 0.6, foot) * 2.5 * GLOW * 0.48 * 0.6;
}
function seen({ name, deg, far, fov }, lamps, W = 960, H = 540) {
  const mid = 2710, eye = [mid - far * Math.cos(deg * DEG), 0, far * Math.sin(deg * DEG)], f = norm(sub([mid, 0, 0], eye)), r = norm(cross(f, [0, 1, 0])), u = cross(r, f);
  const k = Math.tan(fov / 2 * DEG) * 2 / H, out = Buffer.alloc(W * H * 3), hull = [];
  for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) {
    const a = (i - W / 2) * k, b = (H / 2 - j) * k, w = norm(f.map((q, c) => q + r[c] * a + u[c] * b));
    const A = w[1] ** 2 + w[2] ** 2, B = eye[1] * w[1] + eye[2] * w[2], q = B * B - A * (eye[1] ** 2 + eye[2] ** 2 - HULL ** 2), t = (-B - Math.sqrt(Math.max(q, 0))) / A, x = eye[0] + w[0] * t;
    if (q <= 0 || t <= 0 || !DRUMS.some((d) => x > d[0] && x < d[1])) continue;
    const c = steel(lamps, x, Math.atan2(eye[2] + w[2] * t, eye[1] + w[1] * t), eye), g = windows(x, t * k);
    hull.push(lum(c));
    [1.17, 0.97, 0.75].forEach((white, z) => { const e = 1 - Math.exp(-1.6 * (c[z] + white * g)); out[(j * W + i) * 3 + z] = 255 * (e < 0.0031308 ? 12.92 * e : 1.055 * e ** (1 / 2.4) - 0.055); });
  }
  hull.sort((a, b) => a - b);
  const at = (p) => hull[Math.floor((hull.length - 1) * p)], px = far * 2 * Math.tan(fov / 2 * DEG) / 1440;
  const row = Math.max(...Array.from({ length: 400 }, (_, i) => windows(DRUMS[0][0] + 20 + 2630 / 3 + i * 0.1, px)));
  return { picture: Buffer.concat([Buffer.from(`P6\n${W} ${H}\n255\n`), out]), line: `${name.padEnd(34)} half the hull under ${at(0.5).toFixed(3)}, a tenth over ${at(0.9).toFixed(2)}, a hundredth over ${at(0.99).toFixed(2)}, brightest ${at(1).toFixed(2)}; a row of windows at 1440 lines: ${row.toFixed(2)} cd/m2` };
}
function takes(s) {
  let on = 0, peak = 0;
  const N = 200, [x0, x1] = s.to, patch = (x1 - x0) / N * HULL * 2 * PI / s.n / N;
  for (let i = 0; i < N; i++) for (let j = 0; j < N; j++) {
    const x = x0 + (x1 - x0) * (i + 0.5) / N, th = (j + 0.5) / N * 2 * PI / s.n;
    light([s], x, th, (_, a, e) => { on += e * patch; const way = sub(lampAt(s, a), onHull(x, th)), q = Math.hypot(...way), falls = (way[1] * Math.cos(th) + way[2] * Math.sin(th)) / q; if (falls > 0) peak = Math.max(peak, e * q * q / falls); });
  }
  const watts = on / REACHES / LM_PER_W;
  return `${s.on}: ${(on / (patch * N * N)).toFixed(2)} lux on average; each lamp ${Math.round(on / REACHES / 1000)} thousand lumens, ${(watts / 1000).toFixed(1)} kW, ${Math.round(peak / 1e6)} million candela at the most, so a face of ${(peak / FACE).toFixed(1)} m2; together ${Math.round(watts * s.n / 1000)} kW`;
}
// What the open leaves throw on the hull with the star straight behind the disc: the sum of `leaf_light` in src/engine/ship_outside_fill.rs, and the leaves of flower.ron.
function leaves(turn) {
  const CROWNS = [[54, 14, 14280.37, 3023.12], [46, 9, 11013.236, 2452.72], [38, 4, 8261.384, 1821.6]], FILM = [0.96, 0.52, 0.065], CELLS = [0.40, 0.17, 0.055], at = [0, 2710, 5420], lux = [0, 0, 0];
  for (const [a, b, long, wide] of CROWNS) {
    const half = (s) => { const u = (s - 2400) / (long - 2400); return s <= 2400 ? 44 : Math.max(4, wide * Math.sqrt(u) * (1 - u) ** 0.9 / 0.803); };
    const place = (s) => { let x = 20, r = 2570; for (let i = 0; i < 200; i++) { const l = (a + (b - a) * (i + 0.5) / 200 * s / long + turn) * DEG; x += Math.sin(l) * s / 200; r += Math.cos(l) * s / 200; } return { x, r, h: half(s) }; };
    const rows = [0, 1, 2, 3, 4, 5, 6, 7, 8].map((i) => place(i ? 2400 + (long - 2400) * (i - 1) / 7 : 0));
    let all = 0, brown = 0;
    for (let s = 2400; s < long; s += 20) { all += half(s); if (s < 6400) brown += half(s); }
    const thrown = lum(FILM.map((f, i) => (f + (CELLS[i] - f) * brown / all) * 0.30 * 0.9));
    for (let i = 0; i < 8; i++) {
      const [p, q] = [rows[i], rows[i + 1]], dx = q.x - p.x, dr = q.r - p.r, l = Math.hypot(dx, dr), out = [-dr / l, dx / l], sent = Math.abs(out[0]) * l * (p.h + q.h) / PI;
      at.forEach((x, k) => { const to = [LAST_RING + (p.x + q.x) / 2 - x, (p.r + q.r) / 2], far = Math.max(Math.hypot(...to), HULL); lux[k] += 0.25 * STAR * 13 * thrown * sent * Math.abs(out[0] * to[0] + out[1] * to[1]) / far ** 3; });
    }
  }
  return lux.map((v) => Math.round(v / 100) * 100);
}
if (require.main === module) {
  console.log('WHAT THE LEAVES THROW ON THE HULL, lux, at the bow, the middle and the disc:');
  for (const [name, turn] of [['cupped (every day)', -54], ['straight out (arrivals)', -22], ['back', 0]]) console.log('  ' + name.padEnd(24) + leaves(turn).join(', '));
  console.log('\nTHE LAMPS'); LAMPS.forEach((s) => console.log('  ' + takes(s)));
  console.log('\nHOW BRIGHT THE STEEL IS, candela a square metre');
  const views = [{ name: 'from ahead, 11 km, 49 deg off', deg: 49, far: 11000, fov: 56 }, { name: 'from the side, 9 km', deg: 90, far: 9000, fov: 54 }, { name: 'between two petals, 3.6 km', deg: 60, far: 3600, fov: 60 }].map((v) => seen(v, LAMPS));
  views.forEach((v) => console.log('  ' + v.line));
  if (process.argv[2]) {
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'floods-')), files = views.map((v, i) => { const f = path.join(dir, i + '.ppm'); fs.writeFileSync(f, v.picture); return f; });
    execFileSync('ffmpeg', ['-hide_banner', '-loglevel', 'error', '-y', ...files.flatMap((f) => ['-i', f]), '-filter_complex', 'hstack=inputs=3', '-frames:v', '1', process.argv[2]]);
    files.forEach((f) => fs.unlinkSync(f)); fs.rmdirSync(dir);
  }
}
