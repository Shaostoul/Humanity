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
// its Bedroom upstairs over the Dining Room. Since the same day the ship builds a home pod 18 m
// under every plot, Basement 1 (data/ship/home_pod.ron): its rooms and walls are on that level and
// on no other, and no house's are on it (`bodyOnLevel`, ship/levels.rs body_on_level).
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
  assert.deepStrictEqual(plan.levels.map((l) => [l.ordinal, l.name, l.floor]), [[-2, "Basement 2", -18], [-1, "Basement 1", -9], [0, "Storey 1 (ground)", 0], [1, "Storey 2", 3]]);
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

// Seen red 2026-12-31 with the names drawn without `boxes`: "The square" over "The town centre" (GitHub issue 209).
test("no name on the plan is written over another, the chosen place's too", () => {
  const Find = require("../../web/shared/ship-find.js");
  const finds = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "maps", "ship_find.json"), "utf8")).finds;
  const square = finds.find((f) => f.name === "The square"), colours = { alpha: 0.3, halo: "halo", label: "label" };
  assert.ok(square, "the town centre has its square");
  let crowded = 0;
  for (const scale of [1.6, 2, 3, 6, 12, 24]) {
    const names = [];
    const ctx = new Proxy({ measureText: (s) => ({ width: s.length * 6.5 }) }, {
      get: (o, k) => (k in o ? o[k] : () => {}),
      set: (o, k, v) => { o[k] = v; return true; },
    });
    ctx.fillText = (s, x, y) => { if (ctx.fillStyle === "label") names.push({ s, box: ctx.textAlign === "left" ? [x, y - 6, x + s.length * 6.5, y + 6] : [x - s.length * 3.25, y - 6, x + s.length * 3.25, y + 6] }); };
    const view = { cx: square.at[0], cz: square.at[2], scale, w: 1400, h: 900 };
    const level = plan.rooms.find((r) => r.name === "The square").level;
    Plan.draw(ctx, plan, view, level, colours, Find.boxes(ctx, view, square));
    const before = names.length;
    Find.draw(ctx, view, null, square, colours, level);
    assert.equal(names.length, before + 1, "the chosen place's own name");
    crowded += before;
    for (const [i, a] of names.entries()) for (const b of names.slice(i + 1)) assert.ok(a.box[2] <= b.box[0] || b.box[2] <= a.box[0] || a.box[3] <= b.box[1] || b.box[3] <= a.box[1], a.s + " over " + b.s + " at " + scale);
  }
  assert.ok(crowded > 5, "rooms are named round it: " + crowded);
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

// Seen red 2026-12-18 with every body drawn at every level at its nearest storey (`wallsAt` before
// `bodyOnLevel`): "the home pod's walls are drawn on the ground".
// Since 2027-01-01 the lowest floor is Basement 2: the trams' platforms, half way down, are Basement 1.
test("the home pod is on Basement 2 and on no other level, and no house is on either basement", () => {
  const pod = plan.bodies.find((b) => b.id === "pod-r0-32-0");
  assert.ok(pod, "the plan has r0-32-0's home pod");
  const podRooms = plan.rooms.filter((r) => String(r.id).startsWith("pod-r0-32-0:"));
  // One open room round the lift's shaft (its areas are the HUD's, not walled rooms), the shaft, and
  // the refuge (2026-12-22).
  assert.deepStrictEqual(podRooms.map((r) => r.name).sort(), ["Home pod", "Lift", "Refuge"], `the pod's rooms: ${podRooms.map((r) => r.id)}`);
  assert.deepStrictEqual(podRooms.filter((r) => r.level !== -2).map((r) => r.id), [], "every room of the pod is on Basement 2");
  // Each body alone in the plan: the pod's walls are on Basement 2 and not on Basement 1, the ground
  // or Storey 2; the home's are on neither basement.
  const alone = (b) => ({ ...plan, bodies: [b] });
  assert.ok(Plan.wallsAt(alone(pod), -2).length > 0, "the home pod's walls are drawn on Basement 2");
  assert.deepStrictEqual(Plan.wallsAt(alone(pod), -1), [], "the home pod's walls are drawn on Basement 1");
  assert.deepStrictEqual(Plan.wallsAt(alone(pod), 0), [], "the home pod's walls are drawn on the ground");
  assert.deepStrictEqual(Plan.wallsAt(alone(pod), 1), [], "the home pod's walls are drawn on Storey 2");
  const home = plan.bodies.find((b) => b.id === "home");
  for (const down of [-1, -2]) assert.deepStrictEqual(Plan.wallsAt(alone(home), down), [], `the home's walls are drawn on level ${down}`);
  assert.ok(Plan.wallsAt(alone(home), 0).length > 0 && Plan.wallsAt(alone(home), 1).length > 0, "the home's walls are on the ground and Storey 2");
});

// The plan names ROOMS; a place is named by Find (data/maps/ship_find.json, the app's
// `place_words`), the one source of those words. Until 2026-12-21 every body also carried a label
// nothing drew, and it called the four parks "A neighbour's home (park-r23)" when they were built in.
// Seen red 2026-12-21 against that file: "Expected values to be strictly deep-equal", listing every
// body from "home: Your home" to "plot:park-r47: A neighbour's home (park-r47)".
test("a body on the plan carries no name of its own: Find names the places", () => {
  const labelled = plan.bodies.filter((b) => "label" in b).map((b) => `${b.id}: ${b.label}`);
  assert.deepStrictEqual(labelled, []);
});
