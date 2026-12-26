// The website never tells a reader they are in a place they did not choose (BUG-NEW, 2026-12-25).
//
// Until then a guide's "Stop and call someone if" box said "Where you are (Silverdale, Washington): Kitsap
// Public Health District" with that office's telephone number to every reader in the world, and Laws opened on
// Silverdale's rules: both took the first place in the data for the reader's own. Now one saved place
// (web/shared/place.js, the app's src/gui/widgets/place_picker.rs) serves both pages, and until a reader
// chooses, How-to names the kind of office and how to find it, and Laws shows the rules everyone shares.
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

/** What a reader sees without opening a list: the text, less the choices of a closed drop-down. */
function seen(el) {
  if (el.nodeType === 3) return el.textContent;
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
async function laws(storage) {
  const doc = H.fakeDocument(), ids = [...fs.readFileSync(path.join(WEB, 'pages', 'laws.html'), 'utf8').matchAll(/<(\w+)[^>]* id="(laws-[\w-]+)"/g)];
  const el = {};
  for (const [, tag, id] of ids) { el[id] = doc.createElement(tag); el[id].setAttribute('id', id); doc.body.appendChild(el[id]); }
  doc.getElementById = (id) => el[id] || null;
  const window = { hosLawsLogic: web('shared', 'laws-logic.js'), hosPlace: web('shared', 'place.js'), i18n };
  const fetch = () => Promise.resolve({ ok: true, json: () => Promise.resolve(LAWS) });
  new Function('window', 'document', 'localStorage', 'i18n', 'fetch', fs.readFileSync(path.join(WEB, 'pages', 'laws-app.js'), 'utf8'))(window, doc, storage, i18n, fetch);
  await settle(); await settle();
  const where = () => all(doc.body).filter((e) => e.tagName === 'SELECT')[0];
  return { text: () => seen(doc.body), where, choose: (to) => { const s = where(); s.value = to; s.dispatch('change'); } };
}

test('Laws opens on the rules everyone shares, and the place chosen there is the one How-to reads', async () => {
  const storage = H.fakeStorage();
  const page = await laws(storage);
  const local = LAWS.rules.filter((r) => r.jurisdiction !== 'humanity').map((r) => r.title), base = LAWS.rules.filter((r) => r.jurisdiction === 'humanity').map((r) => r.title);
  assert.deepEqual(local.filter((title) => page.text().includes(title)), [], 'no country, state or town of theirs before they choose');
  for (const title of base) assert.ok(page.text().includes(title), 'the rules everyone shares: ' + title);
  assert.equal(page.where().value, '', 'and the list stands at Not chosen');
  page.choose('silverdale');
  assert.ok(local.every((title) => page.text().includes(title)), 'then every rule of the place chosen');
  assert.ok(seen((await howTo('boil_water_safe', storage)).box()).includes('Kitsap Public Health District'), 'one place for both pages');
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

// BUG-NEW-2: a new character's home was "Silverdale, WA" for everybody, with a point on the map in the app.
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
