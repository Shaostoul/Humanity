// The website's Maps page looks like the app's (2026-12-21, docs/design/web-native-parity.md,
// rung 4). The app's (src/gui/pages/maps/): the bodies in a list down the left, the page's name and
// its views as buttons over the map, the chosen body's details at the right, opening on the solar
// system. The website had an address line and a slider over a map that opened on a drawn galaxy, no
// list, a panel of its own for details, and a Sim / Real switch (which the project ruled out,
// docs/design/two-realities.md; all it did was jump to the Earth).
//
// Run: node --test scripts/tests/maps-look-web.test.js
//
// What it proves:
//  1. The views are the app's words in its order, and no switch between Sim and Real is left.
//  2. The list's regions, order and members are the app's, from data/star_systems/sol.json.
//  3. The details' sections, words and number formats are the app's (body_list.rs, numbers.rs).
//  4. Every control is a shared widget with a hint, in the page's columns; the lone colours are the
//     map's own tokens, and nothing is bold.
//  5. The list opens a planet's moons, marks the chosen body and answers a press.
//  6. In a browser: with the ship's plan open, only the plan's own words and controls are there.
//
// HOS_WEB_DIR points the checks at another copy of web/ (used to see each one red).

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const read = (...p) => fs.readFileSync(path.join(...p), 'utf8').replace(/\r\n/g, '\n');
const HTML = read(WEB, 'pages', 'maps.html'), CSS = (HTML.match(/<style>([\s\S]*?)<\/style>/) || [, ''])[1].replace(/\/\*[\s\S]*?\*\//g, '');
const APP = read(WEB, 'pages', 'maps-app.js');
const EN = JSON.parse(read(ROOT, 'data', 'i18n', 'en.json')).maps;
const SOL = JSON.parse(read(ROOT, 'data', 'star_systems', 'sol.json')).bodies.filter((b) => b.type !== 'region');
const find = (id) => SOL.find((b) => b.id === id);
const word = (key, vars) => { const w = key.replace(/^maps\./, '').split('.').reduce((o, k) => o && o[k], EN); return String(w === undefined ? key : w).replace(/\{\{(\w+)\}\}/g, (a, k) => vars[k]); };
const { withWords } = require(path.join(ROOT, 'scripts', 'lib', 'app-words.js')); // the app's code with its words in place of their keys
const RUST = withWords(read(ROOT, 'src', 'gui', 'pages', 'maps', 'body_list.rs')), MOD = withWords(read(ROOT, 'src', 'gui', 'pages', 'maps', 'mod.rs'));

/** maps-panels.js with this page's words (and a stand-in document), or null where there is none. */
function panels(document) {
  const f = path.join(WEB, 'pages', 'maps-panels.js');
  if (!fs.existsSync(f)) return null;
  const window = { i18n: { t: word }, document };
  new Function('window', 'module', read(f))(window, undefined);
  return window.HosMapsPanels;
}

/** As much of a document as the list and the details use. */
function makeDocument() {
  const make = (tag) => ({
    tagName: tag.toUpperCase(), children: [], dataset: {}, style: {}, className: '', attrs: {}, on: {}, _text: '',
    set textContent(v) { this._text = String(v); this.children = []; }, get textContent() { return this._text + this.children.map((c) => (typeof c === 'string' ? c : c.textContent)).join(''); },
    appendChild(c) { this.children.push(c); return c; }, append(...c) { this.children.push(...c); }, replaceChildren(...c) { this.children = c; this._text = ''; },
    setAttribute(k, v) { this.attrs[k] = v; }, addEventListener(k, f) { this.on[k] = f; }, focus() {},
    querySelector(q) { const m = /\[data-fold="(.+)"\]/.exec(q); return m ? every(this).find((e) => e.dataset.fold === m[1]) || null : null; },
  });
  return { createElement: make };
}
const every = (e, out = []) => { for (const c of e.children || []) if (typeof c === 'object') { out.push(c); every(c, out); } return out; };

test("the views are the app's, in its order, and there is no Sim and Real switch", () => {
  const app = [...MOD.matchAll(/view_tab\(ui, theme, state, MapView::\w+,\s*"([^"]+)"/g)].map((m) => m[1]);
  assert.deepEqual(app, ['Planet', 'Solar System', 'Galaxy', 'Night Sky'], "the app's tabs");
  const web = [...HTML.matchAll(/data-map-view="(\w+)"[^>]*>([^<]+)</g)].map((m) => m[2]);
  assert.deepEqual(web, ['Planet', 'Solar System', 'Galaxy', 'Your ship'], 'the website has no Night Sky; the ship\'s plan is its own button');
  assert.doesNotMatch(HTML + APP, /setMode\(|btn-real|btn-sim/, 'no Sim / Real switch');
  assert.match(APP, /state\.focusStar = STARS\[0\];\nstate\.zoomLevel = ZOOM_SYSTEM_MIN \+ 2;\nshowInfo\(null\);/, 'it opens on the solar system, as the app does');
});

test("the list's regions and order are the app's, from sol.json", () => {
  const P = panels(makeDocument());
  assert.ok(P, 'the page has its list');
  const regions = P.regions(SOL);
  const app = [...RUST.matchAll(/\("([^"]+)",\s+(?:star|inner|outer|dwarfs)\)|regions\.push\(\("([^"]+)"/g)].map((m) => m[1] || m[2]);
  assert.deepEqual(regions.map((r) => EN.region[r.key]), app.filter((name) => regions.some((r) => EN.region[r.key] === name)), "the app's headings in its order");
  assert.ok(regions.length >= 6, 'regions: ' + regions.length);
  const names = Object.fromEntries(regions.map((r) => [r.key, r.bodies.map((b) => b.name)]));
  assert.deepEqual(names.inner, ['Mercury', 'Venus', 'Earth', 'Mars']);
  assert.deepEqual(names.outer, ['Jupiter', 'Saturn', 'Uranus', 'Neptune'], 'by distance from the Sun');
  assert.ok(names.near_earth.includes('Eros') && names.near_earth.includes('Itokawa'), 'by its nearest point to the Sun, not its average');
  assert.ok(names.main_belt.includes('Vesta'));
  assert.ok(!regions.some((r) => r.bodies.some((b) => b.type === 'moon')), 'a moon is under its planet');
});

test("the details' sections, words and numbers are the app's", () => {
  const P = panels(makeDocument());
  assert.ok(P, 'the page has its details');
  const earth = P.details(find('earth'), find);
  assert.equal(earth.sub, 'Terrestrial · orbits Sun');
  assert.deepEqual(earth.sections.map((s) => EN.body[s.key]), ['Physical', 'Orbit', 'Atmosphere'], 'nothing discovered the Earth');
  assert.deepEqual(earth.sections[0].rows, [['radius', '6,371 km'], ['mass', '5.972e24 kg (1.00 Earth masses)'], ['gravity', '9.81 m/s² (1.00 g)'], ['temperature', '288 K  (15 °C / 59 °F)']]);
  assert.deepEqual(earth.sections[1].rows, [['semi_major', '1.000 AU'], ['period', '1.00 years (365 days)']]);
  assert.equal(earth.sections[2].text, '78.1% N2 · 20.9% O2 · 0.9% Ar', 'the three commonest gases');
  assert.deepEqual(earth.moons.map((m) => m.name), ['Moon']);
  const vesta = P.details(find('vesta'), find);
  assert.deepEqual(vesta.sections.map((s) => s.key), ['physical', 'orbit', 'atmosphere', 'discovery']);
  assert.equal(vesta.sections[2].text, 'None');
  assert.equal(P.formatKm(1.5e8), '150.00 million km');
  assert.equal(P.formatPeriod(-0.7183), '-17.24 hours', 'a backward orbit');
  // The words are the ones the app writes.
  for (const w of ['Physical', 'Orbit', 'Atmosphere', 'Discovery', 'Radius', 'Mass', 'Surface gravity', 'Mean temperature', 'Semi-major axis', 'Orbital period', 'Year', 'Discoverer', 'Focus', 'Select a body', 'Planets and moons']) {
    assert.ok(RUST.includes('"' + w + '"'), 'the app says ' + w);
    assert.ok(Object.values(EN.body).includes(w), 'and the website ' + w);
  }
});

test('every control is a shared widget with a hint, in three columns that take turns on a phone', () => {
  const body = HTML.slice(HTML.indexOf('id="page-app"'));
  assert.deepEqual([...body.matchAll(/id="(maps-bodies|maps-middle|maps-details)"/g)].map((m) => m[1]), ['maps-bodies', 'maps-middle', 'maps-details'], 'the bodies, the map, the details');
  const buttons = [...body.matchAll(/<button [^>]*>/g)].map((m) => m[0]);
  assert.ok(buttons.length >= 14, 'buttons: ' + buttons.length);
  for (const b of buttons) {
    assert.match(b, /class="(hos-button |maps-layer")/, 'a shared button: ' + b.slice(0, 90));
    assert.match(b, /data-i18n-tip="maps\./, 'with a hint: ' + b.slice(0, 90));
  }
  assert.match(CSS, /@media \(min-width: 920px\) \{ #page-app\[data-view="system"\] #maps-bodies, #page-app\[data-view="system"\]\.body-chosen #maps-details \{ display: block; \} \}/, 'the details beside the map once something is chosen');
  assert.match(CSS, /@media \(max-width: 919px\) \{\s*#page-app \{ flex-direction: column; \}/, "narrower than the app's three least widths, one at a time");
  assert.match(CSS, /\.maps-layer\[aria-pressed="true"\] \{ color: var\(--info\); border-color: var\(--info\); \}/, "a switched-on overlay in the app's blue");
  assert.doesNotMatch(CSS, /font-weight:\s*(500|600|700|800|bold)/, 'no bold');
  assert.doesNotMatch(CSS, /#[0-9a-fA-F]{3,8}\b(?=[^{}]*[;}])|rgba?\(/, 'theme tokens only');
});

test("the list opens a planet's moons, marks what is chosen and answers a press", () => {
  const document = makeDocument(), P = panels(document), box = document.createElement('div'), chosen = [];
  assert.ok(P, 'the page has its list');
  const list = P.list(box, { choose: (b) => chosen.push(b.id) });
  list.fill(SOL, find);
  const row = (id) => every(box).find((e) => e.dataset.body === id);
  assert.ok(row('jupiter') && !row('io'), 'the moons are folded');
  every(box).find((e) => e.dataset.fold === 'jupiter').on.click();
  assert.ok(row('io'), "Jupiter's moons are out");
  row('io').on.click();
  assert.deepEqual(chosen, ['io'], 'a press chooses it');
  list.mark('moon');
  assert.ok(row('moon'), "a chosen moon's planet opens");
  assert.match(row('moon').className, /active/);
  assert.ok(!/active/.test(row('earth').className), 'one at a time');
  // The details: a body's, then nothing chosen.
  const side = document.createElement('div');
  P.show(side, P.details(find('mars'), find), { focus() {}, choose() {} });
  assert.match(side.textContent, /^MarsFocusTerrestrial · orbits SunPhysicalRadius: 3,3\d\d km/);
  P.show(side, null, {});
  assert.match(side.textContent, /^Select a body/);
});

const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const skip = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser() ? false : 'no browser found here';

// Seen red 2026-12-22 on the page before it (HOS_WEB_DIR): the Galaxy's words over the plan, its scale and
// zoom buttons still reached by the keyboard behind it (BUG-648).
test("the ship's plan leaves nothing of the map's words and controls, and closing it brings them back", { skip }, async () => {
  const server = await PW.serve(), browser = await PW.openBrowser();
  try {
    const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
    await browser.cdp('Page.enable', {}, sessionId);
    await browser.cdp('Emulation.setDeviceMetricsOverride', { width: 1280, height: 800, deviceScaleFactor: 1, mobile: false }, sessionId);
    await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/maps` }, sessionId);
    const ready = () => { const p = document.getElementById('page-app'); return !!(p && p.dataset.view && window.openShipPlan && document.querySelector('#maps-bodies button')); };
    for (let i = 0; !(await PW.run(browser.cdp, sessionId, ready).catch(() => false)); i++) {
      assert.ok(i < 100, 'the page never drew its map');
      await new Promise((r) => setTimeout(r, 100));
    }
    const seen = await PW.run(browser.cdp, sessionId, async () => {
      const shown = (q) => [...document.querySelectorAll(q)].some((e) => e.getClientRects().length > 0);
      const now = () => ({ words: document.getElementById('maps-controls-words').textContent, lit: [...document.querySelectorAll('[data-map-view].active')].map((b) => b.dataset.mapView), foot: shown('#map-footer'), zoom: shown('#map-controls'), columns: shown('.maps-side'), plan: shown('#ship-plan') });
      // The map zooms to the view that was asked for, frame by frame: on a busy computer that took longer than the 0.9 seconds this waited
      // (2027-01-01). So it waits for the view itself, and then for two drawn frames.
      const there = async (view) => {
        for (const end = Date.now() + 20000; document.getElementById('page-app').dataset.view !== view && Date.now() < end;) await new Promise((r) => setTimeout(r, 50));
        for (let i = 0; i < 2; i++) await new Promise((r) => requestAnimationFrame(r));
      };
      const press = async (view) => { document.querySelector('[data-map-view="' + view + '"]').click(); await there(view); return now(); };
      const out = { fromSystem: await press('ship'), galaxy: await press('galaxy'), fromGalaxy: await press('ship') };
      document.getElementById('ship-plan-close').click();
      await there('galaxy');
      return { ...out, closed: now() };
    });
    const plan = { words: EN.controls_ship, lit: ['ship'], foot: false, zoom: false, columns: false, plan: true };
    const galaxy = { words: EN.controls_galaxy, lit: ['galaxy'], foot: true, zoom: true, columns: false, plan: false };
    assert.deepEqual(seen, { fromSystem: plan, galaxy, fromGalaxy: plan, closed: galaxy });
    // The planets answer the mouse on their own map and never through the plan over it (GitHub issue 208). Seen red 2026-12-31 without the
    // check of what the mouse is on: "over the plan: Jupiter - 5.203 AU".
    const hover = await PW.run(browser.cdp, sessionId, async () => {
      const wait = (ms) => new Promise((r) => setTimeout(r, ms));
      const press = async (view) => { document.querySelector('[data-map-view="' + view + '"]').click(); await wait(900); };
      const tip = document.getElementById('hover-tooltip');
      const sweep = () => {
        const r = document.getElementById('map-wrap').getBoundingClientRect(), said = new Set();
        for (let y = r.top + 4; y < r.bottom; y += 12) for (let x = r.left + 4; x < r.right; x += 12) { // a planet answers 20 points across; finer ran out of time on a busy PC
          const on = document.elementFromPoint(x, y);
          if (!on) continue;
          on.dispatchEvent(new MouseEvent('mousemove', { bubbles: true, clientX: x, clientY: y }));
          if (tip.style.display === 'block') said.add(tip.textContent);
        }
        return [...said];
      };
      await press('system');
      const open = sweep();
      await press('ship');
      return { open, plan: sweep() };
    });
    assert.ok(hover.open.some((w) => /AU$/.test(w)), 'a planet says what it is: ' + hover.open);
    assert.deepEqual(hover.plan, [], 'over the plan: ' + hover.plan);
  } finally {
    await browser.close();
    server.close();
  }
});
