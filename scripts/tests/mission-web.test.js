// The Mission page and the Humanity page on the website (2026-12-17), each the mirror of its desktop
// twin: /mission of src/gui/pages/mission.rs, /humanity of src/gui/pages/humanity.rs.
//
// Run: node --test scripts/tests/mission-web.test.js
//
// What it proves:
//  1. mission.html shows the desktop page's words, by key, in the desktop page's order: the
//     `mission.*` keys of mission.rs's `body` (hints aside) are the `data-i18n` keys of mission.html
//     in the same sequence. A word added to one app and not the other, or moved, fails here.
//  2. Its links open what the desktop's buttons open: the essay and the Accord in the Library, the
//     Start here pages; the words load before the page's own script.
//  3. mission-app.js draws this server's GET /api/civilization as the desktop does: the same eight
//     tiles in the same order, the same activity lines, a channel's name as text; Refresh asks again;
//     a server that does not answer is said so.
//  4. humanity-app.js draws one card per row of data/humanity/cards.json, each opening its `web`
//     address with its words and hint by key, and never an address off this site.
//
// SEEN RED (2026-12-17), each break made in a copy (HOS_WEB_DIR) with the rest passing: mission.html
// with its Early days card moved below Our mission failed 1 ("the same keys in the same order");
// mission-app.js with its Projects and Online now tiles swapped failed 3; humanity-app.js without
// its same-site check failed 4 ("never an address off this site").
const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const H = require('./files-web-harness.js');
const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const MISSION = require(path.join(WEB, 'pages', 'mission-app.js'));
const HUMANITY = require(path.join(WEB, 'pages', 'humanity-app.js'));

const json = (rel) => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const EN = json('data/i18n/en.json');
const HTML = fs.readFileSync(path.join(WEB, 'pages', 'mission.html'), 'utf8');
const RS = fs.readFileSync(path.join(ROOT, 'src', 'gui', 'pages', 'mission.rs'), 'utf8');

/** en.json's words by key, {{placeholders}} filled, [[term]] marks shown as their words. */
function t(key, vars) {
  let v = key.split('.').reduce((o, k) => (o && typeof o === 'object' ? o[k] : undefined), EN);
  if (typeof v !== 'string') return key;
  v = v.replace(/\[\[([^\]|]+)(?:\|[^\]]+)?\]\]/g, '$1');
  return v.replace(/\{\{(\w+)\}\}/g, (_m, k) => (vars && vars[k] != null ? String(vars[k]) : ''));
}

/** The answer a server gives, every number different. */
const ANSWER = {
  population: { total_members: 1234, online_now: 17, new_this_week: 3 },
  infrastructure: { channels: 12, voice_channels: 2, projects: 7, total_messages: 98765, messages_today: 41 },
  economy: { active_listings: 5, total_trades: 9, total_reviews: 4 },
  resources: { total_tasks: 20, tasks_completed: 15, tasks_in_progress: 3, tasks_open: 2 },
  social: { total_dms: 6 },
  activity: { most_active_channel: '<b>welcome</b>', peak_online: 31 },
};

function all(el) {
  const out = [];
  (function walk(e) { for (const c of e.children || []) { out.push(c); walk(c); } })(el);
  return out;
}

test('1. mission.html shows the desktop Mission page\'s words, by key, in its order', () => {
  const body = RS.slice(RS.indexOf('fn body('), RS.indexOf('// ── The live numbers'));
  assert.ok(body.length > 1000, 'mission.rs has its body function');
  const desktop = [...body.matchAll(/"(mission\.[a-z_0-9]+)"/g)].map((m) => m[1]).filter((k) => !k.endsWith('_hint'));
  const web = [...HTML.matchAll(/ data-i18n="(mission\.[a-z_0-9]+)"/g)].map((m) => m[1]);
  assert.ok(desktop.length > 80, 'the desktop page names its words: ' + desktop.length);
  assert.deepStrictEqual(web, desktop, 'the same keys in the same order');
  for (const k of new Set(desktop.concat([...HTML.matchAll(/data-i18n(?:-tip)?="([a-z_]+\.[a-z_0-9.]+)"/g)].map((m) => m[1])))) {
    assert.notStrictEqual(t(k), k, k + ' is a key of data/i18n/en.json');
  }
});

test('2. its links open what the desktop\'s buttons open; the words load first', () => {
  const href = (key) => {
    const m = new RegExp('href="([^"]+)" data-i18n="' + key.replace('.', '\\.') + '"').exec(HTML);
    return m && m[1];
  };
  assert.strictEqual(href('mission.essay'), '/library#humanitys-mission', 'the essay, in the Library (no copy here)');
  assert.ok(RS.includes('ESSAY: &str = "humanitys-mission"'), 'the desktop opens the same Library page');
  assert.strictEqual(href('mission.read_accord'), '/library#humanity-accord');
  assert.ok(RS.includes('ACCORD: &str = "humanity-accord"'));
  assert.strictEqual(href('mission.see_laws'), '/laws');
  assert.strictEqual(href('mission.fund_work'), '/donate');
  assert.strictEqual(href('mission.shape_rules'), '/governance');
  assert.strictEqual(href('mission.get_oriented'), '/onboarding', 'the website\'s learn-by-doing page, where the desktop opens Quests');
  assert.ok(!/http-equiv="refresh"/.test(HTML) && !HTML.includes('mission-redirect.js'), 'no longer a forward to the Library');
  const at = (s) => HTML.indexOf(s);
  assert.ok(at('src="/shared/i18n.js"') > 0 && at('src="/shared/i18n.js"') < at('src="/pages/mission-app.js"'), 'the words load before the page');
  assert.ok(!fs.existsSync(path.join(WEB, 'pages', 'civilization.html')), '/civilization was taken in, not kept beside it');
});

test('3. the live numbers are the desktop\'s tiles, from the same answer; Refresh asks again', async () => {
  const s = MISSION.read(ANSWER);
  const tiles = MISSION.tiles(s, t);
  assert.deepStrictEqual(tiles.map((x) => x[0]), ['members', 'online_now', 'messages', 'channels', 'projects', 'market_listings', 'trades_completed', 'tasks_done'].map((k) => t('civilization.' + k)), 'the eight tiles, in the desktop\'s order (mission.rs `tiles`)');
  for (const k of ['members', 'online_now', 'messages', 'channels', 'projects', 'market_listings', 'trades_completed', 'tasks_done']) {
    assert.ok(RS.includes('t("civilization.' + k + '")'), 'the desktop draws ' + k + ' too');
  }
  assert.deepStrictEqual(tiles[0].slice(1, 3), ['1234', t('civilization.new_this_week', { n: 3 })]);
  assert.strictEqual(tiles[7][1], t('civilization.tasks_done_value', { done: 15, total: 20 }));
  assert.strictEqual(tiles[7][3], 0.75);
  assert.strictEqual(MISSION.activity(MISSION.read({}), t)[0][1], '-', 'no busiest channel: a dash');

  const doc = H.fakeDocument();
  for (const [id, tag] of [['mission-stats', 'div'], ['mission-refresh', 'button']]) {
    const e = doc.createElement(tag);
    e.setAttribute('id', id);
    doc.body.appendChild(e);
  }
  const asked = [];
  let down = false;
  const fetch = (u) => {
    asked.push(u);
    if (down) return Promise.resolve({ ok: false, status: 502, json: () => Promise.reject(new Error('502')) });
    return Promise.resolve({ ok: true, status: 200, json: () => Promise.resolve(JSON.parse(JSON.stringify(ANSWER))) });
  };
  const page = MISSION.createMission({ document: doc, fetch, t });
  await page.load();
  await H.settle();
  const box = doc.getElementById('mission-stats');
  const texts = all(box).map((e) => e.textContent);
  assert.ok(texts.includes('#<b>welcome</b>'), 'a channel\'s name is shown as text, never markup');
  assert.ok(texts.includes(t('civilization.activity')) && texts.includes('31'), 'the activity lines');
  assert.strictEqual(all(box).filter((e) => /\bms-tile\b/.test(e.className) && !/ms-tile-/.test(e.className)).length, 8);
  down = true;
  doc.getElementById('mission-refresh').click();
  await H.settle();
  assert.deepStrictEqual(asked, ['/api/civilization', '/api/civilization'], 'Refresh asks again');
  assert.strictEqual(box.textContent, t('civilization.unreachable'), 'a server that does not answer is said so');
});

test('4. the Humanity page draws one card per row of data/humanity/cards.json, on this site only', async () => {
  const cards = json('data/humanity/cards.json').cards;
  const html = fs.readFileSync(path.join(WEB, 'pages', 'humanity.html'), 'utf8');
  assert.ok(html.includes('id="hum-cards"') && html.indexOf('src="/shared/i18n.js"') < html.indexOf('src="/pages/humanity-app.js"'), 'the cards\' box; the words load first');
  assert.ok(!html.includes('href="/civilization"'), 'no card to the old /civilization');
  const doc = H.fakeDocument();
  const box = doc.createElement('div');
  box.setAttribute('id', 'hum-cards');
  doc.body.appendChild(box);
  const evil = { id: 'evil', name: 'nav.mission', desc: 'nav.mission', hint: 'nav.mission_hint', web: 'https://evil.example/' };
  const fetch = () => Promise.resolve({ ok: true, json: () => Promise.resolve({ cards: cards.concat([evil]) }) });
  const hint = (el, key) => el.setAttribute('data-hint-key', key);
  await HUMANITY.fillCards({ document: doc, fetch, t, hint });
  await H.settle();
  const shown = box.children;
  assert.strictEqual(shown.length, cards.length, 'one card per row, and never an address off this site');
  cards.forEach((c, i) => {
    const a = shown[i];
    assert.strictEqual(a.getAttribute('href'), c.web, c.id + ' opens its page');
    assert.strictEqual(a.getAttribute('data-hint-key'), c.hint, c.id + ' has its hint');
    assert.deepStrictEqual(a.children.map((e) => e.textContent), [t(c.name), t(c.desc)], c.id + '\'s words by key');
    assert.ok(fs.existsSync(path.join(WEB, 'pages', c.web.slice(1) + '.html')), c.web + ' is a page of the website');
  });
});
