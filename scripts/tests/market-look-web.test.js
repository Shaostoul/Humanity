// The website's Market looks like the app's (2026-12-22, docs/design/web-native-parity.md, rung 4): the
// categories down the left, the Directory or the Classifieds beside them, a row an offering and a card a
// listing, and what you open in its list's place (src/gui/pages/market.rs, market_directory.rs). The
// website had white browser buttons, three category lists of its own (one beside each search), a Stores tab
// that could never hold a store, and a box over the page for everything you opened.
//
// Run: node --test scripts/tests/market-look-web.test.js
//
// What it proves:
//  1. The page has the shared frame and buttons, the app's two tabs, one list of categories, no box over
//     the page, and nothing bold in its styles.
//  2. On the screen the title, the tabs, a category and a row have the app's sizes and colours, the badge
//     its group's colour, and the categories are the ones of data/market/categories.json.
//  3. A category narrows both the Directory and the Classifieds, as in the app.
//  4. A row opens in its list's place with the keyboard on its title, and Back returns it to the row.
//  5. The listings: signed out it says how to sign in and never that there are none; signed in the cards
//     are the app's, a price sorts by its number, My Listings shows only yours with the sold ones, and a
//     listing opens with its reviews and its seller.
//  6. A phone holds the page, its form and an open listing.
//
// 2 to 6 run the page in a headless browser and skip, saying so, where there is none. CI has one.
// HOS_WEB_DIR points 1 at another copy of web/ (used to see it red).

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const HTML = fs.readFileSync(path.join(WEB, 'pages', 'market.html'), 'utf8').replace(/\r\n/g, '\n');
const GROUPS = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'market', 'categories.json'), 'utf8')).categories;

// Seen red 2026-12-22 on the website before it (HOS_WEB_DIR): "the shared page frame".
test("the page has the shared frame, the app's two tabs, one list of categories and no box over it", () => {
  assert.match(HTML, /<div id="page-app" class="hos-page dense">/, 'the shared page frame');
  assert.deepEqual([...HTML.matchAll(/id="market-nav-(\w+)"/g)].map((m) => m[1]), ['directory', 'marketplace'], "the app's two tabs");
  assert.equal([...HTML.matchAll(/id="market-categories"/g)].length, 1, 'one list of categories');
  assert.doesNotMatch(HTML, /role="dialog"|category-filter/, 'no box over the page, no second list');
  const css = (HTML.match(/<style>([\s\S]*?)<\/style>/) || [, ''])[1].replace(/\/\*[\s\S]*?\*\//g, '');
  assert.doesNotMatch(css, /font-weight:\s*(500|600|700|800|bold)|text-transform|font-size:\s*[\d.]+(rem|px)/, 'no bold, no capitals, no size of its own');
});

let server = null, browser = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

// The directory as the server's rows would fill it, and the listings as its frames bring them.
const FILL = () => {
  const now = Date.now(), of = (key, more) => Object.assign({ provider_root: 'p1', offering_key: key, kind: 'good', reality: 'real', summary: '', tags: [], status: 'active', updated_at: now, expires_at: null, ttl_days: 30,
    fulfillment: ['pickup'], price_mode: 'free', price_accepts: [], price_notes: '', contact_via: 'in_app_dm', condition: 'used_good', availability_mode: 'one_off', location_mode: '', action: '' }, more);
  DIRECTORY.providers = [{ root_id: 'p1', author_key_hex: 'ab'.repeat(40), display_name: 'Riverside Tool Library', kind: 'tool_library', description: 'Borrow a tool.', status: 'active', website: 'https://riverside.example', updated_at: now }];
  DIRECTORY.offerings = [of('drill', { title: 'Cordless drill', summary: 'Bring it back charged.', category: 'tools' }), of('eggs', { title: 'Eggs', category: 'food' })];
  Object.assign(DIRECTORY, { loaded: true, loading: false, error: '' });
  renderDirectory();
};
const LIST = () => {
  marketMyKey = 'cc'; marketTakeState({ status: 'bound', role: 'verified', key: 'cc' });
  const l = (id, title, price, category, more) => Object.assign({ id, title, price, category, condition: 'Good', description: '', seller_name: 'Rosa', seller_key: 'aa11223344', status: 'active', created_at: '2026-12-20T10:00:00Z' }, more);
  handleMarketMessage({ type: 'listing_list', listings: [l('a', 'Oak table', '$40', 'Shelter', { description: 'Seats six, and it comes apart for the ride home in a small car.' }), l('b', 'Seed potatoes', '', 'Growing'), l('c', 'Bike pump', '5 dollars', 'Transport', { seller_key: 'cc' }), l('d', 'Old lamp', '9', 'Other', { seller_key: 'cc', status: 'sold' })] });
};
async function open(width, ...first) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/market` }, sessionId);
  await PW.run(browser.cdp, sessionId, async () => { for (let i = 0; i < 80 && (document.querySelectorAll('#market-categories button').length < 5 || DIRECTORY.loading || marketSession?.state.status !== 'no_identity'); i++) await new Promise((r) => setTimeout(r, 100)); });
  for (const fn of first) await PW.run(browser.cdp, sessionId, fn);
  return (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
}

// Seen red 2026-12-22 with the open category told from the others by nothing: "the open one the accent".
test("the title, the tabs, a category and a row have the app's sizes and colours", { skip }, async () => {
  const d = await (await open(1280, FILL))(() => {
    const token = (css) => { const p = document.createElement('p'); p.style.cssText = css; document.body.append(p); const s = getComputedStyle(p), out = [s.fontSize, s.color]; p.remove(); return out; };
    const at = (sel) => { const s = getComputedStyle(document.querySelector(sel)); return [s.fontSize, s.fontWeight, s.color, s.backgroundColor]; };
    const rail = document.querySelector('.market-rail').getBoundingClientRect(), main = document.querySelector('.market-main').getBoundingClientRect(), row = document.querySelector('.market-row');
    return {
      size: Object.fromEntries(['sm', 'base', 'xl', '3xl'].map((n) => [n, token(`font-size:var(--text-${n})`)[0]])),
      hue: Object.fromEntries(['text', 'text-secondary', 'accent', 'text-on-accent'].map((n) => [n, token(`color:var(--${n})`)[1]])),
      title: at('#dir-list h1'), rail_title: at('.market-rail h2'), tab: at('#market-nav-directory'), open: at('#market-categories [aria-current]'), other: at('#market-categories button:nth-child(2)'),
      name: at('.market-row .market-name'), price: at('.market-row .market-price'), badge: at('.market-row .hos-badge'), age: at('.market-row .market-end.market-muted'),
      beside: rail.right <= main.left, tall: row.tagName, wide: Math.round(row.getBoundingClientRect().width) === Math.round(document.getElementById('dir-grid').getBoundingClientRect().width),
      groups: [...document.querySelectorAll('#market-categories button')].map((b) => b.textContent),
      bold: [...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth && parseInt(getComputedStyle(e).fontWeight, 10) > 400).map((e) => e.tagName),
    };
  });
  assert.deepEqual([d.title[0], d.rail_title[0], d.tab[0], d.open[0], d.name[0], d.price[0]], [d.size['3xl'], d.size.xl, d.size.base, d.size.base, d.size.base, d.size.base], 'the sizes');
  assert.deepEqual([d.badge[0], d.age[0]], [d.size.sm, d.size.sm], 'the small ones');
  assert.deepEqual([d.tab[3], d.open[3], d.open[2]], [d.hue.accent, d.hue.accent, d.hue['text-on-accent']], 'the open one the accent');
  assert.deepEqual([d.other[2], d.name[2], d.price[2]], [d.hue['text-secondary'], d.hue.text, d.hue.accent], 'a category in the quiet colour, a name in the bright one, a price in the accent');
  assert.equal(d.badge[3], 'rgb(70, 130, 180)', "Tools' own colour, as market.rs category_color");
  assert.deepEqual([d.beside, d.tall, d.wide], [true, 'BUTTON', true], 'the categories beside the list, a row a button as wide as it');
  assert.deepEqual(d.groups.slice(1), GROUPS.map((g) => g.label), 'the categories of the file, after All');
  assert.deepEqual(d.bold, [], 'nothing bold');
});

// Seen red 2026-12-22 with the listings not asking which category is open: "the Classifieds too".
test('a category narrows the Directory and the Classifieds', { skip }, async () => {
  const d = await (await open(1280, FILL, LIST))(() => {
    const names = (sel) => [...document.querySelectorAll(sel)].map((e) => e.textContent), press = (w) => [...document.querySelectorAll('#market-categories button')].find((b) => b.textContent === w).click();
    const out = { all: names('#dir-grid .market-name') };
    press('Food'); out.food = names('#dir-grid .market-name');
    showMarketSection('marketplace'); press('Growing'); out.growing = names('#market-listings-grid .market-name');
    press('Water'); out.none = [names('#market-listings-grid .market-name').length, document.getElementById('market-listings-empty').textContent];
    return out;
  });
  assert.deepEqual([d.all, d.food], [['Cordless drill', 'Eggs'], ['Eggs']], 'the Directory');
  assert.deepEqual(d.growing, ['Seed potatoes'], 'the Classifieds too');
  assert.deepEqual(d.none, [0, 'No listings match your search or group.'], 'and an empty one says why');
});

// As the app's market.rs `category_shown`: a listing carries the English name, a reader sees their own.
// Seen red 2026-12-22 with the groups read without their language: "Food" in the Chinese page.
test("the groups' names follow the reader's language, and still narrow the lists", { skip }, async () => {
  const d = await (await open(1280, FILL, LIST))(async () => {
    await window.i18n.setLanguage('zh');
    loadMarketCategories();
    const rows = () => [...document.querySelectorAll('#market-categories button')];
    for (let i = 0; i < 100 && !rows().some((b) => b.dataset.group === 'Growing' && b.textContent !== 'Growing'); i++) await new Promise((r) => setTimeout(r, 100));
    const names = (sel) => [...document.querySelectorAll(sel)].map((e) => e.textContent), row = (w) => rows().find((b) => b.dataset.group === w);
    showMarketSection('marketplace');
    const out = { food: row('Food').textContent, option: [...document.getElementById('listing-category').options].slice(0, 1).map((o) => [o.value, o.textContent])[0], badge: document.querySelector('#market-listings-grid .hos-badge').textContent };
    row('Growing').click(); out.growing = names('#market-listings-grid .market-name');
    out.badges = names('#market-listings-grid .hos-badge.sm'); out.named = row('Growing').textContent;
    await window.i18n.setLanguage('en'); // kept in the browser the next test shares
    return out;
  });
  const zh = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'zh', 'market', 'categories.json'), 'utf8')).words;
  assert.equal(d.food, zh['categories/food/label']);
  assert.deepEqual(d.option, [GROUPS[0].label, zh['categories/' + GROUPS[0].id + '/label']], 'the form keeps the English name, which is what a listing carries');
  assert.deepEqual(d.growing, ['Seed potatoes'], 'and a press narrows the list');
  assert.ok(d.badges.includes(d.named) && d.named !== 'Growing', 'its badge too: ' + d.badges);
});

// Seen red 2026-12-22 with the list left showing under what was opened: "in its place".
test("a row opens in its list's place, the keyboard on its title, and Back returns it", { skip }, async () => {
  const d = await (await open(1280, FILL))(async () => {
    const row = document.querySelector('.market-row'), box = document.getElementById('dir-detail'), list = document.getElementById('dir-list');
    row.click();
    const out = { place: [list.offsetHeight, box.offsetHeight > 0], held: document.activeElement.textContent, cards: [...box.querySelectorAll('h2')].map((h) => h.textContent), says: box.textContent, links: box.querySelectorAll('a').length };
    box.querySelector('button').click();
    out.back = [list.offsetHeight > 0, box.offsetHeight, document.activeElement.getAttribute('data-open')];
    setDirectorySub('providers'); document.querySelector('.market-row').click();
    out.shop = [document.getElementById('dir-breadcrumb').textContent.trim(), document.querySelectorAll('.market-row').length];
    return out;
  });
  assert.deepEqual(d.place, [0, true], 'in its place');
  assert.equal(d.held, 'Cordless drill', 'the keyboard on its title');
  assert.deepEqual(d.cards, ['Details', 'Provider']);
  assert.match(d.says, /used, good[\s\S]*Riverside Tool Library[\s\S]*https:\/\/riverside\.example/);
  assert.equal(d.links, 0, "a stranger's address is copied, not linked, as in the app");
  assert.deepEqual(d.back, [true, 0, 'p1/drill'], 'Back, and the keyboard on the row it opened');
  assert.deepEqual(d.shop, ['Storefront: Riverside Tool Library All providers', 2], 'a shop shows what it offers');
});

// Seen red 2026-12-22 with "No listings yet" shown to a visitor who is not signed in: "never that there are none".
test('the listings: signed out, signed in, sorted, yours, and one opened', { skip }, async () => {
  const run = await open(1280);
  const out = await run(() => { showMarketSection('marketplace'); const seen = (id) => document.getElementById(id).offsetHeight > 0; return { says: document.getElementById('market-signin-words').textContent, chat: seen('market-signin-chat'), none: seen('market-listings-empty'), create: seen('market-create-btn') }; });
  assert.match(out.says, /once this browser is signed in/);
  assert.deepEqual([out.chat, out.create], [true, false], 'the way to Chat, and no form to fill in for nothing');
  assert.equal(out.none, false, 'never that there are none');
  await run(LIST);
  const d = await run(async () => {
    const names = () => [...document.querySelectorAll('#market-listings-grid .market-name')].map((e) => e.textContent), set = (id, v) => { const e = document.getElementById(id); if (e.type === 'checkbox') e.checked = v; else e.value = v; renderMarketListings(); };
    const r = { line: document.getElementById('market-signin').offsetHeight, create: document.getElementById('market-create-btn').offsetHeight > 0, count: document.getElementById('market-count').textContent, card: document.querySelector('.market-card').innerText.split('\n').filter(Boolean) };
    set('market-sort', 'price_low'); r.low = names();
    set('market-mine', true); r.mine = names(); set('market-mine', false);
    document.getElementById('market-create-btn').click(); r.form = [document.getElementById('listing-form').offsetHeight > 0, document.activeElement.id, document.getElementById('listing-category').options.length];
    closeListingForm();
    document.querySelector('[data-open="a"]').click();
    const box = document.getElementById('listing-detail'); // its reviews come with a second answer
    for (let i = 0; i < 100 && ![...box.querySelectorAll('button')].some((b) => b.textContent === 'Submit review'); i++) await new Promise((f) => setTimeout(f, 100));
    r.open = [document.getElementById('listing-list').offsetHeight, box.querySelector('h1').textContent, [...box.querySelectorAll('h2')].map((h) => h.textContent), [...box.querySelectorAll('button')].map((b) => b.textContent)];
    handleMarketMessage({ type: 'listing_deleted', id: 'a' }); r.gone = [document.getElementById('listing-list').offsetHeight > 0, names().includes('Oak table')];
    return r;
  });
  assert.deepEqual([d.line, d.create, d.count], [0, true, '3 listings']);
  assert.deepEqual(d.card, ['Oak table', 'Shelter', '$40', 'Seats six, and it comes apart for the ride home in a small c...', 'Seller: Rosa', 'View'], "the app's card");
  assert.deepEqual(d.low, ['Bike pump', 'Oak table', 'Seed potatoes'], 'by the number in the price, no number last');
  assert.deepEqual(d.mine.sort(), ['Bike pump', 'Old lamp'], 'yours, the sold one too');
  assert.deepEqual(d.form, [true, 'listing-title', GROUPS.length], 'the form in the page, the keyboard in it');
  assert.deepEqual(d.open, [0, 'Oak table', ['Description', 'Seller Information', 'Reviews', 'Contact'], ['< Back to Listings', '★', '★', '★', '★', '★', 'Submit review', 'Message Seller']], 'opened in its place');
  assert.deepEqual(d.gone, [true, false], 'taken down while open, the list comes back without it');
});

// Seen red 2026-12-22 with the categories still 160 across beside the list: "a phone's width for the list: 0".
test('a phone holds the page, its form and an open listing', { skip }, async () => {
  const d = await (await open(412, FILL, LIST))(() => {
    const wide = () => Math.max(document.documentElement.scrollWidth, ...[...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth && !e.closest('#market-categories')).map((e) => Math.ceil(e.getBoundingClientRect().right)));
    const out = { list: document.getElementById('dir-grid').offsetWidth, page: wide() };
    document.querySelector('.market-row').click(); out.offering = wide();
    showMarketSection('marketplace'); openListingForm(''); out.form = wide(); showListingDetail('a'); out.listing = wide();
    return out;
  });
  assert.ok(d.list > 380, "a phone's width for the list: " + d.list);
  for (const k of ['page', 'offering', 'form', 'listing']) assert.ok(d[k] <= 413, k + ' within the phone: ' + d[k]);
});
