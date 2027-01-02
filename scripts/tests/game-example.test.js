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

// The sections web/shared/game-example.js draws, by their ids in the desktop's layout files.
const DRAWN = ["status", "equipment", "pack", "skills", "home", "storage", "garden", "mining", "vehicles", "quests", "fleet"];

// The skill sheet (2026-12-20, Avatar's Skills section): every row of data/skills/skills.csv, once,
// under its family, the families in data/skills/families.json's order, and each has its name's words.
test("the example's skills are every skill of the base set, by family", () => {
  const families = JSON.parse(read("data", "skills", "families.json")).families.map((f) => f.id);
  const rows = read("data", "skills", "skills.csv").split(/\r?\n/).filter((l) => l.trim() && !l.startsWith("#")).slice(1).map((l) => l.split(","));
  assert.deepStrictEqual(built.skills.map((f) => f.family), families.filter((f) => rows.some((r) => r[1] === f)));
  const listed = built.skills.flatMap((f) => f.skills.map((id) => [id, f.family]));
  assert.deepStrictEqual(listed.map(([id]) => id).sort(), rows.map((r) => r[0]).sort(), "each skill once");
  for (const [id, family] of listed) assert.strictEqual(family, rows.find((r) => r[0] === id)[1], `${id} under its own family`);
  const en = JSON.parse(read("data", "i18n", "en.json"));
  for (const [id] of listed) assert.ok(en.skills[id] && en.skills[id].name, `skills.${id}.name has words`);
});

test("the example's columns are the desktop's (data/gui/avatar.ron)", () => {
  const ron = parseRon(read("data", "gui", "avatar.ron"));
  // The picture of you is the game's: it draws the character who is in the world.
  for (const c of ron.columns) c.sections = c.sections.filter((s) => s !== "picture");
  assert.deepStrictEqual(
    built.avatar_layout.columns.map((c) => [c.title, c.sections]),
    ron.columns.map((c) => [c.title, c.sections]),
  );
  assert.strictEqual(built.avatar_layout.column_width, ron.column_width);
  // Every section the desktop shows has something the web page draws it from.
  for (const c of ron.columns) for (const s of c.sections) assert.ok(DRAWN.includes(s), `avatar.ron's section '${s}' has no part of the example page`);
  const shared = read("web", "shared", "game-example.js");
  for (const s of DRAWN) assert.match(shared, new RegExp(`\\b${s}: \\[`), `web/shared/game-example.js draws no '${s}' section`);
});

// Colony (2026-12-20): the shown widgets of data/gui/colony.json in its order, and the plant's figure.
test("the example's Colony is the desktop's widgets (data/gui/colony.json) and its plant", () => {
  const lay = JSON.parse(read("data", "gui", "colony.json"));
  assert.deepStrictEqual(built.colony_layout.widgets, lay.widgets.filter((w) => w.show !== false).map((w) => w.id));
  assert.strictEqual(built.colony_layout.card_width, lay.card_width);
  const app = read("web", "pages", "colony-app.js");
  for (const id of built.colony_layout.widgets) assert.match(app, new RegExp(`\\b${id}: function`), `colony-app.js draws no '${id}'`);
  assert.ok(built.colony_plant.reactor.length > 0 && built.colony_plant.mw > 0 && built.colony_plant.homes > 0, "a reactor has a name, a figure and the homes that share it");
});

// The colonies (2026-12-21, docs/design/colonies.md): every file in data/colonies/, yours first, each
// with the shown widgets that fit its kind, and Earth's card from the game's own Earth file.
test("the example's colonies are data/colonies/, the mothership first and Earth from planets/earth.ron", () => {
  const files = fs.readdirSync(path.join(ROOT, "data", "colonies")).filter((n) => n.endsWith(".json"));
  assert.strictEqual(built.colonies.length, files.length, "one colony per file");
  assert.deepStrictEqual(built.colonies.map((c) => c.id), ["mothership", "earth"]);
  assert.deepStrictEqual(built.colonies.map((c) => c.yours), [true, false]);
  const [ship, earth] = built.colonies;
  assert.deepStrictEqual(ship.widgets, ["where", "power", "air", "yard", "ways"]);
  assert.deepStrictEqual(earth.widgets, ["where", "planet", "ways", "market"]);
  // The market card takes the page's whole width, and its file is one the website can fetch.
  assert.deepStrictEqual(built.colony_layout.wide, ["market"]);
  assert.strictEqual(ship.market, null, "the mothership names no market");
  assert.ok(fs.existsSync(path.join(ROOT, "data", earth.market)), `data/${earth.market} is there`);
  assert.deepStrictEqual(earth.planet, { km: "12,742", g: "9.81", times: "1.00", hours: "24" });
  for (const c of built.colonies) for (const id of c.widgets) assert.ok(built.colony_layout.widgets.includes(id), `${c.id}'s '${id}' is a shown widget`);
});

test("the example's Your home is the desktop's widgets (data/gui/your_home.ron)", () => {
  const ron = parseRon(read("data", "gui", "your_home.ron"));
  assert.deepStrictEqual(built.your_home_layout.widgets, ron.widgets.filter((w) => w.show).map((w) => w.id));
  assert.strictEqual(built.your_home_layout.card_width, ron.card_width);
  // Each shown widget's picture, for its heading on the website (Your things' above its sections).
  for (const w of ron.widgets.filter((w) => w.show && w.icon)) assert.strictEqual(built.your_home_layout.icons[w.id], w.icon, `${w.id}'s picture`);
  // Your things' sections, as the file names them, each one the shared file draws; the widgets
  // that read a running world have none (game_example.home_more says so).
  assert.deepStrictEqual(built.your_home_layout.things, ron.things);
  for (const s of ron.things) assert.ok(DRAWN.includes(s), `your_home.ron's things names '${s}', which web/shared/game-example.js does not draw`);
  const app = read("web", "pages", "your-home-app.js");
  assert.match(app, /id === 'things'\) return lay\.things/, "web/pages/your-home-app.js draws Your things from the layout's own list");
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
