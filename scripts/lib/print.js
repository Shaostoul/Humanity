// What the home's printers can make (data/printing/printers.ron and made_how.ron), what a person puts together
// from their parts (put_together.ron), docs/design/ore-to-parts.md
// sections 5 and 6, what its rolling mill draws (data/feedstock/forms.ron) and
// what the recycler loses of their scrap (data/printing/recycler.ron), for the scripts that write the website's data:
// gen-recipes-json.js lists the prints beside recipes.csv's recipes. The same sums as
// crates/humanity-systems/src/printing.rs, whose test `the_website_lists_the_same_prints` holds
// data/recipes.json to them.
'use strict';
const fs = require('fs');
const path = require('path');
const { parseRon } = require('./ron-read.js');

const read = (...p) => fs.readFileSync(path.join(__dirname, '..', '..', 'data', ...p), 'utf8');

/** Whether a line of a table fits a thing. `item` has the items.csv columns id, category, subcategory and
 *  base_material. */
const fits = (rule, item) => {
  const kind = `${item.category}/${item.subcategory}`;
  return (!rule.items || rule.items.includes(item.id)) &&
    (!rule.kinds || rule.kinds.includes(kind) || rule.kinds.includes(`${item.category}/*`)) &&
    (!rule.materials || rule.materials.includes(item.base_material));
};

/** The way a thing is made: the first rule of made_how.ron that fits it, or null. */
function wayOf(made, item) {
  const rule = made.rules.find((r) => fits(r, item));
  return rule ? made.ways.find((w) => w.id === rule.way) || null : null;
}

/** The form a person working `made` by hand at `station` makes of its beads first, or null: a smith does not
 *  hammer beads, and a kit's parts are printed (feedstock.rs `shaped_first`, held to it by
 *  `the_smiths_bar_comes_first`). `id` is the recipe's. */
function shapedFirst(forms, id, station, inputs, made) {
  if (isKit(id)) return inputs.some((feed) => !(forms.soft[station] || []).includes(feed) && forms.materials.some((m) => m.beads === feed && m.forms[forms.printed])) ? forms.printed : null;
  if (!made || !forms.worked_at.includes(station)) return null;
  const rule = forms.wants.find((w) => fits(w, made));
  return rule && inputs.some((feed) => forms.materials.some((m) => m.beads === feed && m.forms[rule.form])) ? rule.form : null;
}

/** Whether a recipe is a kit's: put together from printed parts (kits.rs `is_kit`). */
const isKit = (id) => id.startsWith('kit_');

/** The five tables. */
function printBook() {
  const table = (...p) => parseRon(read(...p));
  return { ...table('printing', 'printers.ron'), made: table('printing', 'made_how.ron'), recycler: table('printing', 'recycler.ron'), forms: table('feedstock', 'forms.ron'), kits: table('printing', 'put_together.ron') };
}

/** Whole grams that go in for `grams` of a thing of `item`'s material when `lost` of it, on top, is cut off:
 *  a new player's (Simplified), where that goes back in by itself, all but what melting it loses. */
function takes(book, item, grams, lost) {
  const melted = book.recycler.materials.find((r) => r.of.includes(item.base_material));
  // A millionth over a whole gram is the sum's rounding, not a gram more.
  return Math.max(1, Math.ceil(grams * (1 + lost * (melted ? melted.lost : 1)) * (1 - 1e-6)));
}

const byName = (a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0);

/** Every print, by name: { id, item, qty, name, template, about, station, feed, grams, hours }. `hours` is the
 *  real machine's, and `template` the name before the item's own went in ("Print {item}"). */
function prints(book, items) {
  const out = [];
  for (const item of items) {
    // Parts by weight are Realistic's: a new player's recipes ask for what they are printed from.
    if (!wayOf(book.made, item)?.prints || /_g$/.test(item.id)) continue;
    const p = book.printers.find((q) => q.takes[item.base_material]);
    if (!p || Number(item.volume_l) > p.largest_l) continue;
    const grams = takes(book, item, Number(item.weight_kg) * 1000, p.lost);
    out.push({ id: `print_${item.id}`, item: item.id, qty: 1, name: book.name.replace('{item}', item.name), template: book.name, about: p.about, station: p.station, feed: p.takes[item.base_material], grams, hours: grams / 1000 / p.kg_an_hour });
  }
  return out.sort(byName);
}

/** Every kit, by name: what a person puts together for everything a line of put_together.ron fits that no printer
 *  makes whole and that is not in `hasOne` (kits.rs). */
function kits(book, items, hasOne) {
  const k = book.kits;
  const grams = (id) => (/_g$/.test(id) ? 1 : Math.round(Number(items.find((i) => i.id === id).weight_kg) * 1e7) / 1e4);
  const out = [];
  for (const item of items) {
    const way = wayOf(book.made, item);
    if (way?.prints || way?.not_made || hasOne.has(item.id)) continue;
    const kit = k.kits.find((r) => fits(r, item));
    if (!kit) continue;
    const station = kit.station || k.station;
    const at = k.stations[station];
    const makes = kit.makes || 1;
    const whole = Object.entries(kit.with || {}).sort((a, b) => (a[0] < b[0] ? -1 : 1));
    const left = Math.max(0, grams(item.id) * makes - whole.reduce((sum, [id, n]) => sum + grams(id) * n, 0));
    const inputs = [];
    const outputs = [[item.id, makes]];
    for (const material of Object.keys(kit.of).sort()) {
      const feed = k.from[material];
      const g = Math.max(1, Math.ceil(left * kit.of[material] * (1 - 1e-6)));
      if (/_g$/.test(feed)) { inputs.push([feed, g]); continue; }
      const n = Math.ceil(g / grams(feed));
      inputs.push([feed, n]);
      const rest = k.rest[feed];
      const over = rest ? (n * grams(feed) - g) / grams(rest) : 0;
      if (over > 1e-9) outputs.push([rest, Math.round(over * 1000) / 1000]);
    }
    inputs.sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1));
    inputs.push(...whole);
    out.push({ id: `kit_${item.id}`, item: item.id, name: k.name.replace('{item}', item.name), template: k.name, about: at.about, category: at.category, station, skill: kit.skill || at.skill, inputs, outputs, seconds: k.seconds });
  }
  return out.sort(byName);
}

/** What the rolling mill makes for a new player, in the same shape: the forms things ask for by name, and the whole
 *  things it rolls. */
function rolled(book, items) {
  const f = book.forms;
  const made = (id, feed, n) => {
    const item = items.find((i) => i.id === id);
    const grams = takes(book, item, Number(item.weight_kg) * 1000 * n, f.lost);
    return { id: `roll_${id}`, item: id, qty: n, name: f.name.replace('{item}', item.name), template: f.name, about: f.about, station: f.station, feed, grams, hours: grams / 1000 / f.kg_an_hour };
  };
  const forms = f.materials.flatMap((m) => Object.values(m.forms).filter((form) => f.both.includes(form)).map((form) => made(form, m.beads, f.batch_g)));
  return [...forms, ...Object.entries(f.whole).map(([id, feed]) => made(id, feed, 1))].sort(byName);
}

module.exports = { printBook, wayOf, prints, rolled, kits, shapedFirst };
