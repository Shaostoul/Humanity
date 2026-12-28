// The newcomers rig's judge (scripts/lib/newcomers-judge.js, `just verify-newcomers`): a run that went right passes,
// and each way it can go wrong fails its own check, judged against the tree's own data. The second run is what the
// game did on 2026-12-27 before the mend, as the Orchestrator's run recorded it.
//
// Run: node --test scripts/tests/newcomers-judge.test.js
"use strict";
const { test } = require("node:test");
const assert = require("node:assert");
const path = require("node:path");
const NJ = require("../lib/newcomers-judge.js");
const TREE = NJ.treeData(path.join(__dirname, "..", ".."));

const at = (x, z) => [x, 1.7, z];
const good = () => ({
  homes: { open: false, map: false },
  others: 2,
  notices: [TREE.told],
  panics: [],
  probe: {
    game_joined: true,
    last_welcome: "guest",
    home_away: true,
    home_plot: null,
    camera_end: { pos: at(-199.5, 47.5) },
    quest_on_hud: { id: TREE.quest, step: 0 },
    frames: [{ players: [{ name: "Walker1", pos: at(-197, 47.5) }, { name: "Walker2", pos: at(-199.5, 50) }] }],
  },
});
const failed = (run) => NJ.judge(run, TREE).filter((c) => !c.ok).map((c) => c.name);

test("a newcomer met what they should", () => assert.deepStrictEqual(failed(good()), []));

test("what the game did before 2026-12-27: inside each other, told of flowering beds, given a home's quest", () => {
  const run = good();
  run.notices.push("7 of your beds and towers are flowering, and indoors nothing carries their pollen.");
  run.probe.frames[0].players[0].pos = at(-199.5, 47.5);
  run.probe.quest_on_hud = { id: "gs_first_steps", step: 1 };
  assert.deepStrictEqual(failed(run), ["nothing_of_a_home", "stands_apart", "first_steps"]);
});

test("each other way it can go wrong fails its own check", () => {
  const ways = {
    homes_closed: (r) => (r.homes.open = true),
    a_guest: (r) => (r.probe.last_welcome = "move"),
    told_why: (r) => (r.notices = []),
    sees_the_others: (r) => r.probe.frames[0].players.pop(),
    no_panic: (r) => r.panics.push("PANIC at ..."),
  };
  for (const [name, spoil] of Object.entries(ways)) {
    const run = good();
    spoil(run);
    assert.deepStrictEqual(failed(run), [name]);
  }
  assert.ok(NJ.judge({}, TREE).some((c) => !c.ok), "an empty record passes nothing it could not see");
});
