// Camera paths for films of the ship, by formula (2026-12-26). The engine's movie mode (src/engine/movie.rs) flies a
// list of points; this makes the list from a few numbers in scripts/films.json, so that the same flight can be
// filmed again whenever the ship has grown a new part. Checked without the game: node scripts/lib/film-path.js
//
// TWO KINDS.
//   golden_spiral  round the ship from outside, always looking at `center`. The distance is start_m * phi^(-turn / 90
//                  degrees): 1.618 times nearer each quarter turn, 6.85 times each whole one. The angle between the way
//                  and the look is the same all along (73 degrees), so the ship stays at one place in a side window
//                  while it grows. Its plane goes through the ship's axis and is leaned `tilt_deg` about it. The last
//                  `ease_s` seconds slow the turn down to nothing and go straight in to `end_m`. It goes over the side
//                  away from Earth first, or with `earth_side_first` the other way round.
//   way_in         from high over the ring's floor down to a point of a home, each second the same share nearer.
//
// WHY THE SPIRAL'S PLANE GOES THROUGH THE AXIS. Ship metres are the ring's floor laid flat (crates/humanity-ship/src/
// floor.rs): a place is read on the plate its z lies on, that plate going on flat. Far outside, the plates' strips
// stand kilometres apart, so only a path that keeps one plate's z is a smooth one: a plane through the axis.
//
// WHY THE LOOK NEEDS A NUMBER FROM THE RUNNING GAME. Off the ship the yaw and the pitch are in the world's axes, not the
// ship's (station/ride.rs), so the way the ship points has to be known: `radial`, the angle of the ship's place round
// Earth, measured once a boot (films.js). With the ship's bow along its orbit (attitude yaw 90) the world's up is square to
// its axis and to the Earth, and the horizon never tips.

const PHI = (1 + Math.sqrt(5)) / 2;
const RAD = Math.PI / 180;
// The world ship's floor (data/ship/gen_rules.ron): 64 blocks of a cross path and four cells; every eighth path is wide.
const BLOCKS = 64, EVERY = 8, PER = 4, TOWN = 11.5, PATH = 7.5, CELL = 55;
const GROUP = TOWN + (EVERY - 1) * PATH + EVERY * PER * CELL;
const R = (GROUP * BLOCKS) / EVERY / (2 * Math.PI);
const LEVEL = 0.6; // the ground lies this far under the homes' floor

/** Plate `n` of the floor: its two edges on the plane, its middle, and how far round the ring it is turned, radians. */
function plate(n) {
  const per = PER + 1, inGroup = per * EVERY, g = Math.floor(n / inGroup), k = n - g * inGroup;
  let z = g * GROUP - TOWN;
  for (let i = 0; i < k; i++) z += i % per ? CELL : i ? PATH : TOWN;
  const wide = k % per ? CELL : k ? PATH : TOWN;
  return { n, z: [z, z + wide], mid: z + wide / 2, turn: (z + wide / 2 + TOWN / 2) / R };
}
/** The cell's plate whose turn is nearest to `turn`, radians. */
function plateNear(turn) {
  let best = null;
  for (let n = -160; n <= 160; n++) {
    const p = plate(n);
    if (p.z[1] - p.z[0] === CELL && (!best || Math.abs(p.turn - turn) < Math.abs(best.turn - turn))) best = p;
  }
  return best;
}

const smooth = (u) => { const v = Math.min(1, Math.max(0, u)); return v * v * v * (v * (6 * v - 15) + 10); };
/** The integral of 1 - smooth(u) from 0 to u: how far a turn that slows down this way still goes. */
const slowing = (u) => { const v = Math.min(1, Math.max(0, u)); return v - (v ** 6 - 3 * v ** 5 + 2.5 * v ** 4); };

/** The spiral at `t` seconds: the angle from ahead of the bow (over the side away from Earth first), degrees, and the distance. */
function spiralAt(f, t) {
  const whole = f.turns * 360, steady = f.seconds - f.ease_s;
  const rate = whole / (steady + f.ease_s * slowing(1));
  const turn = t <= steady ? rate * t : rate * (steady + f.ease_s * slowing((t - steady) / f.ease_s));
  const spiral = f.start_m * PHI ** (-turn / 90), last = f.start_m * PHI ** (-whole / 90);
  const push = smooth((t - steady) / f.ease_s);
  return { turn, rate, m: spiral * (1 + (f.end_m / last - 1) * push) };
}

/** Where a way in is at `t`: nearer by the same share each second, slowing at the end. */
function wayInAt(f, t) {
  const fall = Math.log(f.from_m / f.to_m), steady = f.seconds - f.ease_s;
  const gone = t <= steady ? t : steady + f.ease_s * slowing((t - steady) / f.ease_s);
  const m = f.from_m * Math.exp((-fall * gone) / (steady + f.ease_s * slowing(1)));
  const share = Math.log(m / f.to_m) / fall;
  const down = (f.down_deg[1] + (f.down_deg[0] - f.down_deg[1]) * smooth(share)) * RAD;
  const flat = m * Math.cos(down), aside = Math.atan2(f.side_m, flat);
  return { m, down, aside, flat };
}

const look = (d) => { const l = Math.hypot(...d); return [Math.atan2(d[0], -d[2]), Math.asin(d[1] / l)]; };

/** The film's points for the movie mode: [t, x, y, z, yaw, pitch]. `radial` only for a path off the ship. */
function points(f, { radial = 0, every_s = f.every_s || 0.1 } = {}) {
  const out = [], n = Math.round(f.seconds / every_s);
  let was = null;
  for (let i = 0; i <= n; i++) {
    const t = i * every_s;
    let p, yaw, pitch;
    if (f.kind === "golden_spiral") {
      const on = plateNear(-f.tilt_deg * RAD), s = spiralAt(f, t), a = (f.earth_side_first ? -1 : 1) * s.turn * RAD;
      p = [f.center_x - s.m * Math.cos(a), R - LEVEL + s.m * Math.sin(a), on.mid];
      // The look in the plate's axes, then in the home's plate's (the ship's), then in the world's.
      const lean = plate(1).turn - on.turn, d = [Math.cos(a), -Math.sin(a) * Math.cos(lean), -Math.sin(a) * Math.sin(lean)];
      const [c, si] = [Math.cos(radial), Math.sin(radial)];
      const out3 = [c, 0, -si], ahead = [-si, 0, -c]; // away from Earth; along the orbit
      [yaw, pitch] = look([0, 1, 2].map((k) => -d[0] * ahead[k] + d[1] * out3[k] + d[2] * (k === 1 ? 1 : 0)));
    } else if (f.kind === "way_in") {
      const w = wayInAt(f, t), [x, y, z] = f.to;
      const d = [Math.cos(w.aside) * Math.cos(w.down), -Math.sin(w.down), Math.sin(w.aside) * Math.cos(w.down)];
      p = [x - w.m * d[0], y - w.m * d[1], z - w.m * d[2]];
      [yaw, pitch] = look(d);
    } else throw new Error(`no such kind of path: ${f.kind}`);
    while (was !== null && yaw - was > Math.PI) yaw -= 2 * Math.PI;
    while (was !== null && yaw - was < -Math.PI) yaw += 2 * Math.PI;
    was = yaw;
    out.push([t, ...p, yaw, pitch].map((v, k) => +v.toFixed(k < 4 ? 3 : 6)));
  }
  return out;
}

/** The fastest the look turns, degrees a second, and the most its speed changes from one point to the next. */
function calm(keys) {
  let turn = 0, jump = 0, last = null;
  const dir = (k) => [Math.sin(k[4]) * Math.cos(k[5]), Math.sin(k[5]), -Math.cos(k[4]) * Math.cos(k[5])];
  for (let i = 1; i < keys.length; i++) {
    const [a, b] = [dir(keys[i - 1]), dir(keys[i])], x = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    const dt = keys[i][0] - keys[i - 1][0], w = x.map((v) => v / dt / RAD);
    turn = Math.max(turn, Math.hypot(...w));
    if (last) jump = Math.max(jump, Math.hypot(...w.map((v, k) => v - last[k])));
    last = w;
  }
  return { turn, jump };
}

module.exports = { points, spiralAt, wayInAt, plate, plateNear, calm, PHI, R };

if (require.main === module) {
  const { films } = JSON.parse(require("fs").readFileSync(require("path").join(__dirname, "..", "films.json"), "utf8"));
  let bad = 0;
  const say = (ok, m) => { if (!ok) bad++; console.log(`${ok ? "ok  " : "BAD "} ${m}`); };
  for (const f of films) {
    const k = points(f, { radial: 1 }), c = calm(k), z = k.map((q) => q[3]);
    say(c.turn <= 20, `${f.id}: ${f.seconds} s, ${k.length} points, the look turns at most ${c.turn.toFixed(1)} degrees a second (20 allowed)`);
    say(c.jump <= 1.5, `${f.id}: from one point to the next that changes by at most ${c.jump.toFixed(2)} degrees a second`);
    const on = f.kind === "golden_spiral" ? plateNear(-f.tilt_deg * RAD) : plate(1);
    say(z.every((v) => v > on.z[0] && v < on.z[1]), `${f.id}: every point is over plate ${on.n} (z ${on.z.join(" to ")}), turned ${(on.turn / RAD).toFixed(1)} degrees`);
    if (f.kind === "golden_spiral") for (const t of [0, 0.25, 0.5, 0.75, 1]) { const s = spiralAt(f, t * f.seconds); console.log(`       ${(t * f.seconds).toFixed(1)} s: turned ${s.turn.toFixed(0)}, ${(s.m / 1000).toFixed(1)} km away`); }
    else for (const i of [0, 20, 40, 60, 70, 80, 90, 100, 110, 120].filter((i) => i < k.length)) console.log(`       ${k[i].map((v) => v.toFixed(1)).join("  ")}`);
  }
  process.exit(bad ? 1 : 0);
}
