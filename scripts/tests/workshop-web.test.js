// The website's Workshop (web/pages/workshop-app.js, 2026-12-24), run on the shipped data/recipes.json and layout
// against a stand-in page that holds only what the page script built in it.
//
// - Every bench is in one part, the ship's shared machines in the colony's laboratory, and the part and the bench
//   chosen narrow the list; a recipe open that is no longer among them closes.
// - The columns stand as the app's do (data/gui/workshop.json): three, two with the bench in a list, or one.
// - A craft's time reads as the desktop says it, and a canning recipe never leaves a jar size blank.
//
// Run: node --test scripts/tests/workshop-web.test.js   (in `just rig-tests`)
"use strict";
const { test } = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");
const vm = require("vm");

const ROOT = path.join(__dirname, "..", "..");
const read = (...p) => fs.readFileSync(path.join(ROOT, ...p), "utf8");
const words = JSON.parse(read("data", "i18n", "en.json"));
const find = (key) => key.split(".").reduce((o, k) => (o || {})[k], words);
const t = (key, vars = {}) => {
  assert.strictEqual(typeof find(key), "string", `${key} is a word`);
  return find(key).replace(/\{\{(\w+)\}\}/g, (_, n) => vars[n]);
};
const book = JSON.parse(read("data", "recipes.json"));

/** An element that keeps its words, its children, its attributes and what it does when pressed. */
class El {
  constructor(tag) { Object.assign(this, { tag, own: "", children: [], attrs: {}, on: {}, dataset: {}, hidden: false, value: "", className: "", props: {} }); }
  get textContent() { return this.own + this.children.map((c) => c.textContent).join("\n"); }
  set textContent(v) { this.own = String(v); this.children = []; }
  get style() { return { setProperty: (k, v) => { this.props[k] = v; } }; }
  get classList() { return { toggle: (c, on) => { this.props[c] = on; } }; }
  setAttribute(k, v) { this.attrs[k] = String(v); }
  appendChild(e) { this.put = (this.put || 0) + 1; this.children = this.children.filter((c) => c !== e).concat(e); return e; }
  addEventListener(kind, f) { this.on[kind] = f; }
  getBoundingClientRect() { return { top: 100 }; }
  walk() { return this.children.flatMap((c) => [c, ...c.walk()]); }
  querySelectorAll(q) { return this.walk().filter((e) => (q === "button" ? e.tag === "button" : e.attrs["aria-pressed"] === "true")); }
  focus() { El.focused = this; }
  scrollIntoView() { El.scrolled = this; }
  querySelector(q) { return (this.found ||= new El(q)); }
}

/** The page `width` pixels wide, drawn with these recipes. */
async function open(width = 1400, recipes = book.recipes) {
  const boxes = {};
  const byId = (id) => (boxes[id] ||= new El("div"));
  const files = { "/data/recipes.json": { ...book, recipes }, "/data/gui/workshop.json": JSON.parse(read("data", "gui", "workshop.json")), "/data/crafting/categories.json": JSON.parse(read("data", "crafting", "categories.json")) };
  const document = { getElementById: byId, createElement: (tag) => new El(tag), documentElement: { clientWidth: width } };
  const wrong = [], heard = {};
  El.focused = El.scrolled = null;
  vm.runInNewContext(read("web", "pages", "workshop-app.js"), {
    document,
    window: { addEventListener: (kind, f) => { heard[kind] = f; }, scrollY: 0 },
    console: { error: (...a) => wrong.push(a.map(String).join(" ")) },
    fetch: async (url) => ({ ok: url in files, json: async () => structuredClone(files[url]) }),
    i18n: { t, tn: (key, n) => t(`${key}.${n === 1 ? "one" : "other"}`, { n }), has: (key) => typeof find(key) === "string", hint: (e, key) => { t(key); return e; }, fill: (e, key) => { e.textContent = t(key); }, table: async () => (_, english) => english },
    Amount: require(path.join(ROOT, "web", "shared", "amount.js")),
  });
  await new Promise((done) => setTimeout(done, 5));
  assert.deepStrictEqual(wrong, [], "the page drew");
  const rows = (id) => byId(id).children.map((li) => li.children[0]);
  const name = (r) => (r.children.find((c) => c.tag === "strong") || r.children[0]).textContent; // a bench's card starts with its picture
  const names = (id) => rows(id).map(name);
  return {
    byId, names, resize: (w) => { document.documentElement.clientWidth = w; heard.resize(); },
    press: (id, what) => { const row = rows(id).find((r) => name(r) === what); assert.ok(row, `${what} is listed`); row.on.click(); },
    shown: () => ["benches", "recipes", "making"].filter((c) => !byId(`ws-${c}`).hidden),
  };
}

test("every bench is in one part, the shared machines in the colony's laboratory", async () => {
  const page = await open();
  assert.deepStrictEqual(book.shared, ["dock_printer_0"], "what the ship shares");
  const home = page.names("ws-bench-list");
  assert.deepStrictEqual(home.slice(0, 2), ["All benches", "By hand"]);
  page.byId("ws-part-colony").on.click();
  const colony = page.names("ws-bench-list");
  assert.deepStrictEqual(colony, ["Dock printer"], "one bench, so no line for all of them");
  const benches = new Set(book.recipes.map((r) => r.station || "By hand"));
  assert.deepStrictEqual([...home.slice(1), ...colony].sort(), [...benches].sort(), "each bench once");
  const here = page.names("recipe-list");
  assert.strictEqual(here.length, book.recipes.filter((r) => r.station_id === "dock_printer_0").length);
  assert.ok(here.includes("Build Spacecraft Pod"));
  assert.strictEqual(page.byId("ws-bench").value, "dock_printer_0", "and a narrow window's list has it chosen, not nothing");
});

// Seen red 2027-01-01 with bench_loom.svg away: "Loom".
test("each bench has its drawing", async () => {
  const page = await open();
  for (const part of ["home", "colony"]) {
    page.byId("ws-part-" + part).on.click();
    for (const li of page.byId("ws-bench-list").children) {
      const [pic, name] = li.children[0].children, src = pic.children[0].src;
      assert.ok(fs.existsSync(path.join(__dirname, "..", "..", src)), name.textContent + ": " + src);
    }
  }
});

test("a bench narrows the list and the kinds, and closes a recipe made elsewhere", async () => {
  const page = await open();
  page.press("recipe-list", "Carve Fishing Rod");
  assert.match(page.byId("recipe-card").textContent, /^Carve Fishing Rod\n/);
  page.press("ws-bench-list", "Forge");
  assert.strictEqual(page.byId("recipe-card").textContent, t("crafting.select_recipe"), "the rod is the workbench's");
  assert.deepStrictEqual(page.names("recipe-list"), book.recipes.filter((r) => r.station === "Forge").map((r) => r.name));
  const kinds = page.byId("ws-kind").children.flatMap((c) => (c.tag === "optgroup" ? c.children : [])).map((o) => o.value).sort();
  assert.deepStrictEqual(kinds, [...new Set(book.recipes.filter((r) => r.station === "Forge").map((r) => r.category))].sort(), "only the kinds the forge makes");
  page.press("recipe-list", "Craft Wrench");
  page.press("ws-bench-list", "All benches");
  assert.match(page.byId("recipe-card").textContent, /^Craft Wrench\n/, "the wrench stays open among them all");
  page.byId("recipe-search").value = "ARMOR";
  page.byId("recipe-search").on.input();
  assert.ok(page.names("recipe-list").length > 5, "a search finds a kind of thing");
});

test("every kind of recipe is in one group of the picker", async () => {
  const page = await open();
  const groups = page.byId("ws-kind").children.filter((c) => c.tag === "optgroup");
  assert.ok(groups.length > 1 && groups.every((g) => g.label), "the app's groups, named");
  const kinds = groups.flatMap((g) => g.children.map((o) => o.value)).sort();
  assert.deepStrictEqual(kinds, [...new Set(book.recipes.filter((r) => !book.shared.includes(r.station_id)).map((r) => r.category))].sort());
});

test("the columns stand as the app's do: three, two with the bench picked from a list, or one", async () => {
  const wide = await open(1280);
  assert.deepStrictEqual(wide.shown(), ["benches", "recipes", "making"]);
  assert.ok(wide.byId("ws-bench-row").hidden && wide.byId("game-panes").hidden, "no list and no buttons");
  const sideways = await open(915);
  assert.deepStrictEqual(sideways.shown(), ["recipes", "making"]);
  assert.ok(!sideways.byId("ws-bench-row").hidden, "the bench is picked over the recipes");
  const phone = await open(412);
  assert.deepStrictEqual(phone.shown(), ["benches"], "a phone opens on the benches' pictures, not on a thousand recipes (2027-01-01)");
  assert.strictEqual(phone.byId("game-panes").children.length, 3, "a button for each column");
  phone.press("recipe-list", "Carve Fishing Rod");
  assert.deepStrictEqual(phone.shown(), ["making"], "a recipe pressed opens");
  assert.strictEqual(El.focused, phone.byId("recipe-card"), "and the keyboard and a screen reader go on there");
  assert.strictEqual(El.scrolled, phone.byId("game-panes"), "at its top, under the banner");
  phone.byId("game-panes").children[0].on.click();
  assert.deepStrictEqual(phone.shown(), ["benches"]);
  phone.press("ws-bench-list", "Stove");
  assert.deepStrictEqual(phone.shown(), ["recipes"], "a bench pressed shows its recipes");
});

test("a window that changes its size moves no column: a phone's keyboard opening is one, over the search box", async () => {
  const page = await open(412);
  const put = page.byId("ws-columns").put;
  page.resize(411);
  assert.strictEqual(page.byId("ws-columns").put, put, "nothing taken out and put back");
  page.resize(915);
  assert.deepStrictEqual(page.shown(), ["recipes", "making"]);
  assert.strictEqual(page.byId("ws-columns").put, put);
});

test("a craft's time reads the same on the website as in the app", async () => {
  const rust = read("src", "gui", "pages", "crafting_tests.rs");
  const cases = [...rust.slice(rust.indexOf("fn a_craft_time_reads")).matchAll(/\(([\d.]+), "([^"]+)"\)/g)];
  assert.ok(cases.length >= 8, `only ${cases.length} examples read out of crafting_tests.rs`);
  for (const [, secs, want] of cases) {
    const page = await open(1400, [{ ...book.recipes[0], craft_time_sec: Number(secs) }]);
    assert.ok(page.byId("recipe-list").textContent.includes(`\n${want} · `), `${secs} seconds: the desktop says '${want}'`);
  }
});

test("a jar size with no tested time says so", async () => {
  const page = await open();
  page.press("recipe-list", "Can Chili");
  const card = page.byId("recipe-card").textContent;
  assert.match(card, /pints 75 min;/);
  assert.match(card, /quarts never, because no time for them has been tested;/);
});
