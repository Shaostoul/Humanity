// The website's copy of what the refinery makes of asteroid rock (scripts/lib/rock.js, used by
// gen-recipes-json.js and gen-game-example.js): it adds up to what went in, and a trip to M-12 is
// mostly iron. The amounts themselves are held to the app's own by refining_tests.rs
// (`the_website_lists_the_refinerys_own_recipes`), which reads data/recipes.json.
//
// Run: node --test scripts/tests/rock-web.test.js   (in `just rig-tests`)
//
// Seen red 2026-12-22 with the oxygen left out of the slag: "stony: 3349.61125 g out of 5000 g".
"use strict";
const { test } = require("node:test");
const assert = require("node:assert");
const { rockBook, makes } = require("../lib/rock.js");
const { parseRon } = require("../lib/ron-read.js");

const book = rockBook();
const each = (kind) => makes(book, kind, 5000, () => 1);

test("nothing the refinery makes weighs more than the rock did, and most of it is accounted for", () => {
  assert.ok(book.kinds.length >= 3);
  for (const k of book.kinds) {
    const out = each(k).reduce((n, [, g]) => n + g, 0);
    // The rest is the oxygen the electricity frees, which goes to the ship's air.
    assert.ok(out <= 5000.5 && out >= 4200, `${k.id}: ${out} g out of 5000 g`);
  }
});

test("a trip to the metal asteroid is nine tenths iron", () => {
  const metal = book.kinds.find((k) => k.id === "metallic");
  const got = Object.fromEntries(makes(book, metal, 85000, () => 1));
  assert.ok(got.iron_beads_g > 76000 && got.iron_beads_g < 78000, `${got.iron_beads_g} g of iron`);
  assert.ok(got.platinum_beads_g > 2 && got.platinum_beads_g < 3, `${got.platinum_beads_g} g of platinum`);
});

test("the reader takes RON's maps with keys in quotes", () => {
  assert.deepStrictEqual(parseRon('(a: { "Fe": 1.5, "Ni": 2.0, }, b: {})'), { a: { Fe: 1.5, Ni: 2 }, b: {} });
  assert.throws(() => parseRon("{ Fe: 1.5 }"), /a key in quotes/);
});
