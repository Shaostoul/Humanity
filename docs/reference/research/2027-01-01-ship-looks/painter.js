// THE PAINTER (2027-01-01): one painter for every look of the ship. A look is a list of layers (looks.js); each layer is one of the KINDS
// below with its own sizes in metres, colors and place. The painter knows no look by name. In the game the same kinds become one shader
// and the same lists become files, data/ship/paint/<name>.ron (docs/design/ship-looks.md).
//
// The rule that lets one picture hold from 30 km to a hand's breadth: every layer knows how large its pieces are, and before a dot of
// the picture is as large as a piece, the layer has become its own average. So nothing shimmers, and nothing is worked out unseen.
const TAU = Math.PI * 2, { abs, min, max, floor, sqrt, sin, cos, exp, hypot, atan2, pow } = Math;
const clamp = (x, a = 0, b = 1) => min(b, max(a, x)), sm = (a, b, x) => { const t = clamp((x - a) / (b - a)); return t * t * (3 - 2 * t); }, lerp = (a, b, t) => a + (b - a) * t;
const mix = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t], scale = (a, k) => [a[0] * k, a[1] * k, a[2] * k];
const mod = (a, n) => a - n * floor(a / n), fr = (x) => x - floor(x);
const hash = (x, y, k = 0) => { let h = Math.imul(x | 0, 374761393) + Math.imul(y | 0, 668265263) + Math.imul(k | 0, 1274126177); h = Math.imul(h ^ (h >>> 13), 1103515245); h = Math.imul(h ^ (h >>> 16), 2246822519); return ((h ^ (h >>> 15)) >>> 0) / 4294967296; };
const noise = (x, y, k = 0) => { const i = floor(x), j = floor(y), u = x - i, v = y - j, a = u * u * (3 - 2 * u), b = v * v * (3 - 2 * v); return lerp(lerp(hash(i, j, k), hash(i + 1, j, k), a), lerp(hash(i, j + 1, k), hash(i + 1, j + 1, k), a), b) * 2 - 1; };
const fbm = (x, y, k = 0, n = 4) => { let s = 0, a = 0.5; for (let i = 0; i < n; i++) { s += a * noise(x, y, k + i); const t = x * 1.6 + y * 1.2; y = y * 1.6 - x * 1.2; x = t; a *= 0.5; } return s; };
const ramp = (cs, t) => { const q = clamp(t) * (cs.length - 1), i = min(cs.length - 2, floor(q)); return cs.length < 2 ? cs[0] : mix(cs[i], cs[i + 1], sm(0, 1, q - i)); };
// How much of a layer with pieces of `size` metres is still drawn where a dot covers `foot` metres; and a soft edge one dot wide.
const seen = (size, foot) => 1 - sm(0.16, 0.5, foot / size), inside = (d, foot) => clamp(0.5 - d / foot);
// Colors of a thin skin, as on a soap bubble, by its thickness in turns.
const sheen = (t) => [0.5 + 0.5 * cos(TAU * t), 0.5 + 0.5 * cos(TAU * (t - 0.33)), 0.5 + 0.5 * cos(TAU * (t - 0.67))];

// Cells: the nearest of scattered points, how far the border is, and which one it is.
function cell(x, y, k, loose = 0.9) {
  const i0 = floor(x), j0 = floor(y); let best = 9, bx = 0, by = 0, id = 0, bi = 0, bj = 0;
  for (let j = -1; j <= 1; j++) for (let i = -1; i <= 1; i++) { const a = i0 + i, b = j0 + j, px = a + 0.5 + (hash(a, b, k) - 0.5) * loose - x, py = b + 0.5 + (hash(a, b, k + 7) - 0.5) * loose - y, d = px * px + py * py; if (d < best) { best = d; bx = px; by = py; bi = a; bj = b; } }
  let edge = 9; id = hash(bi, bj, k + 13);
  for (let j = -2; j <= 2; j++) for (let i = -2; i <= 2; i++) { const a = bi + i, b = bj + j; if (!i && !j) continue; const px = a + 0.5 + (hash(a, b, k) - 0.5) * loose - x, py = b + 0.5 + (hash(a, b, k + 7) - 0.5) * loose - y, dx = px - bx, dy = py - by, l = hypot(dx, dy); edge = min(edge, (0.5 * (px + bx) * dx + 0.5 * (py + by) * dy) / l); }
  return { d: sqrt(best), edge, id, x: -bx, y: -by };
}
const WAVES = Array.from({ length: 9 }, (_, i) => { const a = i * 2.39996 + 0.4, k = TAU * (0.62 + 0.19 * i); return [cos(a) * k, sin(a) * k, hash(i, 5) * TAU, 1 / (k * k) * (0.9 + 0.5 * hash(i, 9))]; });

// Lays color `c` over the place, `t` of it, with what it is: `f` may hold rough, metal, pearl, glow.
function lay(m, c, t, f) { if (t <= 0) return; if (c) m.c = mix(m.c, c, t); if (!f) return; if (f.rough !== undefined) m.rough = lerp(m.rough, f.rough, t); if (f.metal !== undefined) m.metal = lerp(m.metal, f.metal, t); if (f.pearl !== undefined) m.pearl = lerp(m.pearl, f.pearl, t); if (f.glow) m.glow = mix(m.glow, f.glow, t); }
const tone = (m, k) => { m.c = scale(m.c, k); };

const KINDS = {
  // A color that runs from one to the next: along the petal, across it, outward over the whole flower, round it, or in patches.
  wash(l, p, q, foot, m) {
    let t = l.by === 'along' ? p.v / p.long : l.by === 'across' ? abs(p.a) / p.half : l.by === 'out' ? (p.r - 2400) / 12500 : l.by === 'round' ? (l.each ? p.mid : p.turn) + (l.edge_ahead || 0) * (abs(p.a) / p.half) ** 2 : 0.5;
    if (l.size) t += (l.warp ?? 0.3) * fbm(q[0] / l.size, q[1] / l.size, l.seed || 3);
    lay(m, ramp(l.colors, l.by === 'round' ? fr(t) : t), l.amount ?? 1, l);
  },
  // Lines that leave the keel and fan out to the edge, as in a leaf or a wing; `keel_m` is the middle one.
  veins(l, p, q, foot, m) {
    const s = abs(p.a) / p.half, side = p.a < 0 ? 1 : 0; let t = 0, rise = 0;
    for (let k = 0; k < (l.levels || 1); k++) {
      const every = l.every / pow(3.2, k), w = l.wide / pow(2.6, k), vis = seen(w * 2.2, foot * 0.55) + 0.35 * (1 - seen(w * 2.2, foot * 0.55)) * clamp(w * 6 / foot); if (vis < 0.01) break;
      const bendy = k % 2 ? p.v * 0.0 : 0, x = k % 2 ? (abs(p.a) + (p.v - l.slope * abs(p.a)) * 0.55) / every : (p.v - l.slope * abs(p.a) - (l.bend || 0) * p.a * p.a / p.half + bendy) / every, jig = 0.16 * noise(q[0] / every * 2.2, q[1] / every * 2.2, 11 + k + side);
      const n = floor(x + jig + 0.5), d = abs(x + jig - n) * every * 0.82, wide = w * (k ? 1 : 1.15 - 0.8 * s), on = inside(d - wide, foot) * vis; t = max(t, on); rise = max(rise, clamp(1 - d / (wide * 1.6)) * wide * (l.rise ?? 0.3));
    }
    if (l.keel_m) { const wide = l.keel_m * (1.05 - 0.9 * clamp(p.v / p.long)), d = abs(p.a); t = max(t, inside(d - wide, foot)); rise = max(rise, clamp(1 - d / (wide * 1.3)) * wide * 0.3); }
    lay(m, l.color, t * (l.amount ?? 1), l); m.h += rise;
  },
  // Scales that lie over each other like the tiles of a roof, each with its own tone and lean and with fine ridges.
  scales(l, p, q, foot, m) {
    const [w, long] = l.size, vis = seen(min(w, long), foot); if (vis <= 0) return; const step = long / 2, y = q[1] / step; let row = floor(y) - 1, col, x, v;
    for (let k = 0; k < 2; k++) { const at = q[0] / w + (mod(row, 2) ? 0.5 : 0) + 0.06 * noise(row * 1.7, q[0] / w, 5); col = floor(at); x = (at - col) * 2 - 1; v = (y - row) / 2; const end = l.point ? 1 - 0.5 * abs(x) ** 1.2 : 0.5 + 0.5 * sqrt(max(0, 1 - x * x)) + 0.03 * sin(x * 14); if (v < end) { m._end = (end - v) * long; break; } row++; }
    const own = hash(col, row, l.seed || 1), own2 = hash(col, row, 31), lip = inside(m._end - long * 0.045, max(foot, long * 0.02));
    m.h += vis * (v * long * (l.lean ?? 0.1) + (own - 0.5) * w * x * 0.05 * (l.warps ?? 1) + long * 0.02 * (1 - x * x)); tone(m, 1 + vis * ((own - 0.5) * (l.differs ?? 0.3) - 0.35 * (1 - sm(0, 0.12, abs(1 - abs(x)))) * (l.seams ?? 0.5)));
    if (l.colors) lay(m, ramp(l.colors, own2), vis * (l.amount ?? 0.5)); if (l.lip) lay(m, l.lip, lip * vis * 0.7, l.lip_is);
    m.turn += vis * (own2 - 0.5) * (l.shifts ?? 0.15); if (l.ridge) { const r = seen(l.ridge, foot); if (r > 0) { const s = sin(x * w * 0.5 / l.ridge * TAU); m.h += r * s * l.ridge * 0.09; tone(m, 1 + r * 0.16 * s); } }
  },
  // Cells side by side: cracks, tiles of pearl, stones, the cells of a leaf, heads of coral.
  cells(l, p, q, foot, m) {
    const s = l.size, vis = seen(s * (l.still || 1), foot); if (vis <= 0) return; let x = q[0] / s, y = q[1] / s; if (l.stretch) y /= l.stretch;
    if (l.warp) { const a = l.warp * fbm(x * 1.7, y * 1.7, 51), b = l.warp * fbm(x * 1.7 + 9, y * 1.7, 57); x += a; y += b; }
    const c = cell(x, y, l.seed || 1, l.loose ?? 0.9), d = c.edge * s, w = l.line ?? 0, wob = l.ragged ? 1 + l.ragged * noise(x * 6, y * 6, 71) : 1;
    if (l.colors) lay(m, ramp(l.colors, fr(c.id * 7.7)), vis * (l.amount ?? 1) * (l.share ? (c.id < l.share ? 1 : 0) : 1), l.cell_is);
    tone(m, 1 + vis * (c.id - 0.5) * (l.differs ?? 0)); m.turn += vis * (c.id - 0.5) * (l.shifts ?? 0);
    if (l.dome) m.h += vis * s * l.dome * (1 - pow(1 - clamp(c.edge * 2.2), 2)); if (l.lean) m.h += vis * s * l.lean * ((c.id - 0.5) * c.x + (fr(c.id * 13) - 0.5) * c.y);
    if (l.steps) { const ang = atan2(c.y, c.x) / TAU, f = fr(c.d * l.steps + ang + c.id * 5); m.h += vis * s * 0.012 * f * seen(s / l.steps, foot); m.turn += 0.1 * f * vis; }
    if (l.rays) { const a = atan2(c.y, c.x), k = 0.5 + 0.5 * cos(a * l.rays + c.id * 9), R = 0.30 + 0.10 * k; lay(m, l.ray_color, vis * 0.85 * sm(0.13, 0.17, c.d) * (1 - sm(R, R + 0.05, c.d)) * (0.25 + 0.75 * k)); lay(m, l.mouth, vis * (1 - sm(0.09, 0.13, c.d))); m.h += vis * s * 0.10 * k * exp(-(((c.d - 0.27) / 0.08) ** 2)); }
    if (w) { const t = inside(d - w * wob, max(foot, w * 0.25)) * max(vis, 0); lay(m, l.line_color, t * (l.line_amount ?? 1), l.line_is); m.h += t * w * (l.line_rise ?? -0.5); if (l.halo) { const g = exp(-max(0, d - w) / (l.halo_m || w * 4)); lay(m, l.halo, 0.5 * g * vis); } }
  },
  // The moving net of light on the ground under waves: every wave is a lens (after our own pool, moving_water/40-look.wgsl).
  light_net(l, p, q, foot, m, now) {
    const s = l.size, vis = seen(s * 0.35, foot); if (vis <= 0) return; const x = q[0] / s, y = q[1] / s, t = now * (l.speed ?? 0.4); let xx = 0, yy = 0, xy = 0, up = 0;
    for (const [a, b, f, k] of WAVES) { const g = a * x + b * y + f + t * hypot(a, b) * 0.35, v = sin(g) * k; xx -= a * a * v; yy -= b * b * v; xy -= a * b * v; up += v; }
    const deep = l.deep ?? 0.16, det = abs((1 + deep * xx) * (1 + deep * yy) - deep * deep * xy * xy), n = clamp(1 / max(det, 0.16), 0.25, 3.2) - 1;
    m.c = [0, 1, 2].map((i) => max(0, m.c[i] * (1 + vis * (l.amount ?? 0.5) * n * 0.55) + vis * (l.amount ?? 0.5) * max(0, n) * 0.06 * l.color[i])); m.h += vis * up * s * (l.waves ?? 0.02);
  },
  // Lines of equal height, as in mother of pearl, agate or a map.
  bands(l, p, q, foot, m) {
    const s = l.size, vis = seen(s / (l.lines || 6) * 0.6, foot); if (vis <= 0) return; let f = fbm(q[0] / s, q[1] / (s * (l.stretch || 1)), l.seed || 21, 5) * (l.lines || 6); if (l.edge) f += l.edge * abs(p.a) / p.half * (l.lines || 6) + p.v / p.long * l.edge * 4;
    const u = fr(f), i = floor(f), e = min(u, 1 - u); m.h += vis * s / (l.lines || 6) * (l.rise ?? 0.03) * (u < 0.88 ? u : 0.88 * (1 - u) / 0.12); m.turn += vis * (l.shifts ?? 0.3) * (u - 0.5 + 0.6 * (hash(i, 3) - 0.5)); tone(m, 1 + vis * (l.differs ?? 0.1) * (hash(i, 8) - 0.5));
    if (l.colors) lay(m, ramp(l.colors, hash(i, 5)), vis * (l.amount ?? 0.5)); if (l.line_color) lay(m, l.line_color, vis * (1 - sm(0, 0.07, e)) * (l.line_amount ?? 0.5), l.line_is);
  },
  // A feather's barbs: slanted rods from the keel, side by side, with finer ones on each, and here and there a split.
  barbs(l, p, q, foot, m) {
    const along = p.v - l.slope * abs(p.a) * (1 - 0.25 * abs(p.a) / p.half), out = abs(p.a) * sqrt(1 + l.slope * l.slope), side = p.a < 0 ? 1 : 0;
    for (const e of l.every) {
      const vis = seen(e, foot); if (vis <= 0) continue; const x = along / e + 0.25 * noise(out / e / 14, along / e / 9, 3), i = floor(x), u = (x - i) * 2 - 1, own = hash(i, side, floor(e * 10));
      m.h += vis * e * 0.30 * sqrt(max(0, 1 - u * u)); tone(m, 1 + vis * ((own - 0.5) * 0.34 - 0.5 * sm(0.72, 1, abs(u)))); m.turn += vis * (own - 0.5) * 0.12;
      const sub = e / 11, v2 = seen(sub, foot); if (v2 > 0) { const w = out / sub + abs(u) * 4.5, k = floor(w), z = (w - k) * 2 - 1, o2 = hash(k, i, 5); m.h += v2 * sub * 0.32 * sqrt(max(0, 1 - z * z)); tone(m, 1 + v2 * ((o2 - 0.5) * 0.3 - 0.45 * sm(0.6, 1, abs(z)))); m.turn += v2 * (o2 - 0.5) * 0.2; }
    }
    if (l.splits) { const e = l.splits, n = floor(along / e), o = hash(n, side, 77), y = (along / e - n - 0.5 - 0.3 * (o - 0.5)) * e, open = max(0, abs(p.a) / p.half - 0.35 - 0.6 * o) * e * 0.15; if (open > 0) lay(m, [0.002, 0.002, 0.004], inside(abs(y) - open, foot), { rough: 1, pearl: 0 }); }
  },
  // A flower of three crowns, and in the room between, and on each petal, the same flower again, `times` smaller.
  flowers(l, p, q, foot, m) {
    const n = l.petals; let x = q[0], y = q[1], amount = 1;
    for (let k = 0; k < l.sizes.length; k++) {
      const s = l.sizes[k], vis = seen(s / 6, foot); if (vis <= 0) break; const hx = x / s, hy = y / (s * 0.866), r0 = floor(hy + 0.5); let bd = 9, cx = 0, cy = 0, id = 0;
      for (let j = r0 - 1; j <= r0 + 1; j++) { const o = mod(j, 2) ? 0.5 : 0, i = floor(hx - o + 0.5); for (let ii = i - 1; ii <= i + 1; ii++) { const dx = hx - o - ii, dy = (hy - j) * 0.866, d = dx * dx + dy * dy; if (d < bd) { bd = d; cx = dx; cy = dy; id = hash(ii, j, k); } } }
      const r = sqrt(bd) * 2, a = atan2(cy, cx), ground = l.colors[l.colors.length - 1]; let hit = -1, edge = 9, rise = 0;
      for (let c = 0; c < 3; c++) { const len = [0.62, 0.80, 0.99][c], from = [0.16, 0.2, 0.24][c], b = mod(a + c * TAU / n / 3 + id * 0.3, TAU / n) / (TAU / n) * 2 - 1, u = (r - from) / (len - from); if (u < 0 || u > 1) continue; const w = 1.25 * sqrt(u) * pow(1 - u, 0.62) * 1.5, g = (w - abs(b)) * r * TAU / n / 2; if (g > 0) { hit = c; edge = min(edge, g); rise = (1 - abs(b) / w) * 0.05 * (1 - c * 0.2) + (2 - c) * 0.03; m._u = u; break; } }
      if (r < 0.17) { hit = 3; edge = 0.17 - r; rise = 0.1 * sqrt(max(0, 1 - (r / 0.17) ** 2)); }
      const own = ramp(l.ring, clamp((p.r - 2400) / 12000 + 0.16 * (hit - 1) + 0.1 * (id - 0.5))), near = ramp(l.ring, clamp((p.r - 2400) / 12000 + 0.13 * (hit - 1) + 0.22 * (fr(id * 7.3) - 0.5))), c = k ? (hit < 0 ? scale(m.c, 0.5) : hit === 3 ? l.colors[3] : scale(near, k % 2 ? 1.15 : 0.7)) : hit < 0 ? ground : hit === 3 ? l.colors[3] : own, line = inside(edge * s / 2 - s * 0.006, max(foot, s * 0.004));
      const t = vis * amount; let col = hit < 0 ? c : mix(c, l.light, hit < 3 ? 0.35 * (1 - m._u) ** 2 : 0); lay(m, col, t * (k ? 0.85 : 1), hit === 3 ? l.gold_is : { metal: 0, rough: 0.3 }); if (hit >= 0) lay(m, l.gold, line * t, l.gold_is); m.h += t * rise * s;
      x += 0.37 * s; y += 0.21 * s;
    }
  },
  // Grasses and flowers that grow from the foot toward the tip, or in rows on a hull.
  stems(l, p, q, foot, m) {
    for (const g of l.beds) {
      const vis = seen(g.wide * 2, foot * 0.5), bloom = g.head ? seen(g.head * 1.2, foot) : 0; if (max(vis, bloom) <= 0) continue; const lane = g.lane, v0 = g.rows ? g.rows : p.long * 2, back = floor(p.v / v0);
      for (let b = back; b >= back - (g.rows ? 1 : 0); b--) for (let i0 = floor(p.a / lane), i = i0 - 2; i <= i0 + 2; i++) {
        const o = hash(i, b, g.seed), o2 = hash(i, b, g.seed + 1), o3 = hash(i, b, g.seed + 2), tall = g.tall * (0.45 + 0.65 * o), y = p.v - b * v0 - (g.rows ? o3 * v0 * 0.6 : -p.long * 0.02), u = y / tall; if (u < 0 || u > 1.12) continue;
        const x = p.a - (i + 0.5 + (o2 - 0.5) * 0.9) * lane - (o3 - 0.5) * 0.5 * tall * u * u - lane * 0.1 * sin(u * 5 + o * 9), w = g.wide * (g.blade ? pow(1 - min(u, 1), 0.7) * 1.1 : 1 - 0.55 * u), d = abs(x);
        let t = u <= 1 ? inside(d - w, foot) : 0, c = mix(g.colors[0], g.colors[1], clamp(u * 0.8 + 0.3 * o2)); if (t > 0) { lay(m, c, t * vis, { rough: 0.6, glow: [0, 0, 0] }); tone(m, 1 - 0.35 * t * vis * clamp(d / w)); m.h += t * (w * w - d * d) / w * 0.35; }
        if (g.head) { const hx = x, hy = y - tall, r = hypot(hx, hy), R = g.head * (0.7 + 0.6 * o2), a = atan2(hy, hx), kind = o3 < 0.34 ? 0 : o3 < 0.67 ? 1 : 2; if (r < R) { let on = 0, hc = g.heads[floor(o2 * 97) % g.heads.length];
          if (kind === 0) { const ray = abs(fr(a / TAU * 17 + o) - 0.5) * 2, k = r / R; on = max(inside((1 - ray) * r * 0.18 - R * 0.016, foot) * 0.8, inside(abs(k - 0.9) * R - R * 0.07 * (0.4 + ray), foot)); on = max(on, inside(r - R * 0.12, foot)); }
          else if (kind === 1) { const ray = abs(fr(a / TAU * 9 + o) - 0.5) * 2; on = inside(r - R * (0.45 + 0.5 * sqrt(ray)), foot); if (r < R * 0.26) hc = g.hearts; }
          else { const k = (hy / R + 1) / 2; on = inside(abs(hx) - R * 0.24 * sin(Math.PI * clamp(k)) * (0.75 + 0.35 * sin(k * 40)), foot); }
          lay(m, hc, on * bloom, { rough: 0.5, glow: scale(hc, g.head_glows ?? 0) }); m.h += on * R * 0.1 * (1 - r / R); } }
      }
    }
  },
  // Single points: lights that never blink, drops of dew, bubbles, flakes.
  points(l, p, q, foot, m) {
    for (const s of l.sizes) { const R = s * (l.radius ?? 0.12), vis = clamp(2.5 * R / foot); if (vis < 0.02) continue; const i0 = floor(q[0] / s), j0 = floor(q[1] / s);
      for (let j = -1; j <= 1; j++) for (let i = -1; i <= 1; i++) { const a = i0 + i, b = j0 + j, o = hash(a, b, 91); if (o > (l.share ?? 0.5)) continue; const r = R * (0.35 + 0.65 * hash(a, b, 92)), d = hypot(q[0] / s - a - 0.15 - 0.7 * hash(a, b, 93), q[1] / s - b - 0.15 - 0.7 * hash(a, b, 94)) * s, c = l.colors[floor(hash(a, b, 95) * l.colors.length)];
        if (l.halo) m.glow = m.glow.map((g, k) => g + c[k] * vis * (l.glows ?? 1) * 0.16 * exp(-d / (r * l.halo))); const on = inside(d - r, max(foot, r * 0.1)) * min(1, vis); if (on > 0) { lay(m, c, on * (l.amount ?? 1), l); if (l.glows) m.glow = m.glow.map((g, k) => g + c[k] * on * l.glows); if (l.dome) m.h += on * sqrt(max(0, r * r - d * d)) * l.dome; } } }
  },
  // The real stars, each in its place: `p.sky` finds those near by. Gilded, with eight rays.
  stars(l, p, q, foot, m) {
    const w = p.sky.milky(p); lay(m, l.milky, clamp(w * (l.milky_amount ?? 0.6))); m.glow = m.glow.map((g, i) => g + l.milky[i] * w * 0.05);
    const lines = p.sky.lines(p); for (const [d, wide] of lines) { const t = inside(d - wide, max(foot, wide * 0.1)) * clamp(wide * 2.4 / foot); lay(m, l.gold, t * 0.8, l.gold_is); m.h += t * wide * 0.15; }
    for (const s of p.sky.near(p)) { const r = s.d, a = s.a, ray = pow(abs(cos(a * 4)), 26) * (abs(cos(a * 2)) > 0.7 ? 1 : 0.62), R = s.size * (0.26 + 0.74 * ray), t = inside(r - R, max(foot, s.size * 0.01)) * clamp(s.size * 1.6 / foot); const c = mix(l.gold, s.color, 0.3 * (1 - seen(s.size / 8, foot)));
      m.glow = m.glow.map((g, i) => g + s.color[i] * ((0.10 * exp(-r / (s.size * 0.5)) + 0.35 * t) * (1 - 0.95 * seen(s.size / 8, foot)))); if (t > 0) { lay(m, c, t, l.gold_is); m.h += t * s.size * 0.05 * clamp(1 - r / R) + t * seen(s.size / 40, foot) * s.size * 0.0012 * sin(a * 160); } }
  },
  // A quilt: blocks with seams, each sewn from one of the patterns every people knows.
  patches(l, p, q, foot, m) {
    const s = l.size, vis = seen(s / 5, foot); if (vis <= 0 && l.tones) return; const x0 = q[0] / s + 0.5, y0 = q[1] / s, i = floor(x0), j = floor(y0), x = (x0 - i) * 2 - 1, y = (y0 - j) * 2 - 1, pat = l.patterns[floor(hash(i, j, 41) * l.patterns.length)], set = l.sets[mod((l.ringed ? j + abs(i) : floor(hash(i, j, 43) * 97)), l.sets.length)]; if (!l.tones) lay(m, mix(set[0], set[1], 0.08), seen(s * 3, foot), { metal: 0, rough: 0.9 }); let c = 0, e = min(1 - abs(x), 1 - abs(y)), part = 0;
    const ax = abs(x), ay = abs(y);
    if (pat === 'cabin') { const k = max(ax, ay), n = floor(k * 4.5), dir = ax > ay ? (x > 0 ? 0 : 1) : (y > 0 ? 2 : 3); c = n === 0 ? 3 : (dir % 2 ? n % 2 : 2); part = n * 5 + dir; e = min(e, abs(fr(k * 4.5) - 0.5) > 0 ? min(fr(k * 4.5), 1 - fr(k * 4.5)) / 4.5 : 1, n ? abs(ax - ay) * 0.7 : 1); }
    else if (pat === 'star') { const u = fr((x + 1) * 2), v = fr((y + 1) * 2), a = floor((x + 1) * 2), b = floor((y + 1) * 2), mid = a > 0 && a < 3 && b > 0 && b < 3, corner = (a === 0 || a === 3) && (b === 0 || b === 3); if (mid) { c = ax + ay < 0.5 ? 3 : 1; part = 1 + c; e = min(e, abs(0.5 - ax - ay) * 0.7, 0.5 - ax, 0.5 - ay); } else if (corner) { c = 0; part = 9 + a + b; e = min(e, u / 2, v / 2, (1 - u) / 2, (1 - v) / 2); } else { const g = b === 0 ? v - (a === 1 ? u : 1 - u) : b === 3 ? (1 - v) - (a === 1 ? u : 1 - u) : a === 0 ? u - (b === 1 ? v : 1 - v) : (1 - u) - (b === 1 ? v : 1 - v); c = g > 0 ? 0 : 1; part = 20 + a * 9 + b + (g > 0 ? 50 : 0); e = min(e, abs(g) * 0.35); } }
    else if (pat === 'diamonds') { const u = (x + y) * 1.5 + 9, v = (x - y) * 1.5 + 9, a = floor(u), b = floor(v); c = mod(a + b, 2) ? 1 : (mod(a, 2) ? 2 : 0); part = a * 7 + b; e = min(e, min(fr(u), 1 - fr(u), fr(v), 1 - fr(v)) * 0.47); }
    else if (pat === 'zigzag') { const u = (y + 1) * 3 + abs(fr(x * 1.5) - 0.5) * 2, a = floor(u); c = mod(a, 3); part = a; e = min(e, min(fr(u), 1 - fr(u)) * 0.22); }
    else if (pat === 'checks') { const u = (x + 1) * 2.5, v = (y + 1) * 2.5, a = floor(u), b = floor(v); c = mod(a + b, 2) ? 0 : 1 + mod(a, 2); part = a * 7 + b; e = min(e, min(fr(u), 1 - fr(u), fr(v), 1 - fr(v)) * 0.4); }
    else if (pat === 'geese') { const u = (x + 1) * 1.5, v = (y + 1) * 2, a = floor(u), b = floor(v), g = fr(v) - abs(fr(u) * 2 - 1); c = g > 0 ? 1 + mod(b, 2) : 0; part = a * 9 + b * 2 + (g > 0 ? 50 : 0); e = min(e, abs(g) * 0.2, min(fr(v), 1 - fr(v)) * 0.5, min(fr(u), 1 - fr(u)) * 0.66); }
    else { const r = hypot(x, y); c = r > 0.86 ? 0 : 1 + mod(floor(r * 5), 2); part = floor(r * 5) + (r > 0.86 ? 9 : 0); if (r < 0.2) c = 3; e = min(e, abs(0.86 - r), min(fr(r * 5), 1 - fr(r * 5)) / 5); }
    const d = e * s / 2, own = hash(i * 31 + part, j * 17 + part, 47); lay(m, scale(l.tones ? scale(m.c, l.tones[c % 4]) : set[c % set.length], 0.86 + 0.28 * own), vis * (l.amount ?? 1), { metal: 0, rough: 0.9 }); m.h += vis * s * (l.puff ?? 0.04) * (1 - exp(-d / (s * 0.03))) * seen(s / 20, foot); tone(m, 1 - 0.4 * exp(-d / (s * 0.006)) * seen(s / 30, foot));
    if (l.stitch) { const w = l.stitch, v3 = seen(w * 2, foot); if (v3 > 0) { const off = abs(d - w * 5), along = fr((q[0] + q[1]) / (w * 9)), t = inside(off - w * 0.7, foot) * (along < 0.62 ? 1 : 0) * v3; lay(m, l.thread, t, { rough: 0.7 }); m.h += t * w * 0.6; m.h -= (1 - t) * exp(-off / (w * 2)) * w * 0.8 * v3; } }
  },
  // Cloth: threads that pass over and under each other.
  weave(l, p, q, foot, m) {
    for (const s of l.sizes) { const vis = seen(s, foot); if (vis <= 0) continue; const x = q[0] / s, y = q[1] / s, i = floor(x), j = floor(y), u = (x - i) * 2 - 1, v = (y - j) * 2 - 1, over = l.twill ? mod(i + j, 4) < 2 : mod(i + j, 2), w = over ? u : v, own = hash(over ? i : 7, over ? 7 : j, 61), len = over ? v : u;
      m.h += vis * s * (0.34 * sqrt(max(0, 1 - w * w)) + 0.2 * (1 - len * len)); tone(m, 1 + vis * ((own - 0.5) * 0.3 + 0.12 * (over ? 1 : -1) - 0.5 * sm(0.6, 1, abs(w)) + 0.08 * sin((w * 3 + len * 2.2) * 5) * seen(s / 6, foot))); }
  },
  // The round eyes on a wing. `at`: how far along the petal; `rings`: color and edge, from outside in.
  eye(l, p, q, foot, m) { if (p.part !== 'petal') return; const y = p.v - l.at * p.long, R = l.size * p.half, r = hypot(p.a, y * 0.92) / R; if (r > 1) return; for (const [e, c, f] of l.rings) { const t = inside((r - e) * R, foot); lay(m, c, t, f); } m.h += 0; },
  // A dark or golden rim along the petal's edge, `wide` of half its width; with a row of spots in it.
  rim(l, p, q, foot, m) { if (p.part === 'hull') return; const e = 1 - abs(p.a) / p.half, d = min(e, (1 - p.v / p.long) * 2.2) * p.half, w = l.wide * p.half * (1 + 0.35 * sin(p.v / l.wave) * (l.waves ?? 1)); lay(m, l.color, 1 - sm(w * (l.soft ?? 0.75), w, d), l); if (l.spots) { const s = l.every, y = fr(p.v / s) - 0.5, dd = hypot(y * s, d - w * 0.5); lay(m, l.spots, inside(dd - w * 0.2, foot), l.spots_are); } },
  // Fine grain: brush strokes, sand, flakes of mica that flash.
  grain(l, p, q, foot, m) { for (const s of l.sizes) { const vis = seen(s, foot); if (vis <= 0) continue; const n = noise(q[0] / s, q[1] / (s * (l.stretch || 1)), 81); tone(m, 1 + vis * n * (l.amount ?? 0.15)); m.h += vis * n * s * (l.rise ?? 0.1); if (l.flakes) { const c = hash(floor(q[0] / s), floor(q[1] / s), 83); if (c < l.flakes) lay(m, l.flake, vis, { metal: 1, rough: 0.25 }); } } },
};

// What stands at the place `p`, where a dot covers `foot` metres: color, height, and how it shines.
function paint(look, p, foot, now = 0) {
  const m = { c: look.ground.slice(), h: 0, rough: look.rough ?? 0.5, metal: 0, pearl: look.pearl ?? 0, glow: [0, 0, 0], turn: 0, clear: look.clear ?? 0 };
  for (const l of look.layers) {
    if (l.only && !l.only.includes(p.part)) continue; if (l.crowns && !l.crowns.includes(p.crown)) continue; if (l.from !== undefined && (p.v / p.long < l.from || p.v / p.long > (l.to ?? 9))) continue;
    KINDS[l.kind](l, p, l.on === 'whole' ? [p.x, p.y] : l.on === 'aslant' ? [p.a * 0.94 + p.v * 0.34, p.v * 0.94 - p.a * 0.34] : [p.a, p.v], foot, m, now);
  }
  return m;
}
module.exports = { paint, KINDS, sheen, fbm, noise, hash, seen, inside, clamp, sm, lerp, mix, scale, mod, fr, TAU };
