// What the home's printers can make (data/printing/printers.ron and made_how.ron,
// docs/design/ore-to-parts.md sections 5 and 6) and what the recycler loses of their scrap
// (data/printing/recycler.ron), for the scripts that write the website's data:
// gen-recipes-json.js lists the prints beside recipes.csv's recipes. The same sums as
// crates/humanity-systems/src/printing.rs, whose test `the_website_lists_the_same_prints` holds
// data/recipes.json to them.
'use strict';
const fs = require('fs');
const path = require('path');
const { parseRon } = require('./ron-read.js');

const read = (...p) => fs.readFileSync(path.join(__dirname, '..', '..', 'data', ...p), 'utf8');

/** The way a thing is made: the first rule of made_how.ron that fits it, or null. `item` has the
 *  items.csv columns id, category, subcategory and base_material. */
function wayOf(made, item) {
  const kind = `${item.category}/${item.subcategory}`;
  const rule = made.rules.find((r) =>
    (!r.items || r.items.includes(item.id)) &&
    (!r.kinds || r.kinds.includes(kind) || r.kinds.includes(`${item.category}/*`)) &&
    (!r.materials || r.materials.includes(item.base_material)));
  return rule ? made.ways.find((w) => w.id === rule.way) || null : null;
}

/** The three tables. */
function printBook() {
  return { ...parseRon(read('printing', 'printers.ron')), made: parseRon(read('printing', 'made_how.ron')), recycler: parseRon(read('printing', 'recycler.ron')) };
}

/** Every print, by name: { item, name, about, station, feed, grams, hours }. `grams` are a new player's
 *  (Simplified): what the printer mills off goes back in by itself, all but what melting it loses.
 *  `hours` is the real machine's. */
function prints(book, items) {
  const out = [];
  for (const item of items) {
    if (!wayOf(book.made, item)?.prints) continue;
    const p = book.printers.find((q) => q.takes[item.base_material]);
    if (!p || Number(item.volume_l) > p.largest_l) continue;
    // A millionth over a whole gram is the sum's rounding, not a gram more.
    const melted = book.recycler.materials.find((r) => r.of.includes(item.base_material));
    const over = p.lost * (melted ? melted.lost : 1);
    const grams = Math.max(1, Math.ceil(Number(item.weight_kg) * 1000 * (1 + over) * (1 - 1e-6)));
    out.push({ item: item.id, name: book.name.replace('{item}', item.name), about: p.about, station: p.station, feed: p.takes[item.base_material], grams, hours: grams / 1000 / p.kg_an_hour });
  }
  return out.sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
}

module.exports = { printBook, wayOf, prints };
