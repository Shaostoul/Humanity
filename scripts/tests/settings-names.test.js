'use strict';
// The words of the app, its help and its how-tos send people to a part of Settings by a name that page shows.
//
// WHY (2027-01-02, GitHub #303): Settings opened on pictures, and the help still told of a list down the side;
// 18 words said "Settings > Gameplay", while the picture is called "The game". Nobody could find it by that name.
// A name counts when it stands on a picture, or in the row at the top of a part that holds several sections
// (data/gui/settings_groups.json; the app: section_name in src/gui/pages/settings.rs, the website: each section's h1).
// Seen red 2027-01-02 with the words, the help and the how-tos as they were before.
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const ROOT = path.join(__dirname, '..', '..');
const read = f => fs.readFileSync(path.join(ROOT, f), 'utf8');
const en = JSON.parse(read('data/i18n/en.json'));
const word = key => key.split('.').reduce((o, k) => o && o[k], en);

function shownNames() {
  const rust = read('src/gui/pages/settings.rs');
  const page = read('web/pages/settings.html');
  const inApp = id => (rust.match(new RegExp(`SettingsCategory::${id} => t\\("([^"]+)"\\)`, 'i')) || [])[1];
  const onWeb = id => (page.match(new RegExp(`id="sec-${id}">[\\s\\S]*?<h1[^>]*data-i18n="([^"]+)"`)) || [])[1];
  const names = new Set();
  for (const g of JSON.parse(read('data/gui/settings_groups.json')).groups) {
    names.add(word(g.name));
    for (const [ids, name] of [[g.app, inApp], [g.web, onWeb]]) {
      if (ids.length < 2) continue;
      for (const id of ids) {
        assert.ok(word(name(id) || ''), `no name found for the section ${id}`);
        names.add(word(name(id)));
      }
    }
  }
  return names;
}

function texts(value, where, out) {
  if (typeof value === 'string') out.push([where, value]);
  else if (value && typeof value === 'object') for (const k in value) if (k !== 'note') texts(value[k], `${where}.${k}`, out);
  return out;
}

test('every "Settings > …" the app, its help and its how-tos say is a name Settings shows', () => {
  const names = [...shownNames()];
  const all = texts({ ...en, page_titles: null }, 'en.json', []); // a page's title reads "Settings, HumanityOS"
  texts(JSON.parse(read('data/help/topics.json')).topics, 'help', all);
  const dir = 'data/how_to/humanityos';
  for (const f of fs.readdirSync(path.join(ROOT, dir))) texts(JSON.parse(read(`${dir}/${f}`)), f, all);
  const unknown = [];
  let seen = 0;
  for (const [where, text] of all) {
    for (const m of text.matchAll(/(Server |System )?Settings(?: > |, )([A-Z][^.]*)/g)) {
      if (m[1]) continue;
      seen += 1;
      if (!names.some(n => m[2].startsWith(n))) unknown.push(`${where}: Settings > ${m[2].slice(0, 30)}`);
    }
  }
  assert.ok(seen > 60, `only ${seen} found: does this still read the right files?`);
  assert.deepStrictEqual(unknown, []);
});
