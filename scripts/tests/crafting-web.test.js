// The website's recipe book (web/pages/crafting-app.js), run on the shipped data/recipes.json with a stand-in page:
// a craft's time reads as the desktop says it, and a canning recipe never leaves a jar size blank.
//
// Run: node --test scripts/tests/crafting-web.test.js   (in `just rig-tests`)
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

/** The recipe book's cards for these recipes, as the page writes them. */
async function cards(recipes) {
  const boxes = {};
  const box = () => ({ innerHTML: "", textContent: "", value: "", addEventListener() {}, querySelectorAll: () => [] });
  const t = (key, vars = {}) => {
    assert.strictEqual(typeof find(key), "string", `${key} is a word`);
    return find(key).replace(/\{\{(\w+)\}\}/g, (_, n) => vars[n]);
  };
  vm.runInNewContext(read("web", "pages", "crafting-app.js"), {
    document: { getElementById: (id) => (boxes[id] ||= box()), createElement: () => ({ set textContent(v) { this.innerHTML = v; } }) },
    fetch: async () => ({ json: async () => ({ recipes, categories: [] }) }),
    i18n: { t, html: t, has: (key) => typeof find(key) === "string", table: async () => (_, english) => english },
    Amount: require(path.join(ROOT, "web", "shared", "amount.js")),
  });
  await new Promise((done) => setImmediate(done));
  const html = boxes["recipe-grid"].innerHTML;
  assert.ok(!html.includes("craft-empty"), "the page drew the recipes");
  return html;
}
const shipped = JSON.parse(read("data", "recipes.json")).recipes;

test("a craft's time reads the same on the website as in the app", async () => {
  const rust = read("src", "gui", "pages", "crafting_tests.rs");
  const cases = [...rust.slice(rust.indexOf("fn a_craft_time_reads")).matchAll(/\(([\d.]+), "([^"]+)"\)/g)];
  assert.ok(cases.length >= 8, `only ${cases.length} examples read out of crafting_tests.rs`);
  for (const [, secs, want] of cases) {
    const html = await cards([{ ...shipped[0], craft_time_sec: Number(secs) }]);
    assert.ok(html.includes(`<span>${want}</span>`), `${secs} seconds: the desktop says '${want}'`);
  }
});

test("a jar size with no tested time says so", async () => {
  const html = await cards(shipped.filter((r) => r.id === "can_chili"));
  assert.match(html, /pints 75 min;/);
  assert.match(html, /quarts never, because no time for them has been tested;/);
});
