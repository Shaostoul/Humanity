'use strict';
// The picture each thing has on its tiles, for the website's example (scripts/gen-game-example.js): the desktop's rule
// (src/gui/item_pictures.rs) over the same two files, data/inventory/item_pictures.json, whose _comment says the rule, and
// data/garden/plant_icons.json. src/gui/item_pictures_tests.rs asks the desktop for every thing of the example and holds
// the two to the same answers.
const fs = require('fs');
const path = require('path');
const { keyOf } = require('../../web/shared/emoji.js');

const ROOT = path.join(__dirname, '..', '..');
const json = (...p) => JSON.parse(fs.readFileSync(path.join(ROOT, ...p), 'utf8'));

/** An id without the number or the `_g` at its end. A name is read the same way, up to its first bracket, comma, plus, slash
 *  or times sign, in small letters, with _ for what is neither a letter nor a number. */
function bare(id) {
  const words = id.split(/[(,+/×]/)[0].toLowerCase().split(/[^\p{L}\p{N}]+/u).filter(Boolean);
  if (words.length > 1 && /^(g|\d+)$/.test(words[words.length - 1])) words.pop();
  return words.join('_');
}

/** What `table` has for the last words of `id`, the longest first, then for it without its last word, and so on. */
function named(table, id) {
  const w = id.split('_');
  for (let end = w.length; end > 0; end--) {
    for (let from = 0; from < end; from++) {
      const word = w.slice(from, end).join('_');
      if (Object.hasOwn(table, word)) return table[word];
    }
  }
  return null;
}

/** The pictures, with `of(id, { category, subcategory } or null)`: { pic, mark } as the emoji pack's file names, or {}. */
function pictures() {
  const book = json('data', 'inventory', 'item_pictures.json');
  const plants = json('data', 'garden', 'plant_icons.json').plants;
  const set = json('assets', 'emoji', 'index.json').sets[0];
  const files = new Map(set.names.split(' ').map((n) => [n.split('-').filter((p) => p !== 'FE0F').join('-'), n]));
  const words = {};
  for (const [picture, list] of Object.entries(book.words)) for (const w of list.split(/\s+/)) words[w] = picture;
  const file = (emoji) => {
    const name = files.get(keyOf(emoji));
    if (!name) throw new Error(`${emoji} (${keyOf(emoji)}) is not in the emoji pack (assets/emoji/index.json)`);
    return `${set.dir}/${name}`;
  };
  return {
    file,
    book,
    words,
    plants,
    of(id, def) {
      const b = bare(id);
      const whole = def ? `${def.category}/${def.subcategory}` : '';
      const grown = def && (book.plants.includes(whole) || book.plants.includes(def.category));
      const picture = words[b] || (grown && named(plants, b)) || named(words, b) || (def && (book.kinds[whole] || book.kinds[def.category]));
      if (!picture) return {};
      const mark = book.marks[whole];
      return mark && mark !== picture ? { pic: file(picture), mark: file(mark) } : { pic: file(picture) };
    },
  };
}

module.exports = { pictures, bare, named };
