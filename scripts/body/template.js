// What a better figure is fitted with: MakeHuman's own shape of our two bodies, before any figure's movements: points, faces, which bone
// each point hangs on, and where the joints are.
'use strict';
const fs = require('fs');
const path = require('path');
const g = require('../gen-makehuman-body.js');
const NONE = { female: new Float64Array(19158 * 3), male: new Float64Array(19158 * 3) };
function make() {
  const out = g.build(g.DEFAULT_SRC, NONE),
    S = out.shared,
    res = { joints: S.joints, jointVerts: S.jointVerts, regions: S.regions, bodies: {}, raw: Float64Array.from(S.raw.slice(0, 13380).flat()) };
  const txt = fs.readFileSync(path.join(g.DEFAULT_SRC, '3dobjs/base.obj'), 'utf8');
  let group = '';
  const quads = [], groups = {};
  for (const l of txt.split('\n')) {
    if (l.startsWith('g '))
      group = l.slice(2).trim();
    else if (l.startsWith('f ')) {
      const f = l.slice(2).trim().split(/\s+/).map((x) => +x.split('/')[0] - 1);
      if (group === 'body') quads.push(f);
      for (const v of f) (groups[group] ||= new Set()).add(v);
    }
  }
  res.quads = quads;
  res.groups = Object.fromEntries(Object.entries(groups).map(([k, v]) => [k, [...v]]));
  res.weights = Array.from({ length: 13380 }, (_, i) => [...S.perVertex.get(i)].sort((a, b) => b[1] - a[1]).slice(0, 4));
  for (const b of Object.values(out.bodies)) {
    const at = b.rig.map(() => [0, 0, 0]);
    b.rig.forEach((r, i) => { at[i] = r.parent == null ? r.t : r.t.map((x, k) => x + at[r.parent][k]); });
    res.parents = b.rig.map((r) => r.parent);
    res.bodies[b.gender] = { P: b.base.made, joints: at, height: b.height };
  }
  return res;
}
module.exports = make();
