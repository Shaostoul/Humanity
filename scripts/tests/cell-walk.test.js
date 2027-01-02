// The cell homestead's walk (scripts/lib/cell-walk.js): the route the headless walk walks
// (`HumanityOS --sim walk`, CI's "Headless walk" step and the route check in `just verify`).
//
// Run: node --test scripts/tests/cell-walk.test.js   (in `just rig-tests`)
//
// Pure node: nothing is booted. The plan is built on the tree's own data (data/homes/homestead.ron,
// data/ship/home_pod.ron, the default start's household, the structure types), so a change to the
// layout that leaves the route walking into something fails here before any walk runs. Then one
// moved thing at a time, each naming what it broke: the reds the plan exists to give.

const { test } = require("node:test");
const assert = require("node:assert");
const path = require("path");
const CW = require("../lib/cell-walk");

const REPO = path.resolve(__dirname, "..", "..");
const TREE = CW.readCellTree(REPO);
const clone = (v) => JSON.parse(JSON.stringify(v));

test("the route fits the cell homestead and its pod as built", () => {
  const { plan, problems } = CW.buildCellPlan(TREE);
  assert.deepStrictEqual(problems, []);
  // The lift's car stands in the pod 18 m under the house, and the ride waits out 18 m at its speed.
  assert.ok(plan.pod_floor < -10, `the pod's floor ${plan.pod_floor} is not well under the house`);
  assert.ok(plan.ride_wait_s >= -plan.pod_floor / 1.5, `a ${plan.ride_wait_s} s wait is shorter than the ride`);
  assert.ok(plan.door, "the landing faces no door");
  const legs = CW.routeLegs(plan);
  assert.deepStrictEqual(
    legs.map((l) => l.id),
    ["in_at_the_front_door", "wall", "jump_under_roof", "jump_open", "lift_call", "lift_down", "lift_out_in_the_pod", "pod_to_the_stores", "pod_back_to_the_lift", "lift_up", "lift_out_at_home", "guided_to_the_commons", "taken_home", "guided_down_to_the_pod", "guided_back_up", "guided_to_the_cargo_hall", "guided_up_into_the_town", "guided_down_to_the_cargo_hall", "guided_home_along_the_line"]
  );
  // Every place the guide leads to is one Find finds (data/maps/ship_find.json, written by its own test).
  const finds = new Set(JSON.parse(require("fs").readFileSync(path.join(REPO, "data/maps/ship_find.json"), "utf8")).finds.map((f) => f.id));
  for (const s of legs.flatMap((l) => l.steps).filter((x) => x.do === "guide")) assert.ok(finds.has(s.to), `Find has no ${s.to}`);
  for (const l of legs.filter((x) => x.wall)) assert.ok(l.wall.a && l.wall.b, `${l.id}'s wall line has no ends`);
});

test("the pod's walls, zones and lift are read in the home's metres", () => {
  assert.ok(Array.isArray(TREE.pod_at) && TREE.pod_at[1] < 0, "the pod's `at` was not read");
  const lift = TREE.pod_structures.find((s) => s.id === CW.CELL_ROUTE.lift);
  assert.ok(lift, "the pod's lift was not read");
  assert.strictEqual(lift.pos[1], TREE.pod_at[1], "the lift's car does not start on the pod's floor");
  assert.ok(TREE.pod_walls.length > 0 && TREE.pod_walls.every((w) => w.base <= TREE.pod_at[1] + 3), "the pod's walls were not moved down with it");
  // The household's pod rows sit in the pod, not on the house's floor.
  const inPod = TREE.furniture.filter((f) => f.y0 < -10);
  assert.ok(inPod.length >= 5, `only ${inPod.length} pieces of the household stand in the pod`);
});

test("a spawn behind the table's chair is refused (the spawn before 2026-12-18)", () => {
  const tree = clone(TREE);
  tree.home.spawn = [2.0, 23.5];
  const { problems } = CW.buildCellPlan(tree);
  assert.ok(problems.some((p) => /Chair "chair_1"/.test(p)), problems.join("\n"));
});

test("a walk through a wall is refused", () => {
  const route = { ...CW.CELL_ROUTE, studio_walk: [[31.675, 37.0], [32.8, 37.8], [32.8, 40.5]] };
  const { problems } = CW.buildCellPlan(TREE, route);
  assert.ok(problems.some((p) => /walks into the wall \(34\.00, 39\.00\)/.test(p)), problems.join("\n"));
});

test("a landing out of the lift's call reach is refused, and one in its car", () => {
  const far = CW.buildCellPlan(TREE, { ...CW.CELL_ROUTE, landing: [32.6, 43.28] }).problems;
  assert.ok(far.some((p) => /beyond the lift's call reach/.test(p)), far.join("\n"));
  const inCar = CW.buildCellPlan(TREE, { ...CW.CELL_ROUTE, landing: [30.8, 43.28] }).problems;
  assert.ok(inCar.some((p) => /within a body's radius of the car/.test(p)), inCar.join("\n"));
});

test("a pod with no lift, and jumps under the wrong roofs, are refused", () => {
  const tree = clone(TREE);
  tree.pod_structures = [];
  assert.ok(CW.buildCellPlan(tree).problems.some((p) => /has no structure "lift"/.test(p)));
  const swapped = CW.buildCellPlan(TREE, { ...CW.CELL_ROUTE, jump_under: CW.CELL_ROUTE.jump_open, jump_open: CW.CELL_ROUTE.jump_under }).problems;
  assert.ok(swapped.some((p) => /no floor slab over the jump point/.test(p)), swapped.join("\n"));
  assert.ok(swapped.some((p) => /a floor slab stands over the open jump point/.test(p)), swapped.join("\n"));
});
