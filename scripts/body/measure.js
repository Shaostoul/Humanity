#!/usr/bin/env node
// node scripts/body/measure.js
// The people's limbs by the tape, in centimetres, and how far each is from the mean of measured people of the same height: 1,986 women and 4,082
// men of the US Army's survey of 2012 (ANSUR II, NATICK/TR-15/007; docs/design/bodies-from-bones.md names the page). Our people are slim, soldiers
// are not and were measured with a tensed upper arm and forearm, so girths of flesh may read up to a fifth less; hands, feet, head, wrists and
// ankles are bone and should be near 0. What is off is mended by weight in limbs.json.
const g = require('../gen-makehuman-body.js');
const SURVEY = {
  female: { stature: 162.85, hand: 18.11, foot: 24.63, 'head breadth': 14.78, neck: 32.98, biceps: 30.56, forearm: 26.41, wrist: 15.48, 'lower thigh': 40.07, calf: 37.33, ankle: 21.57 },
  male: { stature: 175.62, hand: 19.33, foot: 27.12, 'head breadth': 15.43, neck: 39.76, biceps: 35.81, forearm: 31.01, wrist: 17.59, 'lower thigh': 40.93, calf: 39.23, ankle: 22.93 },
};
const SKIN = 13380; // the points after these carry clothes
const sub = (a, b) => a.map((x, i) => x - b[i]), dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], len = (a) => Math.hypot(...a);
const norm = (a) => { const l = len(a); return a.map((x) => x / l); }, lerp = (a, b, t) => a.map((x, i) => x + (b[i] - x) * t);
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];

/** As a tape lies round points in a plane: the length of their hull. */
function tape(pts, n) {
  const u = norm(cross(n, Math.abs(n[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0])), v = cross(n, u);
  const q = pts.map((p) => [dot(p, u), dot(p, v)]).sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const half = (l) => l.reduce((h, p) => {
    while (h.length > 1 && (h.at(-1)[0] - h.at(-2)[0]) * (p[1] - h.at(-2)[1]) - (h.at(-1)[1] - h.at(-2)[1]) * (p[0] - h.at(-2)[0]) <= 0) h.pop();
    return [...h, p];
  }, []);
  const h = [...half(q).slice(0, -1), ...half([...q].reverse()).slice(0, -1)];
  return h.reduce((s, p, i) => s + Math.hypot(p[0] - h[(i + 1) % h.length][0], p[1] - h[(i + 1) % h.length][1]), 0);
}

const { bodies } = g.build(g.DEFAULT_SRC);
for (const [name, body] of Object.entries(bodies)) {
  const P = body.base.P0.slice(0, SKIN), at = {}, place = [];
  body.rig.forEach((j, i) => { place[i] = j.parent == null ? j.t : j.t.map((x, k) => x + place[j.parent][k]); at[j.name] = place[i]; });
  const { tris } = body.base;
  const round = (a, b, t) => {
    const c = lerp(at[a], at[b], t), n = norm(sub(at[b], at[a])), pts = [];
    for (const f of tris) for (let i = 0; i < 3; i++) {
      const p = P[f[i]], q = P[f[(i + 1) % 3]], dp = dot(sub(p, c), n), dq = dot(sub(q, c), n);
      if (dp * dq < 0) { const x = lerp(p, q, dp / (dp - dq)); if (len(sub(x, c)) < 0.12) pts.push(x); }
    }
    return tape(pts, n);
  };
  const along = (pick, a, b, from, to) => pick(...Array.from({ length: 9 }, (_, i) => round(a, b, from + ((to - from) * i) / 8)));
  const ys = P.map((p) => p[1]), top = Math.max(...ys), sole = P.filter((p) => p[0] > 0 && p[1] < 0.06);
  const out = norm(sub(at['finger3-3.L'], at['wrist.L'])), crown = P.filter((p) => p[1] > top - 0.1).map((p) => p[0]);
  const ours = {
    stature: top - Math.min(...ys),
    hand: Math.max(...P.filter((p) => p[0] > 0 && len(sub(p, at['wrist.L'])) < 0.3).map((p) => dot(sub(p, at['wrist.L']), out))),
    foot: Math.max(...sole.map((a) => Math.max(...sole.map((b) => Math.hypot(a[0] - b[0], a[2] - b[2]))))),
    'head breadth': Math.max(...crown) - Math.min(...crown),
    neck: along(Math.min, 'neck01', 'head', 0.2, 0.8),
    biceps: along(Math.max, 'upperarm01.L', 'lowerarm01.L', 0.6, 0.8),
    forearm: along(Math.max, 'lowerarm01.L', 'wrist.L', 0.1, 0.3),
    wrist: along(Math.min, 'lowerarm01.L', 'wrist.L', 0.85, 1),
    'lower thigh': along(Math.min, 'upperleg01.L', 'lowerleg01.L', 0.8, 0.9),
    calf: along(Math.max, 'lowerleg01.L', 'foot.L', 0.2, 0.4),
    ankle: along(Math.min, 'lowerleg01.L', 'foot.L', 0.7, 0.9),
  };
  console.log(`${name}, ${(ours.stature * 100).toFixed(1)} cm tall`);
  for (const [what, cm] of Object.entries(SURVEY[name]).slice(1)) {
    const theirs = (cm / SURVEY[name].stature) * ours.stature * 100, mine = ours[what] * 100;
    console.log(`  ${what.padEnd(13)}${mine.toFixed(1).padStart(6)}${theirs.toFixed(1).padStart(7)}${`${((mine / theirs - 1) * 100).toFixed(0)} %`.padStart(7)}`);
  }
}
