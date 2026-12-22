// The website says an amount of a game item in the desktop app's words (docs/design/ore-to-parts.md,
// rung 1): web/shared/amount.js against the examples in crates/humanity-core/src/amount.rs's own
// tests, read out of that file, so a change to one copy alone goes red here.
//
// Run: node --test scripts/tests/amount-web.test.js   (in `just rig-tests`)
//
// Seen red 2026-12-22 with the website's kilograms starting at two: "999.6 g: the desktop says '1 kg'"
// (the website said '1,000 g').
"use strict";
const { test } = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");

const ROOT = path.join(__dirname, "..", "..");
const A = require(path.join(ROOT, "web", "shared", "amount.js"));
const rust = fs.readFileSync(path.join(ROOT, "crates", "humanity-core", "src", "amount.rs"), "utf8");
const number = (s) => Number(s.replace(/_/g, "").replace(/u32$/, ""));

test("grams read the same on the website as in the app", () => {
  const block = rust.slice(rust.indexOf("fn an_amount_reads_the_way_a_person_says_it"), rust.indexOf('assert_eq!(mass_words(g), want'));
  const cases = [...block.matchAll(/\(([\d_.]+), "([^"]+)"\)/g)];
  assert.ok(cases.length >= 15, `only ${cases.length} examples read out of amount.rs`);
  for (const [, g, want] of cases) assert.strictEqual(A.massWords(number(g)), want, `${g} g: the desktop says '${want}'`);
});

test("a thing counted each keeps its x, and a material its weight", () => {
  const cases = [...rust.matchAll(/assert_eq!\((badge|amount)\("([a-z_0-9]+)", ([\d_]+)u32\), "([^"]+)"\)/g)];
  assert.ok(cases.length >= 3, `only ${cases.length} badge examples read out of amount.rs`);
  for (const [, fn, id, n, want] of cases) assert.strictEqual(A[fn](id, number(n)), want, `${fn}(${id}, ${n})`);
  assert.ok(!A.inGrams("bag_0") && !A.inGrams("mug") && A.inGrams("steel_beads_g"));
});
