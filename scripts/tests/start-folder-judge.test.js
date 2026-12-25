// The judge of `just verify-start-folder` (scripts/lib/start-folder-judge.js): a good run passes, and each
// broken link fails its own check, on the operator's own log lines of 2026-12-23 (BUG-725).

"use strict";
const test = require("node:test");
const assert = require("node:assert");
const J = require("../lib/start-folder-judge.js");

const APP = "C:\\rig";
const OK = `[2026-12-24T05:00:00.000Z INFO  humanity_engine::log_files] [Start] started in C:\\rig\\started-here, working in ${APP}, where the data folder is\n[2026-12-24T05:00:01.000Z INFO  humanity_engine::native_app] Data directory (full, with world/): C:\\rig\\data\n`;
const good = () => ({
  starts: J.WAYS.map((name) => ({ name, app: APP, first_frame: true, world: true, logs: { "game.log": OK, "base.log": OK }, after: { garment_textures: "2k", mirror_reflections: "low" } })),
  chosen: { garment_textures: "2k", mirror_reflections: "low" },
});
const failed = (run) => J.judgeStartFolder(run).checks.filter((c) => !c.ok).map((c) => c.id);

test("a good run passes", () => {
  assert.deepStrictEqual(failed(good()), []);
  assert.match(J.verdictLines(J.judgeStartFolder(good())).pop(), /^RESULT: PASS/);
});

test("each line the operator's log had about a data file is found, and a healthy line is not", () => {
  const his = [
    "[2026-12-24T03:33:46.474Z WARN  humanity_core::embedded_data] [built-in data copy] data/i18n/en.json: data\\i18n\\en.json could not be read (The system cannot find the path specified. (os error 3)); this run uses the copy compiled into the exe, not the file on disk",
    "[2026-12-24T03:33:51.556Z WARN  humanity_engine::renderer::bounced_light_detail] [RoomGI] data/gui/bounced_light_detail.json not found; Bounced light detail offers High only",
    "[2026-12-24T03:33:51.556Z WARN  humanity_engine::gui::garment_textures] [Garments] data/gui/garment_textures.json not found or empty; offering 1K only",
    "[2026-12-24T03:33:52.134Z WARN  humanity_engine::net::call_connection] data/net/call_connection.json is missing or damaged: the call connection choice shows its ids only",
    "[2026-12-24T03:42:04.542Z WARN  humanity_core::embedded_data] [built-in data copy] data/vegetation/trees.ron: data/vegetation/trees.ron could not be read (The system cannot find the path specified. (os error 3))",
  ];
  assert.deepStrictEqual(J.unreadLines([OK, ...his].join("\r\n")), his);
  assert.deepStrictEqual(J.unreadLines(OK), []);
});

test("every broken link fails its own check", () => {
  const broken = (change) => {
    const run = good();
    change(run);
    return failed(run);
  };
  const line = "[x WARN  y] [Mirrors] data/gui/mirror_levels.json not found; Mirror reflections offers High only\n";
  assert.deepStrictEqual(broken((r) => (r.starts[1].logs["game.log"] += line)), ["every file read: through the base service, game.log"]);
  assert.deepStrictEqual(broken((r) => (r.starts[0].logs["base.log"] = "")), ["every file read: on its own, base.log", "works beside its data: on its own, base.log"]);
  assert.deepStrictEqual(broken((r) => (r.starts[0].logs["game.log"] = OK.replace(`working in ${APP}`, "working in C:\\Windows\\System32"))), ["works beside its data: on its own, game.log"]);
  assert.deepStrictEqual(broken((r) => (r.starts[2].after.garment_textures = "1k")), ["choices kept: with its data in the person's own folder"]);
  assert.deepStrictEqual(broken((r) => r.starts.pop()), ["every way"]);
  assert.deepStrictEqual(broken((r) => (r.starts[0].world = "no answer in 4 min")), ["world: on its own"]);
  assert.deepStrictEqual(broken((r) => (r.starts[1].first_frame = false)), ["first_frame: through the base service"]);
  assert.deepStrictEqual(broken((r) => (r.starts[1].logs["base.log"] += "PANIC\n")), ["no_panics"]);
  assert.deepStrictEqual(broken((r) => (r.error = "stopped early")), ["ran to its end"]);
});
