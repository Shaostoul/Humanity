// The website never tells a reader they are in a place they did not choose (BUG-869, 2026-12-25).
//
// Until then a guide's "Stop and call someone if" box said "Where you are (Silverdale, Washington): Kitsap
// Public Health District" with that office's telephone number to every reader in the world, and Laws opened on
// Silverdale's rules: both took the first place in the data for the reader's own. Now one saved place
// (web/shared/place.js, the app's src/gui/widgets/place_picker.rs) serves both pages, and until a reader
// chooses, How-to names the kind of office and how to find it, and Laws opens on Earth: what no country may
// do, what almost every country has signed and what the world has declared, the countries closed below them
// (operator, 2026-12-25: "I guess we should default to Earth laws?").
//
// Seen red 2026-12-25 on the website before it (HOS_WEB_DIR and its own index.json): every test here.
//
// Run: node --test scripts/tests/chosen-place-web.test.js

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const H = require('./files-web-harness.js');
const ROOT = H.ROOT;
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const web = (...p) => (fs.existsSync(path.join(WEB, ...p)) ? require(path.join(WEB, ...p)) : null);
const data = (rel) => JSON.parse(fs.readFileSync(path.join(ROOT, 'data', rel), 'utf8'));
const LAWS = data('laws/laws.json');
const LOCALES = fs.readdirSync(path.join(ROOT, 'data', 'locales')).map((d) => data('locales/' + d + '/locale.json'));
const EN = data('i18n/en.json');
const t = (key, vars) => Object.entries(vars || {}).reduce((s, [k, v]) => s.split('{{' + k + '}}').join(v), key.split('.').reduce((o, k) => o[k], EN));
const i18n = { t, hint: () => {}, madeBy: () => null, texts: (_, j) => Promise.resolve(j) };
const settle = () => new Promise((r) => setTimeout(r, 0));

/** What a reader sees without opening anything: the text, less the choices of a closed drop-down and
    what a closed folder holds. */
function seen(el) {
  if (el.nodeType === 3) return el.textContent;
  if (el.tagName === 'DETAILS' && !el.open) return el.childNodes.length ? seen(el.childNodes[0]) : ''; // one of laws.html's own stands here without its words
  return el.tagName === 'SELECT' ? '' : el.childNodes.map(seen).join(' ');
}
const all = (el) => el.children.flatMap((c) => [c, ...all(c)]);
/** Every place below the one everybody shares, and every office of every place: nobody's until chosen. */
const NAMED = LAWS.jurisdictions.filter((j) => j.parent).map((j) => j.name).filter((n) => n !== 'Earth');
const OFFICES = LOCALES.flatMap((l) => Object.values(l.authorities)).flatMap((a) => [a.name, a.url, ...((a.note || '').match(/\d{3}-\d{3}-\d{4}/g) || [])]);

async function howTo(id, storage) {
  const doc = H.fakeDocument(), root = doc.createElement('main');
  doc.body.appendChild(root);
  const page = web('pages', 'how-to-app.js').createHowToPage({
    document: doc, root, storage, i18n, runs: { load: () => Promise.resolve([]), save: () => Promise.resolve() },
    fetch: (url) => Promise.resolve({ ok: true, status: 200, json: () => Promise.resolve(data(url.replace('/data/', ''))) }),
    now: () => 1_798_200_000_000, location: { hash: '#' + id }, history: null, setInterval: null, win: null,
    logic: web('shared', 'how-to-logic.js'), pw: web('shared', 'plain-words.js'), fd: web('shared', 'front-door.js'), place: web('shared', 'place.js'),
  });
  await page.start();
  await settle();
  const box = () => all(root).find((e) => /howto-stop/.test(e.className));
  return { root, box, choose: (to) => { const s = all(box()).find((e) => e.tagName === 'SELECT'); s.value = to; s.dispatch('change'); } };
}

const calling = data('how_to/index.json').how_tos.map((e) => e.id).filter((id) => {
  const e = data('how_to/index.json').how_tos.find((x) => x.id === id);
  return (data('how_to/' + e.file).stop_and_call || []).some((c) => /^role:/.test(c.who || ''));
});

test('a reader who chose no place sees no town, no office and no telephone number, and how to find their own', async () => {
  assert.ok(calling.includes('boil_water_safe'), 'the guide it was seen on still names an office: ' + calling);
  const roles = data('how_to/words.json').roles;
  for (const id of calling) {
    const { box } = await howTo(id, H.fakeStorage());
    const text = seen(box());
    for (const words of [...NAMED, ...OFFICES]) assert.ok(!text.includes(words), `${id}: "${words}" shown to somebody who never chose it: ${text}`);
    assert.ok(text.includes(roles['local-health-jurisdiction'].name) && text.includes(roles['local-health-jurisdiction'].find), 'the office in plain words, and how to find it: ' + text);
  }
});

test('somebody who chose Silverdale, or its county, sees the Kitsap office; the state and the country have none of their own', async () => {
  for (const [place, name] of [['silverdale', 'Silverdale'], ['kitsap', 'Kitsap County']]) {
    const storage = H.fakeStorage();
    const page = await howTo('boil_water_safe', storage);
    page.choose(place);
    const text = seen(page.box());
    assert.ok(text.includes(`Where you are (${name}): Kitsap Public Health District`) && text.includes('360-728-2235'), `${place}: ${text}`);
    const again = seen((await howTo('boil_water_safe', storage)).box());
    assert.ok(again.includes('Kitsap Public Health District'), 'kept for the next visit: ' + again);
    page.choose('');
    assert.ok(!seen(page.box()).includes('Kitsap'), 'and taken back');
    assert.ok(!seen((await howTo('boil_water_safe', storage)).box()).includes('Kitsap'), 'for the next visit too');
  }
  for (const place of ['wa', 'usa', 'earth']) {
    const page = await howTo('boil_water_safe', H.fakeStorage());
    page.choose(place);
    assert.ok(!seen(page.box()).includes('Kitsap'), place + ' is not Kitsap County');
  }
});

/** Laws as the browser runs it: laws-app.js over the ids of laws.html, on the stand-in document. */
async function laws(storage, file = LAWS) {
  const doc = H.fakeDocument(), ids = [...fs.readFileSync(path.join(WEB, 'pages', 'laws.html'), 'utf8').matchAll(/<(\w+)[^>]* id="(laws-[\w-]+)"/g)];
  const el = {};
  for (const [, tag, id] of ids) { el[id] = doc.createElement(tag); el[id].setAttribute('id', id); doc.body.appendChild(el[id]); }
  doc.getElementById = (id) => el[id] || null;
  const window = { hosLawsLogic: web('shared', 'laws-logic.js'), hosPlace: web('shared', 'place.js'), i18n };
  const fetch = () => Promise.resolve({ ok: true, json: () => Promise.resolve(file) });
  new Function('window', 'document', 'localStorage', 'i18n', 'fetch', fs.readFileSync(path.join(WEB, 'pages', 'laws-app.js'), 'utf8'))(window, doc, storage, i18n, fetch);
  await settle(); await settle();
  const where = () => all(doc.body).filter((e) => e.tagName === 'SELECT')[0];
  return { text: () => seen(doc.body), all: () => all(doc.body), where, choose: (to) => { const s = where(); s.value = to; s.dispatch('change'); } };
}

const LAWS_OF = (id) => LAWS.rules.filter((r) => r.jurisdiction === id).map((r) => r.title);
const EARTH = LAWS.jurisdictions.find((j) => j.id === 'earth');
const inOrder = (text, words) => words.reduce((at, w) => { const next = text.indexOf(w, at + 1); assert.ok(next > at, '"' + w + '" on the page, after what comes before it'); return next; }, -1);

// Seen red 2026-12-25 on the page before it (HOS_WEB_DIR), which showed our own base set and no law at all.
test('Laws opens on Earth and its three folders, and the place chosen there is the one How-to reads', async () => {
  const storage = H.fakeStorage();
  const page = await laws(storage);
  assert.ok(EARTH.about && EARTH.folders.length === 3, 'the data has Earth say what it is, and three folders');
  inOrder(page.text(), [t('laws.place_none'), t('laws.real_title'), 'Earth (Planet)', EARTH.about, ...EARTH.folders.flatMap((f) => [f.name, f.about]), 'United States (Country)']);
  for (const title of LAWS_OF('earth')) assert.ok(page.text().includes(title), "one of Earth's own: " + title);
  const local = ['usa', 'wa', 'kitsap'].flatMap(LAWS_OF);
  assert.deepEqual(local.filter((title) => page.text().includes(title)), [], 'no country, state or town is theirs before they choose');
  assert.equal(page.where().value, '', 'and the list stands at Not chosen');
  page.choose('silverdale');
  for (const place of ['United States (Country)', 'Washington (State)', 'Kitsap County (County)', 'Silverdale (Town)']) assert.ok(page.text().includes(place), 'then every level down to the place chosen: ' + place);
  for (const title of LAWS_OF('kitsap')) assert.ok(page.text().includes(title), 'the nearest place with laws is laid out: ' + title);
  assert.ok(page.text().includes(t('laws.level_empty')), 'a town with no law of its own written down says so');
  assert.ok(seen((await howTo('boil_water_safe', storage)).box()).includes('Kitsap Public Health District'), 'one place for both pages');
});

// Seen red 2026-12-25 on the page before it, which had one list for both.
test('where we want to go stands apart from where we are, under a heading that says it is no law', async () => {
  const page = await laws(H.fakeStorage());
  const part = (cls) => page.all().find((e) => e.className.split(' ').includes(cls));
  const real = part('laws-real'), base = part('laws-base');
  assert.ok(real && base, 'two parts');
  assert.ok(seen(base).startsWith(t('laws.base_title')) && seen(base).includes(t('laws.base_about')), seen(base).slice(0, 200));
  for (const title of LAWS_OF('humanity')) assert.ok(seen(base).includes(title) && !seen(real).includes(title), title);
  assert.ok(seen(real).startsWith(t('laws.real_title')) && !seen(base).includes('Earth (Planet)'));
});

test('every rule is in one folder, and a country added to the file is a folder in Earth without any code', async () => {
  const page = await laws(H.fakeStorage());
  page.all().filter((e) => e.tagName === 'DETAILS').forEach((e) => { e.open = true; });
  const rows = page.all().filter((e) => e.className === 'law-title').map((e) => e.textContent);
  assert.deepEqual(rows.slice().sort(), LAWS.rules.map((r) => r.title).sort(), 'every rule once');
  const count = LAWS.rules.filter((r) => r.jurisdiction !== 'humanity').length;
  assert.ok(page.text().includes(t('laws.place_count', { name: 'Earth', level: 'Planet', count })), 'Earth counts everything inside it');

  const more = { ...LAWS, jurisdictions: [...LAWS.jurisdictions, { id: 'albania', name: 'Albania', level: 'Country', parent: 'earth' }], rules: [...LAWS.rules, { id: 'x', jurisdiction: 'albania', kind: 'real', category: 'Rights', title: 'A law of Albania', summary: 's' }] };
  const wider = await laws(H.fakeStorage(), more);
  inOrder(wider.text(), ['Earth (Planet)', 'Albania (Country): 1', 'United States (Country)']);
  wider.choose('albania');
  assert.ok(wider.text().includes('A law of Albania'));
});

test('a kept place that has left the list counts as none chosen', async () => {
  const storage = H.fakeStorage();
  storage.setItem('humanity_place', 'atlantis');
  assert.ok(!seen((await howTo('boil_water_safe', storage)).box()).includes('atlantis'));
  assert.equal((await laws(storage)).where().value, '');
});

const EXAMPLE = data('game_example.json');
/** Your home's storage section as the website draws it from data/game_example.json. */
async function homeStorage(storage) {
  const doc = H.fakeDocument(), asked = [];
  const fetch = (url) => { asked.push(url); return Promise.resolve({ ok: true, json: () => Promise.resolve(data(url.replace('/data/', ''))) }); };
  const window = { i18n, hosPlace: web('shared', 'place.js'), localStorage: storage };
  const src = fs.readFileSync(path.join(WEB, 'shared', 'game-example.js'), 'utf8');
  const G = new Function('window', 'document', 'i18n', 'fetch', 'Amount', src + '\nreturn GameExample;')(window, doc, i18n, fetch, web('shared', 'amount.js'));
  const section = G.build('storage', await G.load());
  const home = all(section).find((e) => e.className === 'game-place').children[0];
  assert.ok(seen(home).startsWith(EXAMPLE.storage.label), 'test setup: the home itself, not its section');
  return { home: seen(home), asked };
}

// BUG-870: a new character's home was "Silverdale, WA" for everybody, with a point on the map in the app.
test('the example home names the place the reader chose, and none until they choose one', async () => {
  const storage = H.fakeStorage();
  const before = await homeStorage(storage);
  assert.deepEqual(LAWS.jurisdictions.filter((j) => before.home.includes(j.name)).map((j) => j.name), [], 'no place before they choose: ' + before.home);
  assert.equal(before.asked.length, 1, 'and the list of places is not fetched for them');
  const silverdale = LAWS.jurisdictions.find((j) => j.id === 'silverdale');
  storage.setItem('humanity_place', silverdale.id);
  assert.ok((await homeStorage(storage)).home.includes(silverdale.name), 'then the place they chose');
});

test('nothing a new home is filled from names a real town or a point on the map', () => {
  const towns = LAWS.jurisdictions.filter((j) => j.parent).map((j) => j.name).filter((n) => n !== 'Earth');
  for (const file of ['places/seed.json', 'game_example.json']) {
    const walk = (n, at) => {
      if (Array.isArray(n)) return n.forEach((c, i) => walk(c, at + '/' + i));
      if (!n || typeof n !== 'object') return;
      assert.ok(!('coordinate' in n), file + at + ' carries a map point');
      assert.ok(!towns.some((town) => String(n.location || '').includes(town)), file + at + ' stands in ' + n.location);
      Object.entries(n).forEach(([k, c]) => walk(c, at + '/' + k));
    };
    walk(data(file), '');
  }
});
