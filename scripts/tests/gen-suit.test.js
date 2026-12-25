// The space suit everybody wears (docs/design/bodies-from-bones.md, the suit, 2026-12-24): the committed
// files must be exactly what scripts/gen-suit.js makes, and the suit must close: cloth from the neck to the
// wrists and the ankles without a hole. Where the sources are not on the machine (CI) the files are compared
// with the SHA-256 hashes assets/models/characters/suit/SOURCE.md records.
//
// Run:  just rig-tests
// Or:   node --test scripts/tests/gen-suit.test.js

"use strict";
const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const os = require("os");
const path = require("path");
const { spawnSync } = require("child_process");
const { ID, DIR, RON, NOTE } = require("../gen-suit.js");

const ROOT = path.join(__dirname, "..", "..");
const SCRIPT = path.join(ROOT, "scripts", "gen-suit.js");
const run = (env) => spawnSync(process.execPath, [SCRIPT, "--check"], { encoding: "utf8", env: { ...process.env, ...env } });

test("the committed suit matches the converter", () => {
  const r = run({});
  assert.strictEqual(r.status, 0, `${r.stdout}\n${r.stderr}`);
});

test("without the sources the hashes are checked, and a hand-edited file fails", () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "suit-check-"));
  try {
    for (const rel of [`${DIR}/${ID}.bin`, `${DIR}/${ID}.dds`, RON, NOTE]) {
      fs.mkdirSync(path.dirname(path.join(tmp, rel)), { recursive: true });
      fs.copyFileSync(path.join(ROOT, rel), path.join(tmp, rel));
    }
    const env = { HUMANITY_LOOK_ROOT: tmp, HUMANITY_MAKEHUMAN_SRC: path.join(tmp, "no-such-folder") };
    const good = run(env);
    assert.strictEqual(good.status, 0, `${good.stdout}\n${good.stderr}`);
    assert.match(good.stdout, /against SOURCE\.md's hashes only/);
    fs.appendFileSync(path.join(tmp, RON), "// mine\n");
    const bad = run(env);
    assert.strictEqual(bad.status, 1, "a hand-edited file passes --check");
    assert.match(bad.stderr, /suit\.ron/);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

/** The committed suit: its bound vertices' places on the raw base mesh and its triangles over them, top and legs. */
function suit() {
  const b = fs.readFileSync(path.join(ROOT, DIR, `${ID}.bin`));
  let p = 8;
  const u = () => { p += 4; return b.readUInt32LE(p - 4); };
  const [nv, nd, ni, nh] = [u(), u(), u(), u()];
  p += 36 + nv * 36;
  const places = Array.from({ length: nv }, () => { p += 12; return [0, 4, 8].map((o) => b.readFloatLE(p - 12 + o)); });
  p += nv * 12;
  const drawn = Array.from({ length: nd }, () => { p += 12; return b.readUInt32LE(p - 12); });
  const tris = Array.from({ length: ni / 3 }, () => [u(), u(), u()].map((k) => drawn[k]));
  p += nh * 4;
  return { places, tris, legsFrom: u() / 3 };
}

// Seen red 2026-12-24 with one triangle of the left arm left out: "6 openings, not 5".
test("the suit has five openings: the neck, the wrists and the ankles", () => {
  const { places, tris, legsFrom } = suit();
  assert.ok(legsFrom > 1000 && tris.length - legsFrom > 1000, "a top and legs");
  const edges = new Map();
  for (const t of tris) t.forEach((a, i) => { const c = t[(i + 1) % 3], k = `${Math.min(a, c)} ${Math.max(a, c)}`; edges.set(k, (edges.get(k) || 0) + 1); });
  assert.ok([...edges.values()].every((n) => n <= 2), "an edge with three triangles");
  const next = new Map();
  for (const [k, n] of edges) if (n === 1) { const [a, c] = k.split(" ").map(Number); for (const [x, y] of [[a, c], [c, a]]) next.set(x, [...(next.get(x) || []), y]); }
  const loops = [];
  while (next.size) {
    const loop = [], todo = [next.keys().next().value];
    while (todo.length) { const v = todo.pop(), on = next.get(v); if (!on) continue; next.delete(v); loop.push(v); todo.push(...on); }
    loops.push([0, 1, 2].map((k) => loop.reduce((s, v) => s + places[v][k], 0) / loop.length));
  }
  assert.strictEqual(loops.length, 5, `${loops.length} openings, not 5: ${JSON.stringify(loops)}`);
  const [low, high] = [loops.filter((l) => l[1] < 0.3), loops.filter((l) => l[1] > 1.3 && Math.abs(l[0]) < 0.02)];
  assert.ok(low.length === 2 && high.length === 1 && loops.filter((l) => Math.abs(l[0]) > 0.35).length === 2, JSON.stringify(loops));
});
