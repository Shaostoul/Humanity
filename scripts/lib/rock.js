// What rock is made of and what the refinery makes of it (data/asteroids/rock.ron,
// docs/design/ore-to-parts.md sections 4.1 and 4.2), for the scripts that write the website's data:
// gen-recipes-json.js (the refinery's recipes, which recipes.csv does not list) and gen-game-example.js
// (the asteroids of a new world). The same sums as crates/humanity-systems/src/refining.rs, whose test
// `the_website_lists_the_refinerys_own_recipes` holds data/recipes.json to them. At Simplified, the
// level a new player starts at (Settings > Gameplay > Machine speed): everything out in one batch.
'use strict';
const fs = require('fs');
const path = require('path');
const { parseRon } = require('./ron-read.js');

const read = (...p) => fs.readFileSync(path.join(__dirname, '..', '..', 'data', ...p), 'utf8');

/** The table, with `faster`: how many times faster than the real machine a new player's refinery runs. */
function rockBook() {
  const book = parseRon(read('asteroids', 'rock.ron'));
  const making = JSON.parse(read('gameplay', 'levels.json')).settings.find((s) => s.id === 'making');
  const level = making.levels.find((l) => l.id === making.default);
  if (level.id !== 'simplified') throw new Error(`rock.js works out the Simplified batches, and a new player starts at ${level.id}`);
  return { ...book, faster: level.value };
}

/** What `grams` of `kind` come apart into: [[item, how many], ...], the slag last. `weight(id)` is what
 *  one of an item weighs in grams. Not whole numbers: what is under one is kept until it makes one. */
function makes(book, kind, grams, weight) {
  const r = book.refinery;
  const named = Object.values(kind.holds).reduce((n, g) => n + g, 0);
  // Rounded figures may name a few grams over the tonne: every one is then that hair smaller.
  const fit = Math.min(1, 1e6 / named);
  const holds = (e) => (kind.holds[e] || 0) * fit;
  const takes = [...r.takes, ...r.takes_light];
  // What is left of an element once everything that binds it has its share (`left_of`).
  const left_of = (e) => takes.reduce((n, t) => n - ((t.binds || {})[e] ? t.binds[e] * left_of(t.element) : 0), holds(e));
  const taken = takes.map((t) => [t.item, left_of(t.element) * (t.makes === undefined ? 1 : t.makes)]).filter(([, g]) => g > 0);
  const gone = new Set([...r.gases, ...takes.map((t) => t.element)]);
  const left = Object.entries(kind.holds).filter(([e]) => !gone.has(e)).reduce((n, [e]) => n + left_of(e) * (1 + (r.slag_oxygen[e] || 0)), 0);
  // Three significant figures: the table's own.
  return [...taken, [r.slag, left + 1e6 - named * fit]].map(([id, g]) => [id, Number(((g * grams) / 1e6 / weight(id)).toPrecision(3))]);
}

module.exports = { rockBook, makes };
