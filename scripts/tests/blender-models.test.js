// THE MODELS OUR BLENDER SCRIPTS MAKE ARE THE ONES IN THE GAME (docs/design/blender-models.md).
//
// The script is the source and the .glb is what it makes, and only a person with Blender can turn one
// into the other, so nothing else would notice a script (or a surface it wears) edited without a
// rebuild. Read here without Blender: every script has its .glb and every .glb its script, each made
// from the script as it stands; each file is one mesh with one surface inside its triangle and picture
// budgets; and the row that draws it is the size the script says, or the game would stretch it.
//
// Seen RED 2026-12-22: with `rough` of "chrome" moved in surfaces.json, "washer.glb was made from an
// older washer.py or surface"; with the washer's row 0.70 m wide, "washer in catalog.ron is
// [0.7,0.85,0.6]".

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const { names, scriptHash, readManifest, OUT } = require('../blender/build.js');

const ROOT = path.resolve(__dirname, '..', '..');
const manifest = readManifest();
const SURFACES = JSON.parse(fs.readFileSync(path.join(ROOT, 'scripts', 'blender', 'surfaces.json'), 'utf8')).surfaces;

/** A .glb's JSON and its pictures' sizes (PNG, or JPEG by its frame header). */
function readGlb(file) {
  const b = fs.readFileSync(file);
  assert.strictEqual(b.toString('latin1', 0, 4), 'glTF', `${file} is not a .glb`);
  const jsonLen = b.readUInt32LE(12);
  const json = JSON.parse(b.toString('utf8', 20, 20 + jsonLen));
  const bin = b.subarray(20 + jsonLen + 8);
  const sizes = (json.images || []).map((i) => {
    const v = json.bufferViews[i.bufferView];
    const p = bin.subarray(v.byteOffset || 0, (v.byteOffset || 0) + v.byteLength);
    if (p.readUInt32BE(0) === 0x89504e47) return [p.readUInt32BE(16), p.readUInt32BE(20)];
    for (let at = 2; at < p.length; at += 2 + p.readUInt16BE(at + 2)) {
      if (p[at + 1] >= 0xc0 && p[at + 1] <= 0xc2) return [p.readUInt16BE(at + 7), p.readUInt16BE(at + 5)];
    }
    throw new Error(`${file}: a picture that is neither PNG nor JPEG`);
  });
  return { json, sizes };
}

test('every script has its model, made from the script as it stands', () => {
  const made = fs.readdirSync(OUT, { withFileTypes: true }).filter((d) => d.isDirectory()).map((d) => d.name).sort();
  assert.ok(names().length > 0, 'there are model scripts');
  assert.deepStrictEqual(made, names(), 'one folder of assets/models/machines/ for each script of scripts/blender/models/');
  assert.deepStrictEqual(Object.keys(manifest.models), names());
  for (const n of names()) {
    assert.strictEqual(manifest.models[n].script, scriptHash(n), `${n}.glb was made from an older ${n}.py or surface: run \`just blender-models ${n}\``);
  }
});

test('each model is one mesh with one set of pictures, inside its budgets', () => {
  for (const n of names()) {
    const { json, sizes } = readGlb(path.join(OUT, n, `${n}.glb`));
    assert.strictEqual(json.meshes.length, 1, `${n}: the game reads the first mesh only`);
    const triangles = json.meshes[0].primitives.reduce((sum, p) => sum + json.accessors[p.indices].count / 3, 0);
    assert.strictEqual(triangles, manifest.models[n].triangles, `${n}: the manifest is another build's`);
    const big = Math.max(...manifest.models[n].row_size_m);
    const most = big < 0.4 ? 3000 : big <= 1.2 ? 10000 : 25000;
    assert.ok(triangles <= most, `${n} has ${triangles} triangles, over the ${most} of its size (docs/design/simready-props.md, section 9)`);
    // One solid surface with its pictures; each further one is clear glass, which needs none, or a plain face that stands
    // `apart` (surfaces.json) for a picture of somebody else's: a notice board's cork.
    const [solid, ...clear] = json.meshes[0].primitives.map((p) => json.materials[p.material]);
    const pbr = solid.pbrMetallicRoughness;
    assert.ok(pbr.baseColorTexture && pbr.metallicRoughnessTexture, `${n}: a colour and a metal and gloss picture`);
    assert.strictEqual(solid.alphaMode || 'OPAQUE', 'OPAQUE', `${n}: its first surface is solid`);
    for (const m of clear) {
      const g = m.pbrMetallicRoughness;
      if (SURFACES[m.name] && SURFACES[m.name].apart) {
        assert.ok((m.alphaMode || 'OPAQUE') === 'OPAQUE' && !g.baseColorTexture, `${n}: ${m.name} stands apart, so it is solid and has no picture of its own`);
        continue;
      }
      assert.ok(m.alphaMode === 'BLEND' && g.baseColorFactor[3] < 1 && !g.baseColorTexture, `${n}: ${m.name} is neither the one solid surface nor clear glass`);
    }
    for (const s of sizes) assert.ok(Math.max(...s) <= 1024, `${n}: a ${s.join(' x ')} picture`);
  }
});

test('the row that draws a model is the size its script says', () => {
  let rows = 0;
  for (const f of ['catalog.ron', 'home_cell.ron', 'home_solo.ron']) {
    const text = fs.readFileSync(path.join(ROOT, 'data', 'machines', f), 'utf8').replace(/\/\/.*$/gm, '');
    for (const m of text.matchAll(/assets\/models\/machines\/([a-z0-9_]+)\/\1\.glb/g)) {
      // The row's own size is the nearest one before its model line.
      const before = text.slice(0, m.index);
      const size = [...before.matchAll(/size:\s*\(([^)]*)\)/g)].pop()[1].split(',').map(Number);
      // A round machine's row gives its radius, height and radius: across, it is twice that.
      if ([...before.matchAll(/shape:\s*"(\w+)"/g)].pop()[1] === 'cylinder') for (const k of [0, 2]) size[k] *= 2;
      // A model turned a quarter inside its box has the box's width for its depth.
      const yaw = Number((before.slice(before.lastIndexOf('size:')).match(/model_yaw:\s*([\d.]+)/) || [0, 0])[1]);
      if (yaw % 180 !== 0) size.reverse();
      assert.deepStrictEqual(size, manifest.models[m[1]] && manifest.models[m[1]].row_size_m, `${m[1]} in ${f} is [${size}], not the size its script builds`);
      rows += 1;
    }
  }
  assert.ok(rows > 0, 'at least one row draws a scripted model');
});
