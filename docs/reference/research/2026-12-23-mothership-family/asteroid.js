// asteroid.js (2026-12-24): the ship at a very large asteroid, its open end to the star, and its people's mining craft flying to the rock: sizes, times and paths. view.js draws it (the shot 'asteroid').
// Run: node asteroid.js. The rock is made up; what stony rock weighs and holds is data/asteroids/rock.ron, the craft is the tug of data/mining/drones.ron. Metres, x along the ship toward its stern; here the star stands ahead of the bow. D: a decision or the game's own data. J: judged
const G = require('./ships.js'), { S } = G, PI = Math.PI, OURS = G.OURS, GM = 6.674e-11, D = S.ours.disc;
const f = (v, d = 0) => v.toLocaleString('en-US', { maximumFractionDigits: d, minimumFractionDigits: d }), rad = PI / 180, clamp = (v, a, b) => Math.min(b, Math.max(a, v)), unit = (a) => { const l = Math.hypot(...a) || 1; return a.map((v) => v / l); }, dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const hash = (a, b = 0, c = 0) => { const v = Math.sin(a * 127.1 + b * 311.7 + c * 74.7) * 43758.5453; return v - Math.floor(v); }, sm = (a, b, x) => { const t = clamp((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };

// ---- The rock ----
const ROCK = { a: 2000, b: 1400, c: 1200, density: 2720, iron: 0.2715 };                                                                          // J: 4.0 by 2.8 by 2.4 km. D: stony rock, tonnes a m3 and its iron
const kg = 4 / 3 * PI * ROCK.a * ROCK.b * ROCK.c * ROCK.density, mu = GM * kg;
// The ship circles the rock, for it can't hang still: it would fall into it. The circle leans half-way between the line of day and night and the star, so that once a lap the rock lies ahead and to one side, and never between the homes and the star
const FAR = 10000, LEAN = 45, CM = 3000, SHIP = 951e9, w = OURS.turn || 0.06498, side = FAR * Math.cos(LEAN * rad), ahead = FAR * Math.sin(LEAN * rad), lapV = Math.sqrt(mu / FAR), lap = 2 * PI * FAR / lapV, fall = PI / 2 * Math.sqrt(FAR ** 3 / 2 / mu);
const EARTH = { km: 250000, wide: 2 * Math.asin(6378 / 250000) / rad, hill: 250e6 * (kg / 3 / 5.972e24) ** (1 / 3) };                                   // J: how far off it passes the Earth on its own way; hill: how near the rock a thing must stay for the Earth not to pull it off
const AT = [CM - ahead, side * Math.sin(-10 * rad), side * Math.cos(10 * rad)];     // AT: its middle; the way it lies from the axis is only for the picture

// ---- The craft: the tug (D). A ring's hull throws it: a door lets go when the way it is going points at the rock ----
const TUG = { dry: 300, water: 200, load: 10000, ve: 2942 }, HOMES = 33498, OVER = 3600, HULL = OURS.hull, spin = HULL * 2 * PI / 96.7, across = Math.sqrt(side ** 2 - HULL ** 2), out = across / spin, slow = 12;   // OVER: J, everyone leaves within an hour; slow: J, m/s with a load
const axial = (x) => (x - AT[0]) / out, burnOut = (x) => axial(x) + Math.hypot(axial(x), spin), waterOut = (x) => (TUG.dry + TUG.water) * (1 - Math.exp(-burnOut(x) / TUG.ve));
const side0 = Math.atan2(AT[2], AT[1]), lift = Math.acos(HULL / side);
// The lane back with a load: from the pit round the petals to the docks on the disc's back
const e = [0, Math.cos(side0 + 0.10), Math.sin(side0 + 0.10)], path = [[AT[0] + 500, AT[1] * 0.95, AT[2] * 0.95], [AT[0] + 3400, e[1] * 6600, e[2] * 6600], [2700, e[1] * 6050, e[2] * 6050], [D.x + 300, e[1] * 5800, e[2] * 5800], [D.x + 1500, e[1] * 4300, e[2] * 4300], [D.x + 900, e[1] * 1500, e[2] * 1500]];
const cat = (a, b, c, d, u) => 0.5 * (2 * b + (c - a) * u + (2 * a - 5 * b + 4 * c - d) * u * u + (3 * b - a - 3 * c + d) * u ** 3), on = (u) => { const s = u * (path.length - 1), i = Math.min(path.length - 2, Math.floor(s)), g = (j) => path[clamp(j, 0, path.length - 1)]; return [0, 1, 2].map((q) => cat(g(i - 1)[q], g(i)[q], g(i + 1)[q], g(i + 2)[q], s - i)); };
const runs = [0]; for (let i = 1; i <= 400; i++) runs.push(runs[i - 1] + Math.hypot(...on(i / 400).map((v, q) => v - on((i - 1) / 400)[q])));
const backLong = runs[400], waterBack = (TUG.dry + TUG.load) * (Math.exp(2 * slow / TUG.ve) - 1), waterHome = TUG.dry * (Math.exp(2 * spin / TUG.ve) - 1), each = HOMES / OVER, tonnes = HOMES * TUG.load / 1000;

// ---- Its shape: lumps, craters and one stepped pit ----
const lump = (x, y, z) => { const i = Math.floor(x), j = Math.floor(y), k = Math.floor(z), s = (t) => t * t * (3 - 2 * t), a = s(x - i), b = s(y - j), c = s(z - k), h = (u, v, q) => hash(i + u, j + v, k + q), mx = (p, q, t) => p + (q - p) * t; return mx(mx(mx(h(0, 0, 0), h(1, 0, 0), a), mx(h(0, 1, 0), h(1, 1, 0), a), b), mx(mx(h(0, 0, 1), h(1, 0, 1), a), mx(h(0, 1, 1), h(1, 1, 1), a), b), c); };
const E1 = unit([0.35, 0.52, 0.78]), E2 = unit(cross(E1, [0.2, -0.9, 0.5])), E3 = cross(E1, E2);                                                       // which way its three axes lie
const ball = (k) => { const z = 2 * hash(k, 11) - 1, a = 2 * PI * hash(k, 12), r = Math.sqrt(1 - z * z); return [r * Math.cos(a), z, r * Math.sin(a)]; };
const HOLES = [...Array(420).keys()].map((k) => { const r = k < 3 ? [640, 470, 390][k] : 26 * (1 - hash(k, 13)) ** -0.52; return { c: k === 0 ? unit([-0.45, 0.75, -0.55]) : ball(k), r: Math.min(r, 330 + (k < 3 ? 400 : 0)), deep: 0.17 + 0.10 * hash(k, 14), old: hash(k, 15) }; });
const PIT = { c: unit([-0.86, 0.36, -0.10]), r: 460, steps: 9, step: 19 };                                                                             // J: the open pit where craft load: nine steps of 19 m
function radius(d, foot = 0) {
  const q = [dot(d, E1), dot(d, E2), dot(d, E3)]; let R = 1 / Math.sqrt((q[0] / ROCK.a) ** 2 + (q[1] / ROCK.b) ** 2 + (q[2] / ROCK.c) ** 2), h = 0; const R0 = R;
  const p = d.map((v) => v * R0); for (const [s, a] of [[1500, 330], [620, 130], [260, 46], [105, 17], [42, 7], [17, 2.8], [7, 1.1]]) { if (s < foot * 2) break; h += a * (lump(p[0] / s + 5.3, p[1] / s + 1.7, p[2] / s + 9.1) * 2 - 1); }
  for (const e of HOLES) { const c = dot(d, e.c); if (c < 0.6) continue; const l = Math.sqrt(2 * (1 - c)) * R0 / e.r; if (l > 1.9) continue; const soft = 0.55 + 0.45 * (1 - e.old); h += l < 1 ? e.r * soft * (-e.deep * 2 * (1 - l * l) + 0.09 * sm(0.72, 1, l)) : e.r * soft * 0.09 * (1 - sm(1, 1.9, l)); }
  const cut = Math.sqrt(2 * Math.max(0, 1 - dot(d, PIT.c))) * R0; let pit = 0; if (cut < PIT.r) { const u = (1 - cut / PIT.r) * (PIT.steps + 1), n = Math.min(PIT.steps, Math.floor(u) + sm(0, 0.16, u - Math.floor(u)) - 0); pit = 1; h = h * 0.25 * 1 - n * PIT.step; } else if (cut < PIT.r * 1.12) h *= 0.25 + 0.75 * sm(PIT.r, PIT.r * 1.12, cut);
  return [R0 + h, pit]; }
const at = (d, foot) => { const [r] = radius(d, foot); return [AT[0] + d[0] * r, AT[1] + d[1] * r, AT[2] + d[2] * r]; };
const normal = (d, foot) => { const e = Math.max(foot, 1.2) / 1500, u = unit(cross(d, Math.abs(d[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0])), v = cross(d, u), o = at(d, foot), a = at(unit([0, 1, 2].map((i) => d[i] + e * u[i])), foot), b = at(unit([0, 1, 2].map((i) => d[i] + e * v[i])), foot), n = unit(cross([0, 1, 2].map((i) => a[i] - o[i]), [0, 1, 2].map((i) => b[i] - o[i]))); return dot(n, d) < 0 ? n.map((q) => -q) : n; };

// ---- Where every craft is at one moment. Outward: straight on across the axis at the hull's speed, while its engine pushes it forward; both rings, turning opposite ways, throw from opposite sides. Back: a slow lane past the petals to the docks on the disc's back ----
function flights(t = 0) {
  const list = []; const n = Math.round(each * out); S.ours.made.forEach((g, i) => { const way = i ? 1 : -1, th = side0 - way * lift, p0 = [HULL * Math.cos(th), HULL * Math.sin(th)], q = [AT[1] - p0[0], AT[2] - p0[1]], l = Math.hypot(...q), dir = q.map((v) => v / l), wide = [-dir[1], dir[0]];
    for (let k = 0; k < n / 2; k++) { const u = (k + hash(k, i, 1)) / (n / 2), x0 = g.x + 40 + (g.len - 80) * Math.floor(hash(k, i, 2) * 35) / 34, where = (u) => { const aim = [(hash(k, i, 3) - 0.5) * 900, (hash(k, i, 4) - 0.5) * 1500], y = u * l * 0.86, x1 = AT[0] + aim[0] - 500, s = u < 0.28 ? u * u / 0.56 : u - 0.14, x = x0 + (x1 - x0) * Math.min(1, s / 0.86), at = [x, p0[0] + dir[0] * y + wide[0] * aim[1] * u, p0[1] + dir[1] * y + wide[1] * aim[1] * u]; return at; }; list.push({ at: where(u), was: where(Math.max(0, u - 0.022)), back: 0, u, burn: u < 0.28 || u > 0.72 }); } });
  const m = Math.round(each * backLong / slow), even = (u) => { const l = u * runs[400]; let i = 1; while (runs[i] < l && i < 400) i++; return on((i - 1 + (l - runs[i - 1]) / (runs[i] - runs[i - 1])) / 400); };
  for (let k = 0; k < m; k++) { const u = (k + hash(k, 5)) / m, p = even(u), a = 2 * PI * hash(k, 6), r = 260 * Math.sqrt(hash(k, 7)); list.push({ at: [p[0] + r * Math.cos(a), p[1] + r * Math.sin(a), p[2] + 0.6 * r * Math.sin(a + 1)], back: 1, u, burn: false }); }
  return list; }
module.exports = { ROCK, AT, FAR, EARTH, PIT, HOLES, radius, at, normal, flights, hash, lump, PATHS: { across, out }, TUG };

if (require.main === module) {
  const say = (s) => console.log(s), g0 = mu / (1500 ** 2), esc = Math.sqrt(2 * mu / 1500);
  say(`THE ROCK\n  ${f(2 * ROCK.a / 1e3, 1)} by ${f(2 * ROCK.b / 1e3, 1)} by ${f(2 * ROCK.c / 1e3, 1)} km of stony rock, ${f(kg / 1e12, 1)} billion t: ${f(kg / SHIP)} times the ship. It holds ${f(kg * ROCK.iron / 1e12, 1)} billion t of iron, as much as ${f(kg * ROCK.iron / SHIP)} such ships weigh`);
  say(`  it pulls with ${f(g0 * 1e3, 1)} mm/s2: a thing let go drops 1 m in ${f(Math.sqrt(2 / g0))} s, and a stone thrown faster than ${f(esc, 1)} m/s never comes back. So a net hangs over the pit`);
  say(`  nobody brings a rock like this to the Earth: the ship goes to it and flies along. Here it passes ${f(EARTH.km)} km off, on its own way, where the Earth looks ${f(EARTH.wide, 1)} degrees wide, ${f(EARTH.wide / 0.518, 1)} times the Moon in our sky`);
  say(`THE SHIP BESIDE IT\n  it can't hang still: it would fall into the rock in ${f(fall / 3600, 1)} hours. So it circles it, ${f(FAR / 1e3)} km from middle to middle, at ${f(lapV, 2)} m/s, once in ${f(lap / 3600)} hours, for no fuel (a circle is safe to ${f(EARTH.hill / 3 / 1e3)} km out while the Earth is that near)`);
  say(`  the circle leans ${LEAN} degrees, so once a lap the rock stands ${f(-AT[0] / 1e3, 1)} km ahead of the bow and ${f(side / 1e3, 1)} to one side. Its shadow then passes ${f(side - ROCK.a - HULL)} m or more clear of the rings; the petals' tips come within ${f(FAR - 5240 - ROCK.a)} m of the rock when it stands abeam`);
  say(`THE CRAFT: one tug a home, ${f(HOMES)}, all out within an hour, ${f(each, 1)} a second`);
  say(`  the ring throws them: a door lets go with ${f(spin)} m/s, and in ${f(out)} s that alone carries a craft the ${f(across / 1e3, 1)} km across to the rock. The engine adds ${f(axial(0))} to ${f(axial(5420))} m/s forward, then stops it: ${f(waterOut(0))} to ${f(waterOut(5420))} kg of water of the ${TUG.water} it holds`);
  say(`  back with ${TUG.load / 1000} t at ${slow} m/s, ${f(backLong / 1e3, 1)} km round the petals to the docks in ${f(backLong / slow / 60)} minutes, for ${f(waterBack)} kg; the empty craft hops home and matches the turning door for ${f(waterHome)}. ${f(waterOut(5420) + waterBack + waterHome)} at the most in all, so one tank does it`);
  say(`  one trip of them all brings ${f(tonnes)} t of rock, ${f(tonnes * ROCK.iron)} t of it iron. In the air at once: ${f(each * out)} on the way out, ${f(each * backLong / slow)} on the way back`);
}
