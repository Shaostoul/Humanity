// What makes a translation cheaper without making it worse (docs/design/words-i18n.md, section 11;
// scripts/lib/translation-help.js, scripts/i18n-translate.js, scripts/i18n-add.js, 2026-12-25).
//
// Run: node --test scripts/tests/translation-help.test.js
//
// What it proves:
//  1. The starter set names only words that exist, keeps within its budget, and its smallest part is
//     a small one. RED SEEN: with a key that is gone, and with the whole of `settings` added.
//  2. A line whose English is translated elsewhere is offered that translation, and the answer "="
//     takes it; "=" where nothing is offered is refused, never merged as an equals sign.
//  3. The script sees a changed number, a line left in English, a long button, and each word the
//     Spanish list says to avoid or to expect. Every rule of that list is shown a line that breaks it.
//  4. A name in a table is shown with its kind ("Vest", clothing), also where a cell holds a comma, and
//     a name two rows share with both.
//  5. English that says the same in other words keeps its translations; one that lost a placeholder
//     goes stale, one that was stale stays stale, and a line about danger is refused.
'use strict';

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const ROOT = path.join(__dirname, '..', '..');
const H = require(path.join(ROOT, 'scripts', 'lib', 'translation-help.js'));
const T = require(path.join(ROOT, 'scripts', 'i18n-translate.js'));
const { fingerprint } = require(path.join(ROOT, 'web', 'shared', 'i18n.js'));
const notes = (name) => JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'translating', name), 'utf8'));

/** The most words a new language may have to begin with, and the most a village needs. */
const STARTER_WORDS = 90000;
const SMALLEST_WORDS = 20000;

test('the starter set names words that exist and stays small', () => {
  const set = notes('starter.json');
  const all = T.flatten(JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8')));
  const short = [...all.keys()];
  const long = T.textsEnglish('all').en;
  for (const [k, v] of long) all.set(k, v);
  const lost = [];
  for (const p of set.parts) {
    for (const k of [...p.keys, ...p.not]) if (!k.includes('#') && !k.includes('/') && !short.some((x) => H.within(x, [k]))) lost.push(p.name + ': ' + k);
    for (const k of p.texts) if (![...long.keys()].some((x) => H.within(x, [k]))) lost.push(p.name + ': ' + k);
  }
  assert.deepEqual(lost, [], 'starter.json names words English does not have');
  const of = H.starterOf(all.keys(), set);
  const count = (name) => [...of].filter(([, n]) => !name || n === name).reduce((a, [k]) => a + all.get(k).split(/\s+/).filter(Boolean).length, 0);
  assert.ok(count() < STARTER_WORDS, 'the starter set has ' + count() + ' words: every language pays for each');
  const smallest = set.parts.filter((p) => p.smallest);
  assert.equal(smallest.length, 1);
  assert.ok(count(smallest[0].name) > 5000 && count(smallest[0].name) < SMALLEST_WORDS, 'the smallest part has ' + count(smallest[0].name) + ' words');
  for (const p of set.parts) assert.ok(count(p.name) > 0, p.name + ' holds nothing');
});

test('a repeat is offered, and "=" takes it', () => {
  const again = H.repeatsOf([['a.save', 'Save', 'Guardar'], ['b.save', 'Save', 'Guardar'], ['c.keep', 'Save', 'Ahorrar'],
    ['d.two', 'It is kept on this computer only. Nobody else sees it.', 'Se guarda solo en esta computadora. Nadie más lo ve.']]);
  assert.deepEqual(again.line('Save').map((t) => t.text), ['Guardar', 'Ahorrar'], 'each way it was said, once');
  assert.deepEqual(again.sentencesIn('Pick a file. It is kept on this computer only.'), [['It is kept on this computer only.', 'Se guarda solo en esta computadora.']]);
  const batch = [{ key: 'x.one', en: 'Save', offer: 'Guardar' }, { key: 'x.two', en: 'Close' }, { key: 'x.three', en: 'Close', like: 2 }, { key: 'x.four', en: 'Open' }];
  const lang = { words: new Map(), made: new Map() };
  const res = T.mergeAnswers(lang, batch, new Map([[1, '='], [2, 'Cerrar'], [3, '='], [4, '=']]));
  assert.deepEqual([...lang.words], [['x.one', 'Guardar'], ['x.two', 'Cerrar'], ['x.three', 'Cerrar']]);
  assert.equal(res.refused.length, 1);
  assert.equal(res.refused[0].key, 'x.four');
});

test('a script sees what is odd about an answer', () => {
  const none = (en, es, kind) => assert.deepEqual(H.doubtsOf(en, es, {}, kind), [], es);
  const odd = (en, es, want, kind) => assert.match(H.doubtsOf(en, es, {}, kind).join('; '), want, es);
  none('Hold for 15 minutes', 'Mantén 15 minutos');
  none('About 1,500 people and 24,000 files', 'Unas 1500 personas y 24 000 archivos');
  none('{{n}} of 3', '3 en total: {{n}}');
  odd('Hold for 15 minutes', 'Mantén 50 minutos', /numbers/);
  odd('Hold for 0.5 minutes', 'Mantén 5 minutos', /numbers/);
  odd('Hold for 15 minutes', 'Mantén unos minutos', /numbers/);
  odd('Nobody sees this file', 'Nobody sees this file', /still the English/);
  none('HumanityOS', 'HumanityOS');
  odd('Go Live', 'Comenzar la transmisión en vivo ahora', /long for a button/, 'button');
  none('Go Live', 'Comenzar la transmisión en vivo ahora', 'hint');
});

test('every check of the Spanish list finds a line that breaks it, and passes one that does not', () => {
  const checks = notes('es-terms.json').checks;
  const broken = [
    [/coger is rude/, 'Take the tomato', 'Coge el tomate', 'Toma el tomate'],
    [/reader is tú/, 'Your home', 'Usted tiene una casa', 'Tu casa'],
    [/fits everybody/, 'All friends', 'Amig@s', 'Tus amistades'],
    [/fits everybody/, 'You are ready', 'Estás listo(a)', 'Todo listo'],
    [/Spain only/, 'On your computer', 'En tu ordenador', 'En tu computadora'],
    [/recovery phrase/, 'Recovery phrase', 'Frase semilla', 'Frase de recuperación'],
    [/key is llave/, 'Private key', 'Clave privada', 'Llave privada'],
    [/no comma inside/, '1,500 people', '1,500 personas', '1500 personas'],
    [/fits only a man/, 'You are connected as {{n}}', 'Estás conectado como {{n}}', 'Iniciaste sesión como {{n}}'],
    [/says no, never/, 'Never eat this', 'Come esto', 'Nunca comas esto'],
    [/soda cáustica/, 'Lye burns', 'La lejía quema', 'La soda cáustica quema'],
    [/cloro para ropa/, 'A drop of bleach', 'Una gota de lejía', 'Una gota de cloro para ropa'],
    [/opens with ¿/, 'Delete it?', 'Eliminarlo?', '¿Eliminarlo?'],
  ];
  const seen = new Set();
  for (const [why, en, bad, good] of broken) {
    const found = H.doubtsOf(en, bad, checks);
    assert.match(found.join('; '), why, bad);
    for (const f of found) seen.add(f);
    assert.deepEqual(H.doubtsOf(en, good, checks), [], good);
  }
  const all = [...checks.avoid, ...checks.expect].map((c) => c.why);
  assert.deepEqual(all.filter((w) => !seen.has(w)), [], 'these checks were never shown a line that breaks them');
});

test('the one page a translator reads holds the words of its batch and no others', () => {
  const page = H.sheet({
    language: 'Español', notes: { rules: ['Short.'], terms: { relay: { es: 'retransmisor' }, garden: { es: 'jardín', note: 'food: huerto' } } },
    lines: ['Runs on a [[relay]].'], groups: ['chat'], pairs: [['chat.a', 'Save', 'Guardar'], ['zoo.b', 'Closes the menu.', 'Cierra el menú.']], careful: true,
  });
  assert.match(page, /relay = retransmisor/);
  assert.doesNotMatch(page, /jardín/);
  assert.match(page, /Save\n {2}Guardar/);
  assert.match(page, /leave a line unanswered rather than guess/);
});

/** A folder of language files of its own, for the command line. */
function folder(en, es) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'hos-same-meaning-'));
  fs.mkdirSync(path.join(dir, 'translating'));
  fs.writeFileSync(path.join(dir, 'translating', 'careful.json'), JSON.stringify({ keys: ['wounds'], words: ['poison'] }));
  fs.writeFileSync(path.join(dir, 'en.json'), JSON.stringify(en, null, 2) + '\n');
  fs.writeFileSync(path.join(dir, 'es.json'), JSON.stringify(es, null, 2) + '\n');
  return dir;
}

test('English that says the same in other words keeps its translations', () => {
  const was = { a: { hint: 'This closes the menu for you.', n: 'You have {{n}} of them left.', old: 'Now.' }, wounds: { press: 'Press hard on it.' } };
  const es = { meta: { code: 'es', language: 'Español' }, a: { hint: 'Cierra el menú.', n: 'Quedan {{n}}.', old: 'Ya.' }, wounds: { press: 'Presiona fuerte.' },
    made_from: { a: { hint: fingerprint(was.a.hint), n: fingerprint(was.a.n), old: fingerprint('Something else') }, wounds: { press: fingerprint(was.wounds.press) } } };
  const dir = folder(was, es);
  const add = (json, ...flags) => spawnSync(process.execPath, [path.join(ROOT, 'scripts', 'i18n-add.js'), '--json', JSON.stringify(json), ...flags],
    { encoding: 'utf8', env: { ...process.env, HOS_I18N_DIR: dir } });
  const made = () => JSON.parse(fs.readFileSync(path.join(dir, 'es.json'), 'utf8')).made_from;
  try {
    const r = add({ a: { hint: 'Closes the menu.', n: 'Some left.', old: 'Right now.' } }, '--replace', '--same-meaning');
    assert.equal(r.status, 0, r.stderr);
    assert.match(r.stdout, /1 translation\(s\) kept/);
    assert.match(r.stdout, /to translate again: es a\.n/);
    assert.equal(made().a.hint, fingerprint('Closes the menu.'), 'the translation says it was made from the new words');
    assert.equal(made().a.n, fingerprint(was.a.n), 'a line that lost its placeholder is translated again');
    assert.equal(made().a.old, fingerprint('Something else'), 'a line that was outdated stays so');

    const danger = add({ wounds: { press: 'Press on it.' } }, '--replace', '--same-meaning');
    assert.equal(danger.status, 1);
    assert.match(danger.stderr, /translated again/);
    assert.equal(JSON.parse(fs.readFileSync(path.join(dir, 'en.json'), 'utf8')).wounds.press, 'Press hard on it.', 'and nothing was written');

    const plain = add({ a: { hint: 'Shuts the menu.' } }, '--replace');
    assert.equal(plain.status, 0);
    assert.equal(made().a.hint, fingerprint('Closes the menu.'), 'without the flag a change makes it outdated, as before');
    assert.equal(add({ a: { hint: 'x' } }, '--same-meaning').status, 2);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('a name in a table says what kind of thing it is', () => {
  const { kindsOf } = require('../lib/data-tables.js');
  const kinds = kindsOf('items.csv', '# notes\nid,name,category,subcategory,description\nvest_0,Vest,clothing,top,"Warm, light"\nnut_0,Nut,food,,Eat it\nnut_1,Nut,hardware,small_part,For a bolt\n');
  assert.deepStrictEqual([...kinds], [['name/Vest', 'clothing, top'], ['name/Nut', 'food; hardware, small part']]);
});
