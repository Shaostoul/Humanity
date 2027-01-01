// check-shaders.js puts shaders together as the game does, without the game (2026-12-31). What naga then says of them is the script's own run
// (`node scripts/check-shaders.js`) and the game's test on GitHub (src/renderer/all_shaders_tests.rs); here it is only whether the pieces are found.
"use strict";
const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");

const ROOT = path.join(__dirname, "..", "..");
const read = (f) => fs.readFileSync(path.join(ROOT, f), "utf8").replace(/\r\n/g, "\n");
const { WHOLE, joined } = require("../check-shaders.js");

test("every shader that is put together is found in pieces, each with its place", () => {
  for (const [name, pieces] of Object.entries(WHOLE)) {
    const whole = joined(pieces()), lines = whole.text.split("\n");
    const at = lines.findIndex((l) => /^@(vertex|fragment|compute)/.test(l));
    assert.ok(at >= 0, name + ": it has an entry point");
    for (const i of [0, at, lines.length - 2]) {
      const [file, line] = whole.where(i + 1).split(":");
      // (The star's view says three lines otherwise.)
      if (!/from the star/.test(name)) assert.equal(read(file).split("\n")[line - 1], lines[i], `${name}: line ${i + 1} is ${file}:${line}`);
    }
  }
});

test("the surface shader has every piece the game builds in", () => {
  const rust = read("src/renderer/shader_loader.rs"), pieces = WHOLE["the surface"]().map((p) => p.file);
  const built = new Set([...rust.matchAll(/include_str!\(concat!\(env!\("HUMANITY_REPO_ROOT"\), "\/(assets\/shaders\/pbr\/[^"]+\.wgsl)"/g)].map((m) => m[1]));
  assert.ok(pieces.length > 30, String(pieces.length));
  built.add("assets/shaders/pbr/07-tone-curve.wgsl"); // (held by tone_curve.rs)
  assert.deepEqual([...pieces].sort(), [...built].sort());
});

test("it reads them with the naga of the game", () => {
  const ours = /naga = \{ version = "=([\d.]+)"/.exec(read("scripts/check-shaders/Cargo.toml"))[1];
  const game = /name = "wgpu-core"\nversion = "([\d.]+)"[\s\S]*?\n\n/.exec(read("Cargo.lock"));
  assert.ok(game, "Cargo.lock names wgpu");
  const nagas = [...read("Cargo.lock").matchAll(/name = "naga"\nversion = "([\d.]+)"/g)].map((m) => m[1]);
  assert.ok(nagas.includes(ours) && ours.split(".")[0] === game[1].split(".")[0], `naga ${ours} beside ${nagas} and wgpu ${game[1]}`);
});
