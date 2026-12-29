// The shape of the suit's sealed helmet (docs/design/bodies-from-bones.md, "The helmet"): a slim shell with a black
// mirror visor, a ring at the neck and the soft joint between them. Numbers of our own, metres, on the base mesh both
// bodies share. scripts/gen-helmet.js binds it to that mesh and paints it.
//
// Four pieces, each a grid of points `at` with a picture place `uv`, and what each point goes with:
//   shell   round the head from the middle of the visor out to the back; goes with the head
//   hubs    the visor's two hinges, over the ears; go with the head
//   ring    round the neck on the shoulders; goes with the neck's foot
//   joint   from the ring up into the shell; from the one to the other
//   cowl    from the suit's hem up to the ring; from the body to the ring
'use strict';

const { sub, add, mul, dot, len, norm, cross } = require('./suit-shape.js');

/** The shell's middle, and how far it reaches from there: to the sides, up, down, forward, back. */
const MIDDLE = [0, 1.567, 0.055];
const REACH = { side: 0.118, up: 0.139, down: 0.143, front: 0.147, back: 0.127 };
/** How square its curves are: 2 is an egg, more is squarer. */
const SQUARE = 2.35;
/** The visor's opening: degrees to each side, up and down of straight ahead, and how square its corners are. */
const VISOR = { side: 80, up: 31, down: 36, square: 3.4 };
/** Points round the visor and the ring (an even number); rows of the visor from its middle out. */
const ROUND = 96;
const VISOR_ROWS = 14;
/** The visor's edge, its seal and the shell's lip: [metres out from the edge, metres off the shell's curve]. */
const EDGE = [[-0.005, -0.0012], [-0.0018, -0.0014], [-0.0005, -0.0022], [0.0004, -0.0036], [0.0022, -0.0036], [0.0028, -0.0008], [0.0040, 0.0004], [0.0058, 0.0006], [0.010, 0.0004], [0.0155, 0.0002], [0.018, 0], [0.030, 0]];
const SHELL_ROWS = 26;
/** The ring: its middle, how wide it is and how far it leans forward (radians). */
const RING = { at: [0, 1.3925, 0.031], side: 0.0905, front: 0.0945, leans: 0.15 };

const rad = Math.PI / 180;
const clamp = (x, a = 0, b = 1) => Math.min(Math.max(x, a), b);
const smooth = (x) => { const t = clamp(x); return t * t * (3 - 2 * t); };
const way = (a, e) => [Math.sin(a) * Math.cos(e), Math.sin(e), Math.cos(a) * Math.cos(e)];

/** 1 on the shell, less inside it. */
function filled(p) {
  const [x, y, z] = sub(p, MIDDLE);
  const chin = smooth(-y / REACH.down), brow = smooth(y / REACH.up), ahead = smooth(z / REACH.front);
  const side = REACH.side * (1 - 0.09 * chin) * (1 - 0.05 * ahead);
  const deep = z > 0 ? REACH.front * (1 - 0.06 * chin - 0.03 * brow) : REACH.back * (1 - 0.12 * chin);
  const high = y > 0 ? REACH.up : REACH.down;
  const s = (v, r) => Math.abs(v / r) ** SQUARE;
  return s(x, side) + s(y, high) + s(z, deep);
}

/** Where a way from the middle meets the shell, and which way the shell faces there. */
function on(d) {
  let [near, far] = [0.03, 0.35];
  for (let i = 0; i < 40; i++) { const m = (near + far) / 2; if (filled(add(MIDDLE, mul(d, m))) < 1) near = m; else far = m; }
  const p = add(MIDDLE, mul(d, near)), e = 1e-4;
  const n = norm([0, 1, 2].map((k) => { const h = [0, 0, 0]; h[k] = e; return filled(add(p, h)) - filled(sub(p, h)); }));
  return { p, n };
}

/** The visor's edge at a turn round it: 0 is to the wearer's left (+x), a quarter is up. */
function edge(turn) {
  const [c, s] = [Math.cos(turn), Math.sin(turn)], q = 2 / VISOR.square;
  return [Math.sign(c) * Math.abs(c) ** q * VISOR.side * rad, Math.sign(s) * Math.abs(s) ** q * (s > 0 ? VISOR.up : VISOR.down) * rad];
}

const slerp = (a, b, t) => { const w = Math.acos(clamp(dot(a, b), -1, 1)); return norm(add(mul(a, Math.sin((1 - t) * w)), mul(b, Math.sin(t * w)))); };
const turns = Array.from({ length: ROUND }, (_, k) => (k / ROUND) * 2 * Math.PI);

/** The shell from the middle of the visor to the back of the head: { rows of points }, each { p, off (metres from the visor's edge) }. */
function shell() {
  // Even steps along the visor's edge, not of the turn: the corners would take most points.
  const fine = Array.from({ length: 2881 }, (_, k) => on(way(...edge((k / 2880) * 2 * Math.PI))).p);
  const along = [0];
  for (let k = 1; k < fine.length; k++) along.push(along[k - 1] + len(sub(fine[k], fine[k - 1])));
  const even = turns.map((t) => { const want = (t / (2 * Math.PI)) * along.at(-1); const k = along.findIndex((a) => a >= want); return (k / 2880) * 2 * Math.PI; });
  const back = norm([0, 0.10, -1]);
  const lines = even.map((t) => {
    const [a, e] = edge(t);
    const inner = (r) => on(way(a * r, e * r)), outer = (r) => on(slerp(way(a, e), back, r));
    const sum = (f) => { const l = [0]; let q = f(0).p; for (let i = 1; i <= 160; i++) { const p = f(i / 160).p; l.push(l[i - 1] + len(sub(p, q))); q = p; } return l; };
    const [li, lo] = [sum(inner), sum(outer)];
    const find = (l, m) => { const k = clamp(l.findIndex((x) => x >= m), 1, 160); return (k - 1 + (m - l[k - 1]) / (l[k] - l[k - 1])) / 160; };
    const at = (m, lift) => { const { p, n } = m < 0 ? inner(find(li, li[160] + m)) : outer(find(lo, m)); return { p: add(p, mul(n, lift)), off: m }; };
    const [first, last] = [EDGE[0][0], EDGE.at(-1)[0]];
    return [
      ...Array.from({ length: VISOR_ROWS }, (_, k) => at(-li[160] + (li[160] + first) * ((k + 0.35) / VISOR_ROWS), EDGE[0][1])),
      ...EDGE.map(([m, lift]) => at(m, lift)),
      ...Array.from({ length: SHELL_ROWS - 1 }, (_, k) => at(last + (lo[160] - last) * ((k + 1) / SHELL_ROWS), 0)),
    ].map((x) => ({ ...x, whole: lo[160] }));
  });
  return { lines, middle: (() => { const { p, n } = on([0, 0, 1]); return add(p, mul(n, EDGE[0][1])); })(), back: on(back).p };
}

/** A hinge: turned round the shell's own facing at a way from its middle. */
function hub(side) {
  const { p, n } = on(way(side * 97 * rad, 0.5 * rad));
  const u = norm(cross([0, 1, 0], n)), v = cross(n, u);
  // [metres from its middle, metres off the shell]
  const profile = [[0.0205, -0.004], [0.0205, 0.0022], [0.0196, 0.0034], [0.0168, 0.0038], [0.0160, 0.0032], [0.0150, 0.0032], [0.0142, 0.0040], [0.0060, 0.0044], [0.0052, 0.0034], [0, 0.0034]];
  const N = 32;
  return profile.map(([r, h]) => Array.from({ length: N }, (_, k) => { const t = (k / N) * 2 * Math.PI; return { p: add(add(p, mul(n, h)), add(mul(u, r * Math.cos(t)), mul(v, r * Math.sin(t)))), r, h }; }));
}

/** The ring's frame at a turn round the neck (0 is straight ahead): its middle line, outward and up. */
function ringAt(t) {
  const up = [0, Math.cos(RING.leans), Math.sin(RING.leans)], ahead = cross([1, 0, 0], up);
  const out = add(mul([1, 0, 0], Math.sin(t) / RING.side), mul(ahead, Math.cos(t) / RING.front));
  const p = add(RING.at, add(mul([1, 0, 0], Math.sin(t) * RING.side), mul(ahead, Math.cos(t) * RING.front)));
  return { p, out: norm(out), up };
}
/** The ring's outline: [metres out from its middle line, metres up]. */
const RING_OUTLINE = [[-0.004, -0.0085], [0.0035, -0.0085], [0.0055, -0.0070], [0.0062, -0.0045], [0.0062, -0.0010], [0.0050, -0.0004], [0.0050, 0.0008], [0.0062, 0.0014], [0.0062, 0.0050], [0.0052, 0.0072], [0.0030, 0.0085], [-0.005, 0.0085]];
/** The joint between ring and shell: its folds, then into the shell. */
const JOINT_OUTLINE = [[-0.004, 0.0075], [0.0005, 0.0105], [0.0010, 0.0130], [-0.0030, 0.0155], [-0.0030, 0.0170], [0.0005, 0.0195], [0.0005, 0.0220], [-0.0040, 0.0245], [-0.0045, 0.0265], [-0.0015, 0.0290], [-0.0020, 0.0320], [-0.0050, 0.0420], [-0.012, 0.0600]];
const ringRow = ([r, h]) => turns.map((t) => { const { p, out, up } = ringAt(t); return { p: add(p, add(mul(out, r), mul(up, h))), h }; });

module.exports = { MIDDLE, REACH, VISOR, ROUND, VISOR_ROWS, EDGE, SHELL_ROWS, RING, RING_OUTLINE, JOINT_OUTLINE, shell, hub, ringAt, ringRow, turns, on, way, smooth, clamp };
