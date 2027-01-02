// The MakeHuman look (character animation, the look, 2026-11-09; docs/design/character-animation.md
// section 16): the committed detail targets, detail sliders, garments and their textures must be
// exactly what scripts/gen-makehuman-look.js makes from MakeHuman's CC0 data (the detail targets,
// the slider list, the system asset pack), so they can always be rebuilt from their sources and
// nobody edits them by hand. Where the sources are not on the machine (CI), the check compares the
// files with the SHA-256 hashes the converter recorded in LOOK-SOURCE.md and says so.
//
// Seen red 2026-11-09 with one garment's roughness edited by hand in data/characters/garments.ron:
// "data\characters\garments.ron differs from what scripts/gen-makehuman-look.js makes"; and, without
// the asset pack, the same edit: "data/characters/garments.ron: b39590f7..., LOOK-SOURCE.md records
// 46788b53...".

"use strict";
const test = require("node:test");
const assert = require("node:assert");
const path = require("path");
const { spawnSync } = require("child_process");

const ROOT = path.join(__dirname, "..", "..");
const SCRIPT = path.join(ROOT, "scripts", "gen-makehuman-look.js");

test("the committed MakeHuman look matches the converter", () => {
  const r = spawnSync(process.execPath, [SCRIPT, "--check"], { encoding: "utf8" });
  assert.strictEqual(r.status, 0, `${r.stdout}\n${r.stderr}`);
});

test("without the sources the committed look still matches the hashes LOOK-SOURCE.md records", () => {
  const nowhere = path.join(ROOT, "no-such-folder");
  const env = { ...process.env, HUMANITY_MAKEHUMAN_DETAILS: nowhere, HUMANITY_MAKEHUMAN_PACK: nowhere };
  const r = spawnSync(process.execPath, [SCRIPT, "--check"], { encoding: "utf8", env });
  assert.strictEqual(r.status, 0, `${r.stdout}\n${r.stderr}`);
  assert.match(r.stdout, /checked the \d+ committed files against LOOK-SOURCE\.md's hashes only/);
});

// A hand-edited BC7 texture is caught (the look's textures, 2026-11-10): the converter's outputs
// linked into a scratch folder (hard links, so nothing large is copied), one garment's DDS replaced
// by a copy with one byte of its level 0 changed, and --check run there without the sources: it must
// fail naming that file, and pass on the untouched copy (so the failure is the edit's, not the
// harness's). With the sources on the machine the full --check re-encodes and compares bytes, and the
// same edit fails it: run by hand 2026-11-10, "assets\models\characters\makehuman\garments\shoes01\
// shoes01.dds differs from what scripts/gen-makehuman-look.js makes".
// Seen red 2026-11-10 with the no-sources check made to skip the .dds files (as a check that never
// read them would): "a hand-edited BC7 file passes --check".
test("a hand-edited BC7 garment texture fails the check", () => {
  const fs = require("fs");
  const os = require("os");
  const note = path.join(ROOT, "assets", "models", "characters", "makehuman", "LOOK-SOURCE.md");
  const rels = [...fs.readFileSync(note, "utf8").replace(/\r\n/g, "\n").matchAll(/^- `([^`]+)` `[0-9a-f]{64}`$/gm)].map((m) => m[1]);
  const dds = rels.filter((r) => r.endsWith(".dds"));
  assert.ok(dds.length >= 40, `LOOK-SOURCE.md lists the BC7 textures (found ${dds.length})`);
  const tmp = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "look-check-"));
  try {
    const place = (rel) => {
      const to = path.join(tmp, rel);
      fs.mkdirSync(path.dirname(to), { recursive: true });
      try { fs.linkSync(path.join(ROOT, rel), to); } catch { fs.copyFileSync(path.join(ROOT, rel), to); }
    };
    for (const rel of [...rels, "assets/models/characters/makehuman/LOOK-SOURCE.md"]) place(rel);
    const nowhere = path.join(ROOT, "no-such-folder");
    const env = { ...process.env, HUMANITY_MAKEHUMAN_DETAILS: nowhere, HUMANITY_MAKEHUMAN_PACK: nowhere, HUMANITY_LOOK_ROOT: tmp };
    const clean = spawnSync(process.execPath, [SCRIPT, "--check"], { encoding: "utf8", env });
    assert.strictEqual(clean.status, 0, `the untouched copy passes: ${clean.stdout}\n${clean.stderr}`);
    const target = dds.find((r) => r.endsWith("/shoes01.dds")) || dds[0];
    const at = path.join(tmp, target);
    const bytes = fs.readFileSync(at);
    fs.unlinkSync(at); // the link, not the repo's file
    bytes[148 + 1000] ^= 0x01; // one bit of one block of level 0
    fs.writeFileSync(at, bytes);
    const edited = spawnSync(process.execPath, [SCRIPT, "--check"], { encoding: "utf8", env });
    assert.notStrictEqual(edited.status, 0, "a hand-edited BC7 file passes --check");
    assert.match(edited.stderr, new RegExp(target.replace(/[.*+?^${}()|[\]\\/]/g, "\\$&")), `the failure names the file: ${edited.stderr}`);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

// THE GARMENT TEXTURE PACKS ARE CHECKED BY ENCODING THEM AGAIN (2026-11-10, the optional 2K
// download): the catalog the app compiles in (data/characters/garment_packs.ron) records each pack
// garment's DDS SHA-256, and --check-pack re-encodes and compares. The catalog copied to a scratch
// root with fedora01's hash changed and fedora_cocked's left alone (the two share one texture), then
// --check-pack --only both: it must fail naming fedora01 and must not name fedora_cocked, so in one
// run the untouched entry is proven to pass (the failure is the edit's, not the harness's). Needs
// the MakeHuman sources (a pack is only checkable by encoding it): skipped where they are not.
// Seen red 2026-11-10 with the per-garment comparison taken out of --check-pack: "a hand-edited pack
// hash passes --check-pack".
test("a hand-edited garment pack hash fails --check-pack", (t) => {
  const fs = require("fs");
  const os = require("os");
  const tmp = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "look-pack-check-"));
  try {
    const rel = path.join("data", "characters", "garment_packs.ron");
    const text = fs.readFileSync(path.join(ROOT, rel), "utf8");
    const edited = text.replace(/(\(id: "fedora01", sha256: ")([0-9a-f])/, (_, a, c) => a + (c === "0" ? "1" : "0"));
    assert.notStrictEqual(edited, text, "the catalog lists fedora01");
    fs.mkdirSync(path.join(tmp, "data", "characters"), { recursive: true });
    fs.writeFileSync(path.join(tmp, rel), edited);
    // The converter reads which shapes are the muscles' from people's recipe.
    const recipe = path.join("data", "characters", "recipes", "person.ron");
    fs.mkdirSync(path.dirname(path.join(tmp, recipe)), { recursive: true });
    fs.copyFileSync(path.join(ROOT, recipe), path.join(tmp, recipe));
    const env = { ...process.env, HUMANITY_LOOK_ROOT: tmp };
    const r = spawnSync(process.execPath, [SCRIPT, "--check-pack", "--only", "fedora01,fedora_cocked"], { encoding: "utf8", env });
    if (r.status === 3) {
      t.skip("the MakeHuman sources are not on this machine");
      return;
    }
    assert.notStrictEqual(r.status, 0, "a hand-edited pack hash passes --check-pack");
    assert.match(r.stderr, /garments-2k\/fedora01\.dds/, `the failure names the edited garment: ${r.stderr}`);
    assert.doesNotMatch(r.stderr, /fedora_cocked/, `the untouched garment passes in the same run: ${r.stderr}`);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

test("an .mhclo reads its bindings, keywords anywhere among them, and its hidden runs", () => {
  const { parseMhclo, sliderId } = require(SCRIPT);
  const clo = parseMhclo(["name x", "verts 0", "material x.mhmat", "1 2 3 0.2 0.3 0.5 0.01 0.02 0.03", "7", "delete_verts", "10 - 12 15"].join("\n"));
  assert.strictEqual(clo.verts.length, 2, "the keyword between the bindings is not a binding");
  assert.deepStrictEqual(clo.verts[0].v, [1, 2, 3]);
  assert.deepStrictEqual(clo.verts[1].w, [1, 0, 0], "a single index is the vertex itself");
  assert.deepStrictEqual(clo.hidden, [10, 11, 12, 15]);
  assert.strictEqual(sliderId("nose-trans", "up"), "nose_trans_up");
  assert.throws(() => sliderId("a-very-long-target-name-indeed-and-more", null));
});

// Past 15 m a person is drawn in flat colours, and one mean of an outfit's whole picture made pale grey of blue
// jeans under a white shirt (seen in the first pictures of people, 2026-12-24: 0.468 0.485 0.507 for both).
test("an outfit keeps the colour of its shirt and the colour of its trousers", () => {
  const text = require("node:fs").readFileSync(path.join(ROOT, "data", "characters", "garments.ron"), "utf8").replace(/\r\n/g, "\n");
  const rows = text.split(/\n        \(/).filter((r) => /kind: Clothes/.test(r));
  assert.ok(rows.length >= 10);
  const three = (s) => s.split(",").map(Number);
  for (const r of rows) assert.match(r, /colour: \([\d., ]+\), legs: Some\(\([\d., ]+\)\)/, r.slice(0, 80));
  const jeans = rows.find((r) => r.includes('id: "male_casualsuit06"'));
  const [, top, legs] = jeans.match(/colour: \(([^)]+)\), legs: Some\(\(([^)]+)\)\)/);
  const [a, b] = [three(top), three(legs)];
  assert.ok(Math.max(...a) / Math.min(...a) < 1.1 && a[0] > 0.4, `a white shirt: ${top}`);
  assert.ok(b[2] > 1.8 * b[0] && b[2] < 0.4, `blue jeans: ${legs}`);
});

// An older hairstyle is a picture of dark hair with its shine painted in, on a black ground. What is drawn of it is the colour chosen on the mean.
test("a hairstyle's picture is divided by the light of its hair, not of the ground round it", () => {
  const fs = require("fs");
  const { hairLuma, HAIR_PAINTED, TO_LINEAR } = require("../lib/garment-texture.js");
  const size = 64, colour = new Uint8Array(size * size * 4).fill(255);
  // The left half is hair, four times as light in every other row; the right half is black and nothing lies on it.
  for (let i = 0; i < size * size; i++) {
    const x = i % size, v = x < 32 ? (((i - x) / size) % 2 ? 90 : 46) : 0;
    colour.fill(v, i * 4, i * 4 + 3);
  }
  const by = hairLuma(colour, size, [[[0, 0], [0.5, 0], [0.5, 1]], [[0, 0], [0.5, 1], [0, 1]]]);
  const drawn = [46, 90].map((v) => (TO_LINEAR[v] / by) ** HAIR_PAINTED), mean = (drawn[0] + drawn[1]) / 2;
  assert.ok(Math.abs(mean - 1) < 0.05, `drawn ${mean.toFixed(3)} times as light as the colour chosen`);
  assert.ok(drawn[1] / drawn[0] < 2, `the painted shine stands out ${(drawn[1] / drawn[0]).toFixed(2)} times`);
  const shader = fs.readFileSync(path.join(__dirname, "../../assets/shaders/pbr/90-fragment-main.wgsl"), "utf8");
  assert.ok(shader.includes(`const HAIR_PAINTED: f32 = ${HAIR_PAINTED};`), "the shader and the converter take the same share");
});
