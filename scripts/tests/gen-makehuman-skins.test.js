// People's skins (bodies from bones, rung 0, 2026-12-24; docs/design/bodies-from-bones.md): the
// committed skins must be exactly what scripts/gen-makehuman-skins.js makes from MakeHuman's CC0
// pictures, and nothing of a picture may be left under the clothes. Where the sources are not on the
// machine (CI) the files are compared with the SHA-256 hashes SKINS-SOURCE.md records.
//
// Run:  just rig-tests
// Or:   node --test scripts/tests/gen-makehuman-skins.test.js

"use strict";
const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");
const { spawnSync } = require("child_process");
const bc7 = require("../lib/bc7.js");
const { plainAt, prepare, relief, lightKept, evenLights, matchBroad, AS_TALL, TEXEL_MM_2048 } = require("../lib/skin-texture.js");
const { toSrgb, TO_LINEAR } = require("../lib/garment-texture.js");

const ROOT = path.join(__dirname, "..", "..");
const SCRIPT = path.join(ROOT, "scripts", "gen-makehuman-skins.js");
const HUMAN = path.join(ROOT, "assets", "models", "characters", "makehuman");
const NOTE = "assets/models/characters/makehuman/SKINS-SOURCE.md";
const run = (env) => spawnSync(process.execPath, [SCRIPT, "--check"], { encoding: "utf8", env: { ...process.env, ...env } });
const rows = [...fs.readFileSync(path.join(ROOT, "data", "characters", "skins.ron"), "utf8").matchAll(/id: "([^"]+)", age: "([^"]+)", body: "([^"]+)", texture: "([^"]+)", texture_px: (\d+), mean: \(([^)]+)\)/g)]
  .map((m) => ({ id: m[1], age: m[2], body: m[3], texture: m[4], px: +m[5], mean: m[6].split(",").map(Number) }));

// Two of the twelve are made afresh, the rest compared with their hashes (`--check --all` makes them all), on
// two threads below normal priority: this runs in everybody's checks before a push (2026-12-25).
// Seen red 2026-12-25 with the converter's SHADE_CAP at 0.26 for 0.25: "skin_young_female_dark.dds differs", and with
// one number of skins.ron changed: "is not the file SKINS-SOURCE.md records".
test("the committed skins match the converter", () => {
  const r = run({});
  assert.strictEqual(r.status, 0, `${r.stdout}\n${r.stderr}`);
});

// Without the sources: the untouched files pass, and one byte of one picture changed fails by name.
test("without the sources the hashes are checked, and a hand-edited skin fails", () => {
  const tmp = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "skins-check-"));
  try {
    const rels = [...fs.readFileSync(path.join(ROOT, NOTE), "utf8").matchAll(/^- `([^`]+)` `[0-9a-f]{64}`\r?$/gm)].map((m) => m[1]);
    assert.strictEqual(rels.filter((r) => r.endsWith(".dds")).length, rows.length, "the note lists every skin");
    for (const rel of [...rels, NOTE]) {
      const to = path.join(tmp, rel);
      fs.mkdirSync(path.dirname(to), { recursive: true });
      try { fs.linkSync(path.join(ROOT, rel), to); } catch { fs.copyFileSync(path.join(ROOT, rel), to); }
    }
    const env = { HUMANITY_LOOK_ROOT: tmp, HUMANITY_MAKEHUMAN_PACK: path.join(tmp, "no-such-folder") };
    const good = run(env);
    assert.strictEqual(good.status, 0, `${good.stdout}\n${good.stderr}`);
    assert.match(good.stdout, /against SKINS-SOURCE\.md's hashes only/);
    const edited = path.join(tmp, rows[0].texture);
    const bytes = Buffer.from(fs.readFileSync(edited));
    bytes[4096] ^= 1;
    // A new file in the link's place, so the repo's own is not written through it.
    fs.unlinkSync(edited);
    fs.writeFileSync(edited, bytes);
    const bad = run(env);
    assert.strictEqual(bad.status, 1, "a hand-edited skin passes --check");
    assert.match(bad.stderr, new RegExp(rows[0].id));
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

/** A body's triangles from its committed model: each corner's place in the picture and on the body. */
function triangles(name) {
  const g = JSON.parse(fs.readFileSync(path.join(HUMAN, `${name}.gltf`), "utf8"));
  const bin = fs.readFileSync(path.join(HUMAN, `${name}.bin`));
  const at = (a) => (g.bufferViews[a.bufferView].byteOffset || 0) + (a.byteOffset || 0);
  const out = [];
  for (const m of g.meshes) for (const p of m.primitives) {
    if (["sclera", "iris", "pupil", "brows"].includes(g.materials[p.material].name)) continue;
    const uv = at(g.accessors[p.attributes.TEXCOORD_0]), pos = at(g.accessors[p.attributes.POSITION]), ix = g.accessors[p.indices];
    for (let k = 0; k < ix.count; k++) {
      const i = ix.componentType === 5125 ? bin.readUInt32LE(at(ix) + k * 4) : bin.readUInt16LE(at(ix) + k * 2);
      if (k % 3 === 0) out.push([]);
      out[out.length - 1].push({ u: bin.readFloatLE(uv + i * 8), v: bin.readFloatLE(uv + i * 8 + 4), x: bin.readFloatLE(pos + i * 12), y: bin.readFloatLE(pos + i * 12 + 4) });
    }
  }
  // Measured as one height, as the converter measures them.
  const k = AS_TALL / Math.max(...out.map((t) => Math.max(...t.map((c) => c.y))));
  return out.map((t) => t.map((c) => ({ ...c, x: c.x * k, y: c.y * k })));
}

// The shipped files themselves, decoded where the body is under its clothes: one plain colour.
// Seen red 2026-12-24 before the gaps between a picture's pieces were filled from the skin beside them:
// "skin_young_female_light: 63 of 255 from plain under the clothes".
test("the shipped skins are plain under the clothes", () => {
  const body = { female: triangles("makehuman_female"), male: triangles("makehuman_male") };
  for (const r of rows) {
    // The 256-texel level is enough to see a picture by, and quick to decode.
    const dds = bc7.readDds(fs.readFileSync(path.join(ROOT, r.texture)));
    const level = Math.log2(r.px / 256), w = 512, h = 256;
    const img = bc7.decodeImage(dds.levels[level], w, h);
    const want = r.mean.map(toSrgb);
    let seen = 0, off = 0;
    for (const t of body[r.body]) {
      if (!t.every((c) => plainAt(c.x, c.y) === 1 && c.y > 0.62 && c.y < 1.3 && Math.abs(c.x) < 0.17)) continue;
      const u = (t[0].u + t[1].u + t[2].u) / 3, v = (t[0].v + t[1].v + t[2].v) / 3;
      const o = (Math.floor(v * h) * w + Math.floor(u * 256)) * 4;
      for (let k = 0; k < 3; k++) off = Math.max(off, Math.abs(img[o + k] - want[k]));
      seen++;
    }
    assert.ok(seen > 1000, `${r.id}: only ${seen} places looked at`);
    assert.ok(off <= 6, `${r.id}: ${off} of 255 from plain under the clothes`);
  }
});

// And the other way: every skin keeps its face. Seen red 2026-12-24 with both bodies measured in plain
// metres (the woman stands 8% shorter, so the plain part reached her chin).
test("the shipped skins keep the photograph from the chin up", () => {
  const body = { female: triangles("makehuman_female"), male: triangles("makehuman_male") };
  for (const r of rows) {
    const dds = bc7.readDds(fs.readFileSync(path.join(ROOT, r.texture)));
    const img = bc7.decodeImage(dds.levels[Math.log2(r.px / 256)], 512, 256);
    const want = r.mean.map(toSrgb);
    let seen = 0, same = 0;
    // From the neck to the mouth, in front of the ears.
    for (const t of body[r.body]) {
      if (!t.every((c) => c.y > 1.44 && c.y < 1.54 && Math.abs(c.x) < 0.06)) continue;
      const u = (t[0].u + t[1].u + t[2].u) / 3, v = (t[0].v + t[1].v + t[2].v) / 3;
      const o = (Math.floor(v * 256) * 512 + Math.floor(u * 256)) * 4;
      seen++;
      // Plain where the texels round it are all the mean: a smooth dark cheek meets it here and there.
      const at = (d) => [0, 1, 2].every((k) => Math.abs(img[o + d * 4 + k] - want[k]) <= 1);
      if ([-513, -512, -511, -1, 0, 1, 511, 512, 513].every(at)) same++;
    }
    assert.ok(seen > 200, `${r.id}: only ${seen} places looked at`);
    // (2.1 % on the darkest of the twelve, 1.9 before the neck lost its own broad colour up to the jaw, 2027-01-02.)
    assert.ok(same < seen * 0.025, `${r.id}: ${same} of ${seen} places from the chin to the mouth are plain`);
  }
});

// Where the plain part ends the limb goes on in its colour: no dark knees under plain thighs, no pale arms at a dark chest.
// Seen red 2027-01-01 on the skins as they were (the operator's picture of three bodies side by side): "skin_young_female_light:
// the shins are 0.72 0.57 0.58 of the plain colour".
test("the shipped skins' arms and legs begin in the plain part's colour", () => {
  const body = { female: triangles("makehuman_female"), male: triangles("makehuman_male") };
  const beside = { "the shins": (c) => c.y > 0.38 && c.y < 0.5, "the upper arms": (c) => c.y > 0.6 && Math.abs(c.x) > 0.27 && Math.abs(c.x) < 0.35 };
  for (const r of rows) {
    const dds = bc7.readDds(fs.readFileSync(path.join(ROOT, r.texture)));
    const img = bc7.decodeImage(dds.levels[Math.log2(r.px / 256)], 512, 256);
    for (const [what, here] of Object.entries(beside)) {
      const sum = [0, 0, 0];
      let seen = 0;
      for (const t of body[r.body]) {
        if (!t.every(here)) continue;
        const u = (t[0].u + t[1].u + t[2].u) / 3, v = (t[0].v + t[1].v + t[2].v) / 3;
        const o = (Math.floor(v * 256) * 512 + Math.floor(u * 256)) * 4;
        for (let k = 0; k < 3; k++) sum[k] += TO_LINEAR[img[o + k]];
        seen++;
      }
      assert.ok(seen > 100, `${r.id}: only ${seen} places looked at on ${what}`);
      const share = sum.map((s, k) => s / seen / r.mean[k]);
      assert.ok(share.every((s) => s > 0.9 && s < 1.1), `${r.id}: ${what} are ${share.map((s) => s.toFixed(2)).join(" ")} of the plain colour`);
    }
  }
});

// A knee was photographed with a dark red middle: under plain thighs it looked like a stain.
test("the broad colour of a knee goes most of the way to the plain colour, and the marks in it stay", () => {
  const size = 256, lin = TO_LINEAR, mean = [0.6, 0.4, 0.3], plain = mean.map(toSrgb);
  // A leg of half a metre laid flat over the picture, with a red stain 6 cm across at the knee and a fine mark in the middle of it.
  const at = (u, v) => [0.05 + u * 0.2, 0.25 + v * 0.5, 0.05], corner = (u, v) => ({ uv: [u, v], at: at(u, v) });
  const body = [[corner(0, 0), corner(1, 0), corner(1, 1)], [corner(0, 0), corner(1, 1), corner(0, 1)]].map((t) => ({ uv: t.map((c) => c.uv), at: t.map((c) => c.at), face: false }));
  const colour = new Uint8Array(size * size * 4).fill(255), o = (x, y) => (y * size + x) * 4;
  for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
    const stain = Math.hypot(x - 128, y - 128) < 40, mark = x === 128;
    plain.forEach((c, k) => { colour[o(x, y) + k] = Math.round(c * (stain ? [0.9, 0.7, 0.7][k] : 1) * (mark ? 0.8 : 1)); });
  }
  const was = Uint8Array.from(colour), green = (of, x, y) => lin[of[o(x, y) + 1]] / mean[1];
  matchBroad(colour, mean, body, size, { broad: 30, calm: 0.45, share: () => 0.8 });
  const [before, after] = [green(was, 140, 128), green(colour, 140, 128)];
  assert.ok(before < 0.55 && after > 0.85 && after < 1, `the stain's green was ${before.toFixed(2)} of the plain colour's and is ${after.toFixed(2)}`);
  const mark = green(colour, 128, 128) / after;
  assert.ok(mark > 0.7 && mark < 0.85, `the mark is ${mark.toFixed(2)} of the skin beside it`);
  assert.deepEqual([...colour.slice(o(20, 20), o(20, 20) + 3)], [...was.slice(o(20, 20), o(20, 20) + 3)], "plain skin stays as it is");
});

// Lips on a mid brown skin are a little lighter or darker than the cheek, never chalk: the six dark pictures
// are worn by tones up to three times as light as they are.
test("a dark picture's light parts are drawn nearer its middle, a light one's are left alone", () => {
  const dark = [0.12, 0.04, 0.02], light = [0.7, 0.42, 0.3];
  assert.deepStrictEqual(lightKept(light), [1, 1, 1]);
  assert.ok(lightKept(dark).every((k) => k > 0.4 && k < 0.8), `${lightKept(dark)}`);
  const picture = () => Uint8Array.from([...dark.map(toSrgb), 255, ...dark.map((c) => toSrgb(c * 2)), 255, ...dark.map((c) => toSrgb(c / 2)), 255]);
  const was = picture(), now = picture();
  evenLights(now, dark);
  for (let k = 0; k < 3; k++) {
    assert.ok(Math.abs(now[k] - was[k]) <= 1, "the middle stays");
    assert.ok(now[4 + k] < was[4 + k] - 5 && now[4 + k] > was[k] + 5, `lighter parts: ${was[4 + k]} became ${now[4 + k]}, the middle is ${was[k]}`);
    assert.ok(Math.abs(now[8 + k] - was[8 + k]) <= 1, "darker parts stay as dark");
  }
  // A lid as dark as half the cheek and much browner: as dark, less brown.
  const lid = Uint8Array.from([toSrgb(dark[0] * 0.6), toSrgb(dark[1] * 0.5), toSrgb(dark[2] * 0.2), 255]), lay = Uint8Array.from(lid);
  evenLights(lay, dark);
  assert.ok(lay[2] >= lid[2] + 3 && lay[0] < lid[0] && Math.abs(lay[1] - lid[1]) <= 6, `the lid: ${lid} became ${lay}`);
  const same = picture();
  evenLights(same, light);
  assert.deepStrictEqual(same, was);
});

// The preparation on a made-up picture, so it runs without the sources: a face with a dark mark, and
// stripes under the clothes. The face's middle is measured without the mark, the mark is kept and
// lies deeper, the stripes are gone.
test("a picture keeps its face, loses what is under the clothes, and its dark marks lie deeper", () => {
  const zlib = require("zlib");
  const n = 64, raw = Buffer.alloc(n * (n * 3 + 1));
  const px = (x, y, c) => { for (let k = 0; k < 3; k++) raw[y * (n * 3 + 1) + 1 + x * 3 + k] = c[k]; };
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) px(x, y, y < 32 ? (x >= 30 && x < 34 ? [90, 50, 40] : [200, 150, 130]) : x % 4 < 2 ? [10, 200, 10] : [200, 10, 200]);
  const chunk = (type, data) => { const b = Buffer.alloc(12 + data.length); b.writeUInt32BE(data.length, 0); b.write(type, 4, "ascii"); data.copy(b, 8); return b; };
  const head = Buffer.alloc(13); head.writeUInt32BE(n, 0); head.writeUInt32BE(n, 4); head[8] = 8; head[9] = 2;
  const png = Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), chunk("IHDR", head), chunk("IDAT", zlib.deflateSync(raw)), chunk("IEND", Buffer.alloc(0))]);
  const square = (v0, v1, y, face) => [[[0, v0], [1, v0], [1, v1]], [[0, v0], [1, v1], [0, v1]]].map((uv) => ({ uv, at: uv.map(() => [0, y]), face }));
  const p = prepare({ id: "made up", picture: png, body: [...square(0, 0.5, 1.6, true), ...square(0.5, 1, 1.0, false)] });
  const at = (x, y) => [...p.colour.subarray((y * n + x) * 4, (y * n + x) * 4 + 3)];
  // The mean is kept to four decimals, so within one of 255.
  const close = (have, want, what) => assert.ok(have.every((c, k) => Math.abs(c - want[k]) <= 1), `${what}: ${have}, not ${want}`);
  close(p.mean.map(toSrgb), [200, 150, 130], "the face's middle colour leaves the mark out");
  assert.deepStrictEqual(at(10, 10), [200, 150, 130]);
  assert.deepStrictEqual(at(31, 10), [90, 50, 40], "the mark is kept");
  for (let x = 0; x < n; x++) close(at(x, 50), [200, 150, 130], "nothing under the clothes is kept");
  // Going into the mark from the left is downhill: the normal leans to the right (over the middle, 188).
  // At the scale of a real skin: this picture's own texels would be a centimetre wide.
  const { normals } = relief(p.colour, n, TEXEL_MM_2048);
  const red = (x) => normals[(10 * n + x) * 4];
  assert.ok(red(29) > 188 && red(34) < 188, `the mark's sides lean ${red(29)} and ${red(34)}`);
});
