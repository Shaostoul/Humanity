// The web Maps page's level picker and ship plan (Maps increment 3: web/shared/level-picker.js,
// web/shared/ship-plan.js), the web twins of the app's src/gui/widgets/level_picker.rs and
// src/gui/pages/maps/ship_view.rs, fed the plan the app writes (data/maps/ship_plan.json). Pure
// node, no browser: runs in `just rig-tests`.
//
// What it holds: the picker's rows read top to bottom with you marked and Whole last, the same
// rule as the app's; the plan has the levels the app wrote, and the home's rooms on the ground;
// each level's walls in the home are exactly that storey's, and a wall rising through both storeys
// stands on both (the app's `wall_in_storey`).
//
// Since 2026-12-18 (the ship generator's goal 3) the shipped home is the one-person homestead on a
// ring cell: one storey of rooms, its 3 m house under the greenhouses' 5 m glass, so its second
// storey is the air over the house's roof (storeys [[0, 3], [3, 5]]), where only the walls that rise
// past 3 m stand (the greenhouses' and the lift's). Until then it was the acre's two-storey home,
// its Bedroom upstairs over the Dining Room.
//
// Seen red 2026-10-22 with the picker's rows left in the order given (bottom up) and
// `wallInStorey` taking every wall whose base is at or under the level's floor: "AssertionError
// [ERR_ASSERTION]: Expected values to be strictly deep-equal:" (the rows [-1, 0, 1, null]) and
// "AssertionError [ERR_ASSERTION]: the upper level's walls are not the upper floor's".

const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");

const ROOT = path.join(__dirname, "..", "..");
const { pickerRows } = require("../../web/shared/level-picker.js");
const Plan = require("../../web/shared/ship-plan.js");
const plan = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "maps", "ship_plan.json"), "utf8"));

const level = (ordinal) => ({ ordinal, short: ordinal >= 0 ? String(ordinal + 1) : `B${-ordinal}`, name: ordinal === 0 ? "Storey 1 (ground)" : ordinal > 0 ? `Storey ${ordinal + 1}` : `Basement ${-ordinal}` });

test("the picker's rows read top to bottom, you marked, Whole last", () => {
  const rows = pickerRows([level(-1), level(0), level(1)], 0, 1);
  assert.deepStrictEqual(rows.map((r) => r.ordinal), [1, 0, -1, null]);
  assert.strictEqual(rows[0].label, "2");
  assert.ok(rows[0].selected && !rows[3].selected);
  assert.strictEqual(rows[1].label, "1  · you");
  assert.strictEqual(rows[1].tooltip, "Storey 1 (ground) (you are on this level)");
  assert.strictEqual(rows[2].label, "B1");
  const whole = pickerRows([level(0), level(1)], null, null);
  assert.ok(whole[whole.length - 1].selected && whole[whole.length - 1].ordinal === null);
});

test("the plan the app wrote has its levels, and the home's rooms on the ground", () => {
  assert.deepStrictEqual(plan.levels.map((l) => [l.ordinal, l.name, l.floor]), [[0, "Storey 1 (ground)", 0], [1, "Storey 2", 3]]);
  const ordinals = new Set(plan.levels.map((l) => l.ordinal));
  for (const r of plan.rooms) assert.ok(ordinals.has(r.level), `${r.id} is on level ${r.level}, which the plan does not have`);
  const home = plan.rooms.filter((r) => String(r.id).startsWith("room-"));
  assert.ok(home.length >= 8, `the home's rooms: ${home.map((r) => r.id)}`);
  assert.deepStrictEqual(home.filter((r) => r.level !== 0).map((r) => r.id), [], "every room of the one-storey home is on the ground");
  const ground = Plan.roomsOn(plan, 0).map((r) => r.name);
  assert.ok(ground.includes("Studio") && ground.includes("Wet Room"), `the ground: ${ground}`);
  assert.deepStrictEqual(Plan.roomsOn(plan, 1).filter((r) => String(r.id).startsWith("room-")), [], "no room of the home is on Storey 2, the air over its roof");
  assert.ok(plan.rooms.find((r) => r.name === "Studio").fill, "the Studio has its room type's colour");
});

// Seen red 2026-10-23 with every room named: "corridor_0 is named on the plan". Since
// 2026-11-21 a zone's own floor reads as its zone ("The Commons") and a corridor has a name too;
// seen red then with the plan still naming every room whose name is not its id: "corridor_0 is
// named on the plan".
test("a corridor is not named, and a zone's floor is named as its zone", () => {
  const room = (id) => {
    const r = plan.rooms.find((x) => x.id === id);
    assert.ok(r, `no room ${id} in the plan`);
    return r;
  };
  assert.ok(!Plan.roomIsNamed(room("corridor_0")), "corridor_0 is named on the plan");
  const floor = room("commons:room_1");
  assert.ok(Plan.roomIsNamed(floor) && floor.name === "The Commons", `the Commons' floor: ${floor.name}`);
  assert.ok(Plan.zoneFloor(floor) && !Plan.zoneFloor(room("corridor_0")));
  const studio = plan.rooms.find((x) => x.name === "Studio");
  assert.ok(studio, "the Studio is on the plan");
  assert.ok(Plan.roomIsNamed(studio) && !Plan.zoneFloor(studio));
});

test("a level's walls are those standing in its storey, body by body", () => {
  const home = plan.bodies.find((b) => b.id === "home");
  const [ox, , oz] = home.origin;
  // The home's segments on each level (walls stacked one over the other share their x and z, so
  // they are compared as sorted lists, not sets).
  const inHome = (s) => [s[0], s[2]].every((x) => x >= ox - 0.01 && x <= ox + home.size[0] + 0.01) && [s[1], s[3]].every((z) => z >= oz - 0.01 && z <= oz + home.size[2] + 0.01);
  const homeAt = (o) => Plan.wallsAt(plan, o).filter(inHome).map((s) => s.join(",")).sort();
  const key = (w) => [ox + w[0], oz + w[1], ox + w[2], oz + w[3]].join(",");
  // Every wall of the shipped home stands on the ground; those rising past the house's 3 m roof
  // (the greenhouses' 5 m glass, the lift's 3.65 m shaft) stand on Storey 2 as well.
  const through = home.walls.filter((w) => w[4] < 0.01 && w[5] > 3.01);
  const ground = home.walls.filter((w) => w[4] < 0.01);
  assert.ok(through.length > 0 && through.length < ground.length, "the shipped home has walls that rise past its roof and walls that do not");
  assert.deepStrictEqual(homeAt(1), through.map(key).sort(), "the upper level's walls are not the ones rising through it");
  assert.deepStrictEqual(homeAt(0), ground.map(key).sort(), "the ground level's walls are not the ground floor's");
  // A wall from the ground to the roof stands on both.
  const two = [[0, 3], [3, 6]];
  assert.strictEqual(Plan.wallInStorey(two, [0, 0, 1, 0, 0, 2.5], 1), false, "a ground wall under the slab is not upstairs");
  assert.strictEqual(Plan.wallInStorey(two, [0, 0, 1, 0, 0, 6], 1), true, "a wall to the roof is upstairs too");
  assert.strictEqual(Plan.wallInStorey(two, [0, 0, 1, 0, 0, 6], 0), true);
  assert.strictEqual(Plan.wallInStorey(two, [0, 0, 1, 0, 3, 4], 0), false, "an upstairs guard is not downstairs");
});
