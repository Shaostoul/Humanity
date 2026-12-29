#!/usr/bin/env node
// THE FOLDS OF CLOTHES THAT HAD NONE (bodies from bones, 2026-12-25; docs/design/bodies-from-bones.md, "Folds in cloth").
// scripts/cloth-folds.json names the garments and of what cloth they are; scripts/lib/cloth-folds.js lets each hang on the
// body it was made for. Written: assets/models/characters/makehuman/garments/<id>/<id>_folds.png, a normal map with the
// light that gets into the folds as its alpha, which scripts/gen-makehuman-look.js lays over the garment's own maps when it
// packs its texture. It needs nothing but the repo. After it: node scripts/gen-makehuman-look.js (and --pack DIR for the
// optional larger textures).
//
//   node scripts/gen-cloth-folds.js                  write all of them (about 20 seconds)
//   node scripts/gen-cloth-folds.js --only ID        only that one
//   node scripts/gen-cloth-folds.js --check          exit 1 if a committed one differs from what this makes

'use strict';
const fs = require('fs');
const os = require('os');
const path = require('path');
const { Worker, isMainThread, parentPort, workerData } = require('worker_threads');
const folds = require('./lib/cloth-folds.js');
const png = require('./lib/png.js');

const ROOT = path.join(__dirname, '..');
const BODIES = path.join(ROOT, 'assets/models/characters/makehuman');
const RECIPE = JSON.parse(fs.readFileSync(path.join(__dirname, 'cloth-folds.json'), 'utf8'));
const { add, sub, mul, dot } = folds;

/** Reads the converters' little-endian files (their layouts: gen-makehuman-body.js and gen-makehuman-look.js). */
class Reader {
  constructor(file) { this.b = fs.readFileSync(file); this.p = 8; }
  u32() { this.p += 4; return this.b.readUInt32LE(this.p - 4); }
  f32() { this.p += 4; return this.b.readFloatLE(this.p - 4); }
  u8() { return this.b[this.p++]; }
  u16() { this.p += 2; return this.b.readUInt16LE(this.p - 2); }
  three(what) { return [this[what](), this[what](), this[what]()]; }
}

/** A garment's file: its binding to the body, its skin, its corners [point, u, v] and its triangles over the corners. */
function readGarment(id) {
  const r = new Reader(path.join(BODIES, `garments/${id}/${id}.bin`));
  const [bound, drawn, indices] = r.three('u32');
  r.u32();
  const scale = [0, 1, 2].map(() => [r.u32(), r.u32(), r.f32()]);
  const bind = Array.from({ length: bound }, () => ({ v: r.three('u32'), w: r.three('f32'), d: r.three('f32') }));
  r.p += bound * 12;
  const skin = Array.from({ length: bound }, () => {
    const joints = [r.u8(), r.u8(), r.u8(), r.u8()];
    return joints.map((j) => [j, r.u16() / 65535]);
  });
  const corners = Array.from({ length: drawn }, () => [r.u32(), r.f32(), r.f32()]);
  const idx = Array.from({ length: indices }, () => r.u32());
  return { bound, scale, bind, skin, corners, idx };
}

/** A body: its base mesh's points, and each joint's name, parent and place. */
function readBody(name) {
  const r = new Reader(path.join(BODIES, `${name}.base.bin`));
  const n = r.u32();
  r.u32(); r.u32();
  const base = Array.from({ length: n }, () => r.three('f32'));
  const s = new Reader(path.join(BODIES, 'makehuman_base.bin'));
  s.p += 4 + n * 12;
  const about = Array.from({ length: s.u32() }, () => Array.from({ length: s.u32() }, () => s.u32()));
  const gltf = JSON.parse(fs.readFileSync(path.join(BODIES, `${name}.gltf`), 'utf8'));
  const nodes = gltf.skins[0].joints;
  const parent = new Map(gltf.nodes.flatMap((x, i) => (x.children || []).map((c) => [c, i])));
  const joints = nodes.map((node, j) => ({
    name: gltf.nodes[node].name,
    up: nodes.indexOf(parent.get(node)),
    at: mul(about[j].reduce((sum, i) => add(sum, base[i]), [0, 0, 0]), 1 / about[j].length),
  }));
  return { base, joints };
}

/** The garment as MakeHuman puts it on that body, arms out. */
function putOn(g, { base }) {
  const size = g.scale.map(([a, b, d], k) => Math.abs(base[a][k] - base[b][k]) / d);
  return g.bind.map(({ v, w, d }) => add(add(add(mul(base[v[0]], w[0]), mul(base[v[1]], w[1])), mul(base[v[2]], w[2])), d.map((x, k) => x * size[k])));
}

/** The same with each upper arm let down by `deg`: what hangs on an arm turns about its shoulder, as far as it hangs on it. */
function armsDown(g, points, { joints }, deg) {
  const turn = (deg * Math.PI) / 180;
  const [c, s] = [Math.cos(turn), Math.sin(turn)];
  const arm = joints.map((_, j) => {
    for (let k = j; k >= 0; k = joints[k].up) if (/^upperarm01\./.test(joints[k].name)) return k;
    return -1;
  });
  return points.map((p, i) => {
    let to = p;
    for (const [j, w] of g.skin[i]) {
      if (!w || arm[j] < 0) continue;
      const about = joints[arm[j]].at;
      const side = Math.sign(about[0]);
      const [x, y] = [p[0] - about[0], p[1] - about[1]];
      to = add(to, mul(sub([about[0] + x * c + side * y * s, about[1] - side * x * s + y * c, p[2]], p), w));
    }
    return to;
  });
}

/** The garment's large pieces that hang together, the uppermost first: each a list of triangles (their first corner in idx). */
function pieces(g, points) {
  const up = Array.from({ length: g.bound }, (_, i) => i);
  const top = (i) => { while (up[i] !== i) { up[i] = up[up[i]]; i = up[i]; } return i; };
  const at = (k) => g.corners[g.idx[k]][0];
  for (let k = 0; k < g.idx.length; k += 3) { up[top(at(k + 1))] = top(at(k)); up[top(at(k + 2))] = top(at(k)); }
  const of = new Map();
  for (let k = 0; k < g.idx.length; k += 3) {
    const t = top(at(k));
    if (!of.has(t)) of.set(t, []);
    of.get(t).push(k);
  }
  const high = (list) => list.reduce((sum, k) => sum + points[at(k)][1], 0) / list.length;
  return [...of.values()].filter((list) => list.length > 1000).sort((a, b) => high(b) - high(a));
}

/** One garment's folds, as the file's bytes. */
function make(row) {
  const g = readGarment(row.id);
  const body = readBody(row.body);
  const made = putOn(g, body);
  const worn = armsDown(g, made, body, RECIPE.arms_deg);
  const found = pieces(g, made);
  if (found.length !== 2) throw new Error(`${row.id}: ${found.length} large pieces, not an upper and a lower one`);
  const out = folds.blank(RECIPE.px);
  for (const [k, which] of ['upper', 'lower'].entries()) {
    if (!row[which]) continue;
    const cloth = RECIPE.cloths[row[which]];
    if (!cloth) throw new Error(`${row.id}: no cloth "${row[which]}" in scripts/cloth-folds.json`);
    const tris = found[k].map((at) => [0, 1, 2].map((q) => g.corners[g.idx[at + q]][0]));
    const uv = found[k].map((at) => [0, 1, 2].map((q) => g.corners[g.idx[at + q]].slice(1)));
    const high = tris.flat().reduce((m, i) => Math.max(m, worn[i][1]), -Infinity);
    const piece = folds.hang(made, worn, tris, cloth, which === 'upper' ? high - 0.16 : Infinity);
    folds.lay(piece, worn, tris, uv, out);
  }
  folds.spread(out, 8);
  return png.encode({ width: RECIPE.px, height: RECIPE.px, rgba: folds.picture(out) });
}

/** Whether two PNG files hold the same picture (their packing may differ from one version of Node to the next). */
const same = (a, b) => a.equals(b) || Buffer.from(png.decode(a).rgba).equals(Buffer.from(png.decode(b).rgba));

const fileOf = (id) => path.join(BODIES, `garments/${id}/${id}_folds.png`);

async function main() {
  const only = process.argv.includes('--only') ? process.argv[process.argv.indexOf('--only') + 1] : null;
  const check = process.argv.includes('--check');
  const rows = RECIPE.garments.filter((r) => !only || r.id === only);
  if (!rows.length) throw new Error(`no garment "${only}" in scripts/cloth-folds.json`);
  const queue = [...rows];
  const wrong = [];
  const lane = async () => {
    for (let row = queue.shift(); row; row = queue.shift()) {
      const bytes = Buffer.from(await new Promise((ok, no) => new Worker(__filename, { workerData: row }).on('message', ok).on('error', no)));
      const file = fileOf(row.id);
      if (!check) fs.writeFileSync(file, bytes);
      else if (!fs.existsSync(file) || !same(fs.readFileSync(file), bytes)) wrong.push(path.relative(ROOT, file));
    }
  };
  await Promise.all(Array.from({ length: Math.min(3, os.cpus().length, rows.length) }, lane));
  for (const w of wrong) console.error(`${w} differs from what scripts/gen-cloth-folds.js makes`);
  if (wrong.length) process.exit(1);
  console.log(`${check ? 'the folds match' : 'wrote the folds of'} ${rows.length} garments`);
}

if (!isMainThread) parentPort.postMessage(make(workerData));
else if (require.main === module) main().catch((e) => { console.error(String(e.message || e)); process.exit(1); });

module.exports = { readGarment, readBody, putOn, armsDown, pieces, make, fileOf, RECIPE };
