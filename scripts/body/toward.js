// One figure on its way to another: the flesh goes, the bones stay. A figure made from a few numbers (MHR's man) is right in its lengths, which are
// measured people's, and a little flat; a sculpted one (Blender's) is full, on bones of its own. Each point of the other is first brought to where
// our bones are, by the bones it hangs on, and ours then goes a part of the way to it. Only the shoulders may grow wider: the arm goes out whole.
// Head, hands and feet stay as they are; what hangs half on them goes half.
'use strict';

const STAY = /^(head|jaw|eye|wrist|finger|foot|toe)/;

/** `ours` and `theirs`: resting points, x y z by turns (`ours` is changed). `joints`: where each joint is in either, `bones` how the skeleton hangs
 * together (names, parents, and each point's bones with their weights). `part`: 0 none of the way, 1 all of it. */
function toward(ours, theirs, { names, parents, weights, child }, joints, part) {
  const arm = (j) => (j < 0 || j === undefined ? -1 : /^upperarm01/.test(names[j]) ? j : arm(parents[j]));
  // how far each joint of theirs is from ours; what the shoulder is out by goes along
  const off = names.map((_, j) => {
    const d = joints.theirs[j].map((x, k) => x - joints.ours[j][k]), a = arm(j);
    d[0] = a < 0 ? (/leg|foot|toe/.test(names[j]) ? d[0] : 0) : d[0] - (joints.theirs[a][0] - joints.ours[a][0]);
    return d;
  });
  for (let i = 0; i < weights.length; i++) {
    const p = [0, 1, 2].map((k) => theirs[i * 3 + k]), shift = [0, 0, 0];
    let [all, goes] = [0, 0];
    for (const [j, w] of weights[i]) {
      const c = child(j);
      let t = 0;
      if (c !== undefined) {
        const a = joints.theirs[j], b = joints.theirs[c], along = b.map((x, k) => x - a[k]), l = along.reduce((s, x) => s + x * x, 0) || 1;
        t = Math.min(1, Math.max(0, along.reduce((s, x, k) => s + x * (p[k] - a[k]), 0) / l));
      }
      for (let k = 0; k < 3; k++) shift[k] += w * (off[j][k] + (c === undefined ? 0 : (off[c][k] - off[j][k]) * t));
      all += w;
      if (!STAY.test(names[j])) goes += w;
    }
    for (let k = 0; k < 3; k++) ours[i * 3 + k] += ((part * goes) / all) * (p[k] - shift[k] / all - ours[i * 3 + k]);
  }
}
module.exports = { toward };
