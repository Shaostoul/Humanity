// Everybody's movement in bytes (scripts/lib/move-row.js): the scripts read and write what the app does. The example,
// tests/fixtures/move_rows.json, is the app's too (crates/humanity-core/src/move_row_tests.rs).
"use strict";

const test = require("node:test");
const assert = require("node:assert/strict");
const M = require("../lib/move-row.js");
const SHOWN = require("../../tests/fixtures/move_rows.json");

const near = (got, want, by, what) => got.forEach((v, i) => assert.ok(Math.abs(v - want[i]) <= by, `${what}: ${got} for ${want}`));

test("the scripts and the app agree on every byte", () => {
  const bytes = M.message(SHOWN.paces.map((p) => [p.every_s, p.rows.map((r) => M.pack(r, SHOWN.round_m))]), SHOWN.round_m, SHOWN.crowded_out);
  assert.equal(bytes.toString("hex"), SHOWN.hex, "written");
  // Read from the middle of a longer buffer, as the test crowd does.
  const got = M.read(Buffer.concat([Buffer.from([9, 9]), Buffer.from(SHOWN.hex, "hex"), Buffer.from([9])]), SHOWN.me, 2, 2 + SHOWN.hex.length / 2);
  const rows = SHOWN.paces.flatMap((p) => p.rows.map((r) => ({ every_s: p.every_s, ...r })));
  assert.equal(got.length, rows.length);
  assert.deepEqual(M.crowdedOut(Buffer.from(SHOWN.hex, "hex")), SHOWN.crowded_out);
  got.forEach((g, i) => {
    const w = rows[i];
    assert.deepEqual([g.player_id, g.every_s, g.pitch, g.stance, g.act], [w.player_id, w.every_s, w.pitch || 0, w.stance, w.act]);
    near(g.position, w.position, 0.005, "a place");
    near(g.velocity, w.velocity, 0.05, "a speed");
    assert.ok(Math.abs(g.rotation[1] * w.rotation[3] - g.rotation[3] * w.rotation[1]) < 0.01, "a facing");
    assert.ok(Math.abs(g.timestamp - (w.timestamp % M.CLOCK_ROUND_S)) < 0.0002, "a clock");
  });
});

test("rows are counted without being read, and a cut message gives the ones before the cut", () => {
  const row = (player_id) => M.pack({ player_id, position: [1, 2, 3], velocity: [1, 0, 0], timestamp: player_id });
  const bytes = M.message([[0, [row(1), row(300)]], [0.5, [row(2)]]]);
  const seen = [];
  assert.equal(M.eachRow(bytes, 0, bytes.length, (at, every) => seen.push([M.clockAt(bytes, at), every])), 3);
  assert.deepEqual(seen, [[1, 0], [300 % M.CLOCK_ROUND_S, 0], [2, 0.5]].map(([c, e]) => [Math.round(c * 5000) / 5000, e]));
  assert.equal(M.eachRow(bytes, 0, bytes.length - 1), 2);
  assert.equal(M.isMoves(bytes), true);
  assert.equal(M.isMoves(Buffer.from([1, 2])), false, "an attack's pictures");
});
