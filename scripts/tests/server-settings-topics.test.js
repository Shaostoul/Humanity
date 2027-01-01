// data/gui/server_settings.json, what Server settings is made of (src/gui/pages/server_settings/topics.rs):
// every topic has its icon and its words, and every setting it names is a word the app
// has. That its parts and the page's code are the same ones is the Rust test's (topics_tests.rs).
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const read = (f) => JSON.parse(fs.readFileSync(path.join(ROOT, f), 'utf8'));
const word = (words, key) => key.split('.').reduce((o, k) => o && o[k], words);

const file = read('data/gui/server_settings.json');
const topics = file.headings.flatMap((h) => h.topics);
// English only since 2027-01-01: a new topic's translation comes later, from whoever translates (docs/ai/translating.md), and
// until then the English stands there.
const languages = { en: read('data/i18n/en.json') };

const lines = file.security.flatMap((h) => h.lines);

// Seen red 2026-12-25 with a line of Security whose icon has no file.
test('every topic, every job and every line of Security has an icon of its own file', () => {
  const missing = topics.concat(file.jobs, lines).filter((t) => !fs.existsSync(path.join(ROOT, 'data', 'gui', 'icons', `${t.icon}.svg`)));
  assert.deepStrictEqual(missing.map((t) => `${t.id}: ${t.icon}`), []);
});

// Seen red 2026-12-25 with the button of one of Security's lines without its Spanish.
test('every heading and topic has its words', () => {
  const missing = [];
  for (const [code, words] of Object.entries(languages)) {
    const wanted = file.headings.filter((h) => h.id).map((h) => `headings.${h.id}`).concat(topics.flatMap((t) => ['name', 'about', 'called'].map((w) => `${t.id}.${w}`)));
    for (const key of wanted) {
      if (typeof word(words, `server_settings.topics.${key}`) !== 'string') missing.push(`${code} ${key}`);
    }
    // What is folded away for experts says when somebody needs it.
    for (const t of topics.filter((t) => t.parts.some((p) => p.experts))) {
      if (typeof word(words, `server_settings.topics.${t.id}.experts`) !== 'string') missing.push(`${code} ${t.id}.experts`);
    }
    // Security's halves, its lines, and each button.
    const security = file.security.flatMap((h) => [`halves.${h.id}.name`, `halves.${h.id}.about`]).concat(lines.flatMap((l) => [`${l.id}.name`].concat(l.topic ? [`${l.id}.go`] : [])));
    for (const key of security) {
      if (typeof word(words, `server_settings.security.${key}`) !== 'string') missing.push(`${code} security.${key}`);
    }
    for (const key of file.jobs.flatMap((j) => [`${j.id}.name`, `${j.id}.more`])) {
      if (typeof word(words, `server_settings.overview.jobs.${key}`) !== 'string') missing.push(`${code} jobs ${key}`);
    }
  }
  assert.deepStrictEqual(missing, []);
});

// Seen red 2026-12-25 on a broken copy of the data file.
test('what only an expert needs stands last in its topic, and never alone', () => {
  const wrong = topics.filter((t) => {
    const experts = t.parts.map((p) => !!p.experts);
    return experts.some((e, i) => e && experts.slice(i).includes(false)) || experts.every(Boolean);
  });
  assert.deepStrictEqual(wrong.map((t) => t.id), []);
});

// Seen red 2026-12-25 with the word "flood" in one of Security's sentences.
test('no two topics of one language have one name, and none is about a machine', () => {
  for (const [code, words] of Object.entries(languages)) {
    const names = topics.map((t) => word(words, `server_settings.topics.${t.id}.name`));
    assert.strictEqual(new Set(names).size, names.length, `${code}: ${names.join(', ')}`);
  }
  // The operator: "Just gotta make it tech illiterate friendly is the main thing." The technical word is
  // among the other words the search knows, not in the name or the sentence.
  const technical = /\b(flood\w*|ddos|federation|federat\w+|relay|peer\w*|retention|daemon|registry|lockdown|latency|bandwidth|webhook)\b/i;
  const sentences = (o) => (typeof o === 'string' ? [o] : Object.values(o).flatMap(sentences));
  const found = topics.flatMap((t) => ['name', 'about'].map((w) => word(languages.en, `server_settings.topics.${t.id}.${w}`)))
    .concat(sentences(languages.en.server_settings.overview), sentences(languages.en.server_settings.security)).filter((s) => technical.test(s));
  assert.deepStrictEqual(found, []);
});

// Seen red 2026-12-25 on a broken copy of the data file.
test('every setting the search knows is a word the app has', () => {
  const missing = topics.flatMap((t) => t.parts.flatMap((p) => [...(p.settings || []), ...(p.for_admins || [])])).filter((k) => typeof word(languages.en, k) !== 'string');
  assert.deepStrictEqual(missing, []);
});
