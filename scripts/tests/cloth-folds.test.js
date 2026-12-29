// FOLDS IN CLOTH (bodies from bones, 2026-12-25; docs/design/bodies-from-bones.md, "Folds in cloth"): the folds that
// scripts/gen-cloth-folds.js works out for the clothes MakeHuman made without any, and that no garment goes without.

"use strict";
const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");
const { spawnSync } = require("child_process");

const ROOT = path.join(__dirname, "..", "..");
const SCRIPT = path.join(ROOT, "scripts", "gen-cloth-folds.js");
const GARMENTS = path.join(ROOT, "assets/models/characters/makehuman/garments");
const folds = require("../lib/cloth-folds.js");
const { readGarment, readBody, putOn, pieces, RECIPE } = require("../gen-cloth-folds.js");
const { readDds, decodeImage } = require("../lib/bc7.js");
const { TO_LINEAR } = require("../lib/garment-texture.js");

test("the committed folds are what the recipe makes", () => {
  const r = spawnSync(process.execPath, [SCRIPT, "--check"], { encoding: "utf8" });
  assert.strictEqual(r.status, 0, `${r.stdout}\n${r.stderr}`);
});

/** A tube of cloth of that radius, metres, 30 cm tall, its points on a grid. */
function tube(radius) {
  const [round, tall] = [24, 12];
  const P = [];
  for (let j = 0; j <= tall; j++) for (let i = 0; i < round; i++) {
    const a = (2 * Math.PI * i) / round;
    P.push([radius * Math.sin(a), 1 + (0.3 * j) / tall, radius * Math.cos(a)]);
  }
  const tris = [];
  for (let j = 0; j < tall; j++) for (let i = 0; i < round; i++) {
    const [a, b, c, d] = [j * round + i, j * round + ((i + 1) % round), (j + 1) * round + i, (j + 1) * round + ((i + 1) % round)];
    tris.push([a, b, c], [b, d, c]);
  }
  return { P, tris };
}

test("cloth with some to spare folds, cloth cut to size lies smooth, and neither leaves its room", () => {
  const { P, tris } = tube(0.1);
  const cloth = { cut: 3, round: 0, long: 0, weight: 1, stiff: 0.35, inside_mm: 4, room_mm: 8, slide_mm: 15, steps: 500 };
  const uneven = (piece) => {
    // How the cloth goes in and out round the tube's middle, metres (the rims may turn a little).
    const off = piece.off.filter((_, i) => Math.abs(piece.smooth[i][1] - 1.15) < 0.08);
    const mean = off.reduce((s, d) => s + d, 0) / off.length;
    return Math.sqrt(off.reduce((s, d) => s + (d - mean) ** 2, 0) / off.length);
  };
  const cutToSize = folds.hang(P, P, tris, cloth);
  // (8% to spare is what the room itself takes: the tube only grows rounder.)
  const loose = folds.hang(P, P, tris, { ...cloth, round: 0.16 });
  assert.ok(uneven(cutToSize) < 0.0005, `cut to size it is uneven by ${(uneven(cutToSize) * 1000).toFixed(2)} mm`);
  assert.ok(uneven(loose) > 0.002, `with 16% to spare it is uneven by only ${(uneven(loose) * 1000).toFixed(2)} mm`);
  for (const [i, d] of loose.off.entries()) {
    assert.ok(d >= -0.0040001 && d <= 0.0080001, `point ${i} stands ${(d * 1000).toFixed(1)} mm off`);
  }
});

test("the folds lean the way they lie: a bump's upper side leans up in the picture, its right side right", () => {
  // One flat square of cloth facing +z, u to the right and v down as in a picture, with a bump in its middle.
  const n = 16;
  const P = [];
  const at = (i, j) => j * (n + 1) + i;
  for (let j = 0; j <= n; j++) for (let i = 0; i <= n; i++) P.push([i / n, 1 - j / n, 0]);
  const tris = [];
  const uv = [];
  for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) for (const t of [[at(i, j), at(i, j + 1), at(i + 1, j)], [at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)]]) {
    tris.push(t);
    uv.push(t.map((k) => [P[k][0], 1 - P[k][1]]));
  }
  const fine = folds.cut(tris, 1);
  const smooth = fine.points.map(({ t, w }) => folds.onSurface(P, folds.normals(P, tris), { t, w }));
  const off = smooth.map(([x, y]) => 0.05 * Math.max(0, 1 - 9 * ((x - 0.5) ** 2 + (y - 0.5) ** 2)));
  const hung = smooth.map((p, i) => [p[0], p[1], p[2] + off[i]]);
  const out = folds.blank(64);
  folds.lay({ points: fine.points, tris: fine.tris, smooth, hung, off, edges: { a: [], b: [] }, Nw: folds.normals(P, tris) }, P, tris, uv, out);
  const lean = (x, y) => [0, 1].map((k) => out.lean[(Math.round(y * 64) * 64 + Math.round(x * 64)) * 2 + k]);
  assert.ok(lean(0.65, 0.5)[0] > 0.05 && lean(0.35, 0.5)[0] < -0.05, `right ${lean(0.65, 0.5)}, left ${lean(0.35, 0.5)}`);
  assert.ok(lean(0.5, 0.35)[1] > 0.05 && lean(0.5, 0.65)[1] < -0.05, `above ${lean(0.5, 0.35)}, below ${lean(0.5, 0.65)}`);
  assert.ok(Math.abs(lean(0.05, 0.05)[0]) + Math.abs(lean(0.05, 0.05)[1]) < 1e-6, "flat cloth leans nowhere");
});

// Seen red 2026-12-25 with the textures as they were before the folds: "female_casualsuit01's upper piece leans 0.009 on
// average, 0% of it by more than 0.03", and seven more pieces like it.
test("no shirt, jacket or pair of trousers is one smooth sheet", () => {
  const flat = [];
  for (const id of fs.readdirSync(GARMENTS).filter((d) => /suit\d\d$/.test(d))) {
    const g = readGarment(id);
    const body = readBody(id.startsWith("female") ? "makehuman_female" : "makehuman_male");
    const dds = readDds(fs.readFileSync(path.join(GARMENTS, id, `${id}.dds`)));
    assert.strictEqual(dds.w, 2 * dds.h, `${id}: colour and relief side by side`);
    const [w, px] = [dds.w >> 1, dds.h >> 1];
    const rgba = decodeImage(dds.levels[1], w, px);
    pieces(g, putOn(g, body)).forEach((list, k) => {
      const seen = new Set();
      let [sum, leaning] = [0, 0];
      for (const at of list) {
        const c = [0, 1, 2].map((q) => g.corners[g.idx[at + q]]);
        for (let i = 0; i <= 8; i++) for (let j = 0; j <= 8 - i; j++) {
          const [x, y] = [1, 2].map((q) => Math.min(px - 1, Math.max(0, Math.floor(((c[0][q] * i + c[1][q] * j + c[2][q] * (8 - i - j)) / 8) * px))));
          if (seen.has(y * px + x)) continue;
          seen.add(y * px + x);
          const [nx, ny, nz] = [0, 1, 2].map((q) => TO_LINEAR[rgba[(y * w + px + x) * 4 + q]] * 2 - 1);
          const lean = Math.sqrt(nx * nx + ny * ny) / Math.max(nz, 0.1);
          sum += lean;
          leaning += lean > 0.03;
        }
      }
      if (sum / seen.size < 0.05 || leaning / seen.size < 0.4) {
        flat.push(`${id}'s ${k ? "lower" : "upper"} piece leans ${(sum / seen.size).toFixed(3)} on average, ${Math.round((100 * leaning) / seen.size)}% of it by more than 0.03`);
      }
    });
  }
  assert.deepStrictEqual(flat, []);
});

test("the recipe names garments and cloths that exist", () => {
  for (const row of RECIPE.garments) {
    assert.ok(fs.existsSync(path.join(GARMENTS, row.id, `${row.id}.bin`)), row.id);
    for (const which of ["upper", "lower"]) if (row[which]) assert.ok(RECIPE.cloths[row[which]], `${row.id}: ${row[which]}`);
  }
});
