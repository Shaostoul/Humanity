// A sweep keeps only the frame costs its own game wrote (scripts/lib/cost-file.js; the failure class is
// written there: five pictures of 27 December carried the numbers of 24 December).
"use strict";
const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { freshCostFile, keepCosts } = require("../lib/cost-file.js");

function rig(t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "cost-file-"));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  const said = [];
  const file = path.join(dir, "frame_costs.json");
  const dest = path.join(dir, "view-costs.json");
  const keep = (since) => keepCosts({ file, since, dest, what: "view", log: (s) => said.push(s) });
  const write = (at) => {
    fs.writeFileSync(file, '{"frame_ms":10}');
    fs.utimesSync(file, new Date(at), new Date(at));
  };
  return { file, dest, said, keep, write };
}

const START = Date.UTC(2026, 11, 27, 9, 48);

test("a cost file of an earlier game is not copied, and the log says not measured", (t) => {
  const r = rig(t);
  r.write(START - 3 * 24 * 3600 * 1000);
  assert.equal(r.keep(START), false);
  assert.equal(fs.existsSync(r.dest), false);
  assert.match(r.said.join("\n"), /view: frame costs not measured \(the only cost file here is from an earlier game/);
});

test("no cost file at all is said too", (t) => {
  const r = rig(t);
  assert.equal(r.keep(START), false);
  assert.match(r.said.join("\n"), /not measured \(the game wrote no cost file/);
});

test("the costs this game wrote are copied, without a word", (t) => {
  const r = rig(t);
  r.write(START + 1000);
  assert.equal(r.keep(START), true);
  assert.equal(fs.readFileSync(r.dest, "utf8"), '{"frame_ms":10}');
  assert.deepEqual(r.said, []);
  assert.equal(freshCostFile(r.file, START), r.file);
});

test("the sweep reads the cost file only through this helper", () => {
  const src = fs.readFileSync(path.join(__dirname, "..", "probe-sweep.js"), "utf8").replace(/^\s*\/\/.*$/gm, "");
  assert.equal(src.split("frame_costs.json").length - 1, 1, "one path to the file, handed to keepCosts and freshCostFile");
  assert.doesNotMatch(src, /copyFileSync\((fc|fcAt|fcv|COSTS)\b/);
});
