// The bones and muscles one figure shows under its skin, lent to another: shoulder blades, the furrow of the spine, kneecaps, shins, calves, the
// neck's tendons. A figure made from a few numbers (MHR) is right as a whole and smooth all over; a sculpted one (Blender's) has them. What is
// narrower than MM across on the sculpted figure, and is not on ours, goes onto ours along its own skin. Nothing of the chest, the lap or the
// seat is lent, and nothing of head, hands and feet, which every figure shares.
'use strict';
const MM = 50, MOST = 0.005, KEEP = new Set(['torso', 'neck', 'upper_arms', 'forearms', 'thighs', 'shins']);
const ramp = (x, from, to) => Math.min(1, Math.max(0, (x - from) / (to - from)));

/** Each point's normal, from the triangles round it. */
function normals(P, tris) {
  const N = new Float64Array(P.length);
  for (const [a, b, c] of tris) {
    const u = [0, 1, 2].map((k) => P[b * 3 + k] - P[a * 3 + k]), v = [0, 1, 2].map((k) => P[c * 3 + k] - P[a * 3 + k]);
    const n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    for (const i of [a, b, c]) for (let k = 0; k < 3; k++) N[i * 3 + k] += n[k];
  }
  for (let i = 0; i < N.length; i += 3) { const l = Math.hypot(N[i], N[i + 1], N[i + 2]) || 1; for (let k = 0; k < 3; k++) N[i + k] /= l; }
  return N;
}

/** How far each point stands out of a soft sheet through the skin round it (metres): a curved one, a + bs + ct + ds2 + est + ft2, laid by weights
 * that fall off over MM, through skin that faces the same way. A limb's own roundness is in the sheet; a kneecap is not. In the pit of a fold, where
 * the skin close by faces another way, a sheet means nothing: less and less counts there. */
function stands(P, N) {
  const n = P.length / 3, R = MM / 1000, far = (1.9 * R) ** 2, cells = new Map(), H = new Float64Array(n);
  const cell = (i, k) => Math.floor(P[i * 3 + k] / R), key = (x, y, z) => (x + 256) * 262144 + (y + 256) * 512 + z + 256;
  for (let i = 0; i < n; i++) { const k = key(cell(i, 0), cell(i, 1), cell(i, 2)); (cells.get(k) || cells.set(k, []).get(k)).push(i); }
  const A = new Float64Array(42), f = new Float64Array(6), x = new Float64Array(6);
  for (let i = 0; i < n; i++) {
    const [px, py, pz] = [P[i * 3], P[i * 3 + 1], P[i * 3 + 2]], [nx, ny, nz] = [N[i * 3], N[i * 3 + 1], N[i * 3 + 2]];
    let u = Math.abs(ny) < 0.9 ? [nz, 0, -nx] : [0, -nz, ny];
    const l = Math.hypot(...u) || 1;
    u = u.map((c) => c / l);
    const v = [ny * u[2] - nz * u[1], nz * u[0] - nx * u[2], nx * u[1] - ny * u[0]];
    A.fill(0);
    let [near, turned] = [1e-9, 0];
    for (let a = -2; a <= 2; a++) for (let b = -2; b <= 2; b++) for (let c = -2; c <= 2; c++) for (const j of cells.get(key(cell(i, 0) + a, cell(i, 1) + b, cell(i, 2) + c)) || []) {
      const dx = P[j * 3] - px, dy = P[j * 3 + 1] - py, dz = P[j * 3 + 2] - pz, d2 = dx * dx + dy * dy + dz * dz;
      const same = N[j * 3] * nx + N[j * 3 + 1] * ny + N[j * 3 + 2] * nz;
      if (d2 < 0.36 * R * R) { near++; if (same < 0.25) turned++; }
      if (d2 > far || same < 0.25) continue;
      const w = Math.exp(-d2 / (R * R)) * same, s = (dx * u[0] + dy * u[1] + dz * u[2]) / R, t = (dx * v[0] + dy * v[1] + dz * v[2]) / R, h = dx * nx + dy * ny + dz * nz;
      f[0] = 1; f[1] = s; f[2] = t; f[3] = s * s; f[4] = s * t; f[5] = t * t;
      for (let e = 0; e < 6; e++) { for (let g = e; g < 6; g++) A[e * 7 + g] += w * f[e] * f[g]; A[e * 7 + 6] += w * f[e] * h; }
    }
    for (let e = 0; e < 6; e++) { A[e * 7 + e] += 1e-6; for (let g = 0; g < e; g++) A[e * 7 + g] = A[g * 7 + e]; }
    for (let a = 0; a < 6; a++) for (let b = a + 1; b < 6; b++) { const m = A[b * 7 + a] / A[a * 7 + a]; for (let g = a; g < 7; g++) A[b * 7 + g] -= m * A[a * 7 + g]; }
    for (let a = 5; a >= 0; a--) { let s = A[a * 7 + 6]; for (let g = a + 1; g < 6; g++) s -= A[a * 7 + g] * x[g]; x[a] = s / A[a * 7 + a]; }
    H[i] = -x[0] * ramp(-turned / near, -0.25, -0.05);
  }
  return H;
}

/** Lends `theirs` relief to `ours` (both resting points, x y z by turns; `ours` is changed). `at`: each point's region, its twin on the other side,
 * the chest's two tips and the height between the legs. Returns the most it moved a point, in and out. */
function lend(ours, theirs, tris, at) {
  const N = normals(ours, tris), mine = stands(ours, N), lent = stands(theirs, normals(theirs, tris)), n = mine.length;
  const d = lent.map((h, i) => {
    if (!KEEP.has(at.region(i)) && at.region(i) !== 'hips') return 0;
    const p = [ours[i * 3], ours[i * 3 + 1], ours[i * 3 + 2]], up = p[1] - at.between;
    const chest = at.tips.reduce((w, t) => w * ramp(Math.hypot(...t.map((x, k) => x - p[k])), 0.07, 0.12), 1);
    return (h - mine[i]) * chest * (up < 0 ? ramp(-up, 0.07, 0.13) : ramp(up, 0.16, 0.22));
  });
  let most = [0, 0];
  for (let i = 0; i < n; i++) {
    const x = MOST * Math.tanh((d[i] + d[at.twin(i)]) / 2 / MOST); // in a fold of skin the sheet says little: never more than 5 mm
    most = [Math.min(most[0], x), Math.max(most[1], x)];
    for (let k = 0; k < 3; k++) ours[i * 3 + k] += N[i * 3 + k] * x;
  }
  return most;
}
module.exports = { lend };
