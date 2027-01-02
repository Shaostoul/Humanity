// One figure on its way to another: the flesh goes, the bones stay. A figure made from a few numbers (MHR's man) is right in its lengths, which are
// measured people's, and a little flat; a sculpted one (Blender's) is full, on bones of its own. Each point of the other is first brought to where
// our bones are, by the bones it hangs on, and ours then goes a part of the way to it. Only the shoulders may grow wider: the whole arm goes out with
// them, hand and all. Head, hands and feet keep their form; what hangs half on them goes half.
'use strict';

const STAY = /^(head|jaw|eye|wrist|finger|foot|toe)/;

/** `ours` and `theirs`: resting points, x y z by turns (`ours` is changed). `joints`: where each joint is in either, and how the skeleton hangs
 * together: names, parents, each point's bones with their weights, and the joint a bone runs to. `part`: how far a point goes, 0 none of
 * the way, 1 all of it.
 * Returns how far each of our joints goes with it. */
function toward(ours, theirs, { names, parents, weights, child }, joints, part) {
  const arm = (j) => (j < 0 || j === undefined ? -1 : /^upperarm01/.test(names[j]) ? j : arm(parents[j]));
  const wider = names.map((_, j) => { const a = arm(j); return a < 0 ? 0 : joints.theirs[a][0] - joints.ours[a][0]; });
  // how far each joint of theirs is from where ours may go
  const off = names.map((_, j) => joints.theirs[j].map((x, k) => x - joints.ours[j][k] - (k ? 0 : wider[j])));
  for (let i = 0; i < weights.length; i++) {
    const far = part(ours[i * 3], ours[i * 3 + 1], ours[i * 3 + 2]);
    const p = [0, 1, 2].map((k) => theirs[i * 3 + k]), shift = [0, 0, 0];
    let [all, goes, out] = [0, 0, 0];
    for (const [j, w] of weights[i]) {
      const c = child(j);
      let t = 0;
      if (c !== undefined) {
        const a = joints.theirs[j], b = joints.theirs[c], along = b.map((x, k) => x - a[k]), l = along.reduce((s, x) => s + x * x, 0) || 1;
        t = Math.min(1, Math.max(0, along.reduce((s, x, k) => s + x * (p[k] - a[k]), 0) / l));
      }
      for (let k = 0; k < 3; k++) shift[k] += w * (off[j][k] + (c === undefined ? 0 : (off[c][k] - off[j][k]) * t));
      all += w;
      if (STAY.test(names[j])) out += w * wider[j];
      else goes += w;
    }
    for (let k = 0; k < 3; k++) ours[i * 3 + k] += (far * (goes * (p[k] - shift[k] / all - ours[i * 3 + k]) + (k ? 0 : out))) / all;
  }
  return wider.map((x, j) => [part(...joints.ours[j]) * x, 0, 0]);
}
module.exports = { toward };
