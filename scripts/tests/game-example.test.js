// The website's example of the game (scripts/gen-game-example.js writes data/game_example.json, which
// web/pages/avatar-app.js shows): that the file is what the game's data gives now, that it mirrors the
// desktop's columns, and that the home it shows is filled out (the operator, 2026-12-19: "Let's fill
// things out. Furniture, cutlery, machines, etc.").
//
// Run: node --test scripts/tests/game-example.test.js   (CI: .github/workflows/verify.yml)

const { test } = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");

const { parseRon } = require("../lib/ron-read.js");
const G = require("../gen-game-example.js");

const ROOT = path.join(__dirname, "..", "..");
const read = (...p) => fs.readFileSync(path.join(ROOT, ...p), "utf8");

const built = G.build();

/** Every item id under a storage place, with its count. */
function idsIn(node, out = {}) {
  for (const t of node.items || []) if (t.id) out[t.id] = (out[t.id] || 0) + t.qty;
  for (const c of node.children || []) idsIn(c, out);
  return out;
}

test("data/game_example.json is what the game's data gives now (run node scripts/gen-game-example.js)", () => {
  const have = read("data", "game_example.json").replace(/\r\n/g, "\n");
  assert.strictEqual(have, G.text(), "data/game_example.json is stale: run node scripts/gen-game-example.js and commit it");
});

test("the example's columns are the desktop's (data/gui/avatar.ron)", () => {
  const ron = parseRon(read("data", "gui", "avatar.ron"));
  assert.deepStrictEqual(
    built.layout.columns.map((c) => [c.title, c.sections]),
    ron.columns.map((c) => [c.title, c.sections]),
  );
  assert.strictEqual(built.layout.column_width, ron.column_width);
  // Every section the desktop shows has something the web page draws it from.
  const drawn = ["status", "equipment", "pack", "home", "storage", "garden", "mining", "vehicles", "quests", "fleet", "crafting"];
  for (const c of ron.columns) for (const s of c.sections) assert.ok(drawn.includes(s), `avatar.ron's section '${s}' has no part of the example page`);
  const app = read("web", "pages", "avatar-app.js");
  for (const s of drawn) assert.match(app, new RegExp(`\\b${s}: \\[`), `web/pages/avatar-app.js draws no '${s}' section`);
});

test("the backpack is the default start's kit, each item in data/items.csv, weighed from it", () => {
  const starts = parseRon(read("data", "homes", "starts.ron"));
  const start = starts.starts.find((s) => s.id === starts.default);
  const items = G.readItems(read("data", "items.csv"));
  assert.deepStrictEqual(built.pack.map((p) => [p.id, p.qty]), start.kit.map(([id, q]) => [id, q]));
  for (const p of built.pack) assert.ok(items[p.id], `${p.id} is not in data/items.csv`);
  const kg = start.kit.reduce((a, [id, q]) => a + items[id].kg * q, 0);
  assert.ok(Math.abs(built.carry.kg - kg) < 0.05, `carry ${built.carry.kg} kg, the kit weighs ${kg}`);
  assert.ok(built.carry.kg < built.carry.kg_max, "a new character's kit is more than the pack carries");
});

test("the home's storage is filled out: dishes, cutlery, pots, linens, clothes, tools, cleaning and food", () => {
  const have = idsIn(built.storage);
  const want = {
    dishes: ["dinner_plate_0", "bowl_0", "enamel_camp_mug_0", "drinking_glass_0"],
    cutlery: ["dinner_fork_0", "table_knife_0", "soup_spoon_0", "spoon_0"],
    "pots and pans": ["frying_pan_0", "saucepan_0", "stockpot_0", "stovetop_kettle_0"],
    canners: ["water_bath_canner_0", "pressure_canner_0"],
    linens: ["bed_sheet_set_0", "pillow_0", "wool_blanket_0", "towel_0", "dish_towel_0"],
    clothes: ["t_shirt_0", "pants_0", "socks_0", "coat_winter_0"],
    tools: ["hammer_0", "multimeter_0", "shovel_0", "watering_can_0"],
    cleaning: ["broom_0", "mop_0", "dish_soap_0", "laundry_detergent_0"],
    food: ["canned_food_0", "cooking_oil_0"],
  };
  for (const [what, ids] of Object.entries(want)) {
    for (const id of ids) assert.ok(have[id], `the home's storage keeps no ${id} (${what})`);
  }
  assert.ok(Object.keys(have).length >= 100, `only ${Object.keys(have).length} kinds of thing in the home's storage`);
});

test("the home stands furnished, with its machines, room by room", () => {
  const things = built.home.flatMap((r) => r.things);
  const furniture = things.filter((t) => t.kind === "furniture").map((t) => t.label);
  const machines = things.filter((t) => t.kind === "machine").map((t) => t.label);
  for (const f of ["Bed", "Wardrobe", "Chair"]) assert.ok(furniture.includes(f), `no ${f} among the home's furniture: ${furniture}`);
  assert.ok(machines.length >= 8, `only ${machines.length} machines in the home: ${machines}`);
  assert.ok(built.garden.length > 0, "the garden shows no grow areas");
  for (const r of built.home) assert.ok(r.room && r.things.length, `a room with no name or nothing in it: ${JSON.stringify(r)}`);
});

test("the storage holds nothing a quest asks the player to gather (a Gather step counts home storage)", () => {
  const have = { ...idsIn(built.storage) };
  for (const v of built.vehicles) Object.assign(have, idsIn(v));
  for (const f of fs.readdirSync(path.join(ROOT, "data", "quests")).filter((n) => n.endsWith(".ron"))) {
    for (const q of parseRon(read("data", "quests", f))) {
      for (const s of q.steps) {
        const id = s.objective && s.objective.item_id;
        if (id) assert.ok(!have[id], `the home's storage already holds ${id}, which ${q.id}'s step "${s.description}" asks the player to gather`);
      }
    }
  }
});

test("readItems refuses an items.csv whose volume_l is no longer its last column", () => {
  const csv = "id,name,category,subcategory,weight_kg,volume_l,description\nx_0,X,Tools,hand,1,2,a thing\n";
  assert.throws(() => G.readItems(csv), /volume_l is no longer the last column/);
  const ok = G.readItems("id,name,category,subcategory,weight_kg,description,volume_l\nx_0,X,Tools,hand,1,a, comma,2\n");
  assert.deepStrictEqual(ok.x_0, { name: "X", category: "Tools", subcategory: "hand", kg: 1, l: 2 });
});
