// The picture of strands hair from a recipe is drawn with (docs/design/bodies-from-bones.md, "Hair", 2026-12-25): the
// committed file is exactly what scripts/gen-hair-sheet.js makes, it is as light as data/characters/hair.ron says
// (or everybody's hair comes out lighter or darker than the colour they chose), and each column is what the recipe
// takes it for: the full ones cover the scalp, the stray ones do not, and no column's hairs touch the next one's.
//
// Run:  just rig-tests
// Or:   node --test scripts/tests/gen-hair-sheet.test.js

"use strict";
const test = require("node:test");
const assert = require("node:assert");
const path = require("path");
const { spawnSync } = require("child_process");
const { COLUMNS, halves, sheet, TO_LINEAR } = require("../gen-hair-sheet.js");

test("the committed picture of strands matches its script", () => {
  const r = spawnSync(process.execPath, [path.join(__dirname, "..", "gen-hair-sheet.js"), "--check"], { encoding: "utf8" });
  assert.strictEqual(r.status, 0, `${r.stdout}\n${r.stderr}`);
});

test("it is as light as asked, and each column covers as much as its hair should", () => {
  const px = 1024, wide = px / COLUMNS.length;
  const { coils } = sheet();
  const { colour } = halves(px, 0.4, coils);
  let light = 0, n = 0;
  const share = COLUMNS.map((_, c) => {
    let hair = 0;
    // The upper half, where every hair of the bundle still is.
    for (let y = 0; y < px; y++) for (let x = 0; x < wide; x++) {
      const i = (y * px + c * wide + x) * 4, there = colour[i + 3] >= 128;
      if (there) { light += TO_LINEAR[colour[i]]; n++; }
      if (there && y < px / 2) hair++;
      if (x === 0 || x === wide - 1) assert.strictEqual(colour[i + 3], 0, `column ${c} touches its edge at row ${y}`);
    }
    return hair / (wide * px / 2);
  });
  assert.ok(Math.abs(light / n - 0.4) < 0.005, `it is ${light / n} light, not 0.4`);
  assert.ok(share[0] > 0.6 && share[1] > 0.6, `the full columns cover ${share[0]} and ${share[1]}`);
  // The other half: how far each column's hairs wind, which the shine is spread by. Coils more than waves, waves more
  // than straight hair.
  const { winds } = halves(px, 0.4, coils);
  COLUMNS.forEach(({ wind }, c) => {
    const at = TO_LINEAR[winds[(px * 4 * 500) + (c * wide + wide / 2) * 4]];
    assert.ok(Math.abs(at - wind) < 0.005, `column ${c} winds ${at}, not ${wind}`);
  });
  const wind = COLUMNS.map((c) => c.wind);
  assert.ok(Math.max(...wind.slice(0, 4)) < wind[4] && wind[4] < wind[5] && wind[5] < Math.min(wind[6], wind[7]), `they wind ${wind}`);
  assert.ok(share[3] < 0.3 && share[2] < share[1] && share[5] < share[4] && share[7] < share[6], `the loose ones cover ${share}`);
});
