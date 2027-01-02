// Every page of the website has its own short list of words (scripts/page-words.js, docs/design/words-i18n.md section 13).
//
// Run: node --test scripts/tests/page-words-web.test.js   (needs a browser for the walk; without one that part says so and is skipped)
//
//  1. Every page is opened in a browser, and then everything on it that can be pressed is pressed. All the words the page asked for are in its
//     own list; it never had to read the whole list; and nowhere does a key stand where a word should.
//  2. The lists stay small: the whole list was 586 KB on the wire for every page, and a slow phone waited for it.
//  3. In another language a page reads the same words of that language, and only those that still say what the English says.
//  4. Where a server has no lists, a page reads the whole one and has every word.
//
// PAGES=donate,chat node --test ... walks only those.
//
// Seen red 2027-01-02 while the lists were being made: "MISSING WORD: chat_box.button is not in the list of /maps", avatar.col_you on /avatar,
// workshop.col_benches on /workshop, mining.rock.metallic on /your-home; each was a way of naming a word that page-words.js did not know yet.

'use strict';
const test = require('node:test'), assert = require('node:assert'), fs = require('node:fs'), path = require('node:path'), zlib = require('node:zlib');
const PW = require('../phone-web.js'), LISTS = require('../page-words.js');

const ROOT = path.join(__dirname, '..', '..');
const ONLY = (process.env.PAGES || '').split(',').filter(Boolean);
const PAGES = Object.entries(LISTS.pages()).filter(([name, file]) => /shared\/i18n\.js/.test(fs.readFileSync(file, 'utf8')) && (!ONLY.length || ONLY.includes(name)));
/** A page's address. The ready-made front pages of web/home are copied over the front page by an operator; here they are opened where they lie. */
const address = (name) => name === 'index' ? '/' : name === 'chat' ? '/chat#joined' : name.startsWith('chat-') ? '/chat/' + name.slice(5) : name.startsWith('home-') ? '/home/' + name.slice(5) + '.html' : '/' + name;

const words = new LISTS.Words();
const en = {};
(function walk(at, of) { for (const [k, v] of Object.entries(of)) typeof v === 'string' ? en[at + k] = v : walk(at + k + '.', v); })('', words.en);

/** Before anything of the page: every key it asks for is written down, and nothing it does leaves the page. */
const LISTEN = `(() => {
  window.alert = () => {}; window.confirm = () => false; window.prompt = () => null; window.print = () => {};
  window.open = () => null;
  // A frame in the page (the chat's box on Files) has a list of its own and the same sessionStorage: it writes down nothing.
  if (window !== top) return;
  // What was asked and pressed outlives a press that leads away or loads the page anew.
  window.__asked = new Set(JSON.parse(sessionStorage.__asked || '[]'));
  addEventListener('pagehide', () => { sessionStorage.__asked = JSON.stringify([...window.__asked]); });
  let real;
  Object.defineProperty(window, 'i18n', { configurable: true, get: () => real, set: (made) => {
    real = made;
    for (const name of ['t', 'tn', 'has', 'hint', 'html']) {
      const was = made[name];
      if (was) made[name] = function (...a) { for (const x of a) if (typeof x === 'string' && /^[a-z]\\w*(\\.\\w+)+$/.test(x)) window.__asked.add(x); return was.apply(this, a); };
    }
  } });
})();`;

/** In the page: what it asked for, and every text that looks like a key. */
function LOOK() {
  const like = /^[a-z][a-z0-9_]*(\.[a-z0-9_]+)+$/, seen = new Set();
  const take = (s) => { const w = String(s || '').trim(); if (like.test(w)) seen.add(w); };
  const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walk.nextNode()) if (!/^(SCRIPT|STYLE|CODE|PRE|TEXTAREA)$/.test(walk.currentNode.parentNode.nodeName)) take(walk.currentNode.data);
  for (const n of document.querySelectorAll('[data-tip],[data-tip-desc],[title],[placeholder],[aria-label],[alt]')) for (const a of ['data-tip', 'data-tip-desc', 'title', 'placeholder', 'aria-label', 'alt']) take(n.getAttribute(a));
  take(document.title);
  return { asked: [...window.__asked], keys: [...seen], at: location.pathname };
}

/** In the page: presses everything there is to press, once, for at most `ms`; true when nothing is left. The page stays where it is: links are
 *  not followed (another page has its own list), and a press that leads to another page or loads this one anew is heard and then held back.
 *  Until 2027-01-02 it was let go and the page opened again. On Files, whose buttons lead to the chat, the two crossed: the browser dropped
 *  the walk's own request without an answer, and at GitHub the walk waited until it was stopped after ten minutes. */
async function PRESS(ms) {
  if (!window.__held) navigation.addEventListener('navigate', (e) => { if (!e.destination.sameDocument && e.cancelable) e.preventDefault(); });
  window.__held = true;
  document.addEventListener('click', (e) => { const a = e.target.closest && e.target.closest('a[href]'); if (a && !/^#/.test(a.getAttribute('href'))) e.preventDefault(); }, true);
  document.addEventListener('submit', (e) => e.preventDefault(), true);
  const until = performance.now() + ms, done = new Set(JSON.parse(sessionStorage.__pressed || '[]'));
  const name = (n) => (n.id || '') + '|' + n.className + '|' + (n.textContent || '').trim().slice(0, 40) + '|' + (n.getAttribute('aria-label') || '');
  for (let round = 0; round < 6 && performance.now() < until; round++) {
    const now = [...document.querySelectorAll('button, summary, [role=tab], [role=button], input[type=checkbox], input[type=radio], select')].filter((n) => !n.disabled && !done.has(name(n)) && n.getClientRects().length);
    if (!now.length) return true;
    for (const n of now) {
      if (performance.now() > until) break;
      if (done.has(name(n)) || !n.isConnected) continue;
      done.add(name(n));
      sessionStorage.__pressed = JSON.stringify([...done]);
      try {
        if (n.nodeName === 'SELECT') { if (n.options.length > 1) { n.selectedIndex = (n.selectedIndex + 1) % n.options.length; n.dispatchEvent(new Event('change', { bubbles: true })); } } else n.click();
      } catch { /* a press the page cannot bear here (no server) says nothing about its words */ }
      await new Promise((r) => setTimeout(r, 15));
    }
  }
  await new Promise((r) => setTimeout(r, 200));
  return false;
}

/** One page takes ten seconds, a minute on a busy machine. */
const PAGE_LIMIT = 3 * 60000;

const canBrowse = !!require('../browser-webrtc.js').findBrowser();

test('every page has all the words it asks for, also after everything on it was pressed', { skip: canBrowse ? false : 'no browser on this computer' }, async () => {
  const server = await PW.serve(), origin = `http://127.0.0.1:${server.address().port}`;
  const whole = [];
  server.on('request', (req) => { if (req.url.startsWith('/shared/i18n-en.js')) whole.push(decodeURIComponent(req.url.split('for=')[1] || 'all of it') + ' on ' + (req.headers.referer || '').replace(origin, '')); });
  const browser = await PW.openBrowser(), wrong = [], ahead = PAGES.slice();
  const took = [];
  let pressed = 0;
  const walker = async () => {
    for (let next = ahead.shift(); next; next = ahead.shift()) {
      const [name, file] = next, list = words.of(file).keys, began = Date.now();
      let step = 'opening its tab', stop;
      for (const k of words.beginning('meta.')) list.add(k);
      const { browserContextId } = await browser.cdp('Target.createBrowserContext', {});
      const walk = async () => {
        const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank', browserContextId });
        const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
        await PW.emulate(browser.cdp, sessionId, 1366, 900);
        await browser.cdp('Page.enable', {}, sessionId);
        // Somebody with a name, so that the chat is the chat and not the door to it.
        await browser.cdp('Page.navigate', { url: origin + '/robots.txt' }, sessionId);
        await PW.until(() => PW.run(browser.cdp, sessionId, () => location.protocol !== 'about:'));
        await PW.run(browser.cdp, sessionId, () => localStorage.setItem('humanity_name', 'Walker'));
        await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: LISTEN }, sessionId);
        const open = async (rest) => {
          step = 'loading it';
          // Never while the page is on its way somewhere by itself (PRESS, above).
          await PW.until(() => PW.run(browser.cdp, sessionId, () => document.readyState === 'complete'));
          await browser.cdp('Page.navigate', { url: 'about:blank' }, sessionId);
          await browser.cdp('Page.navigate', { url: origin + address(name) }, sessionId);
          await PW.until(() => PW.run(browser.cdp, sessionId, () => location.protocol !== 'about:' && document.readyState === 'complete' && !!window.i18n));
          await new Promise((r) => setTimeout(r, rest));
        };
        await open(1200);
        const look = async (when) => {
          // A page that is just going somewhere else has nothing to read for a moment.
          step = 'reading it' + when;
          const got = await PW.until(() => PW.run(browser.cdp, sessionId, LOOK));
          if (!got) throw new Error('nothing to read' + when);
          if (name === 'chat' && got.at !== '/chat') throw new Error('this is ' + got.at + ', not the chat');
          const lacks = got.asked.filter((k) => en[k] !== undefined && !list.has(k));
          if (lacks.length) wrong.push(`${name}${when}: its list lacks ${lacks.join(', ')}`);
          const keys = got.keys.filter((k) => en[k] !== undefined || Object.hasOwn(words.en, k.split('.')[0]) && !/\.(js|json|css|html|md|ron|csv|png|svg|glb|us|com|org|app)$/.test(k));
          if (keys.length) wrong.push(`${name}${when}: a key stands where a word should: ${keys.join(', ')}`);
          return lacks.length + keys.length;
        };
        if (!await look('')) {
          const until = Date.now() + 6000;
          let all = false;
          while (!all && Date.now() < until) {
            step = 'pressing what is on it';
            all = await PW.run(browser.cdp, sessionId, PRESS, until - Date.now()).catch(() => null);
            if (all === null) await open(300); // that press led away from the page
          }
          pressed += await PW.run(browser.cdp, sessionId, () => JSON.parse(sessionStorage.__pressed || '[]').length);
          await look(', after the presses');
        }
      };
      // A page that stops answering would keep the whole walk waiting for ever: it is named, its tab goes, and the walk goes on.
      const late = new Promise((_, no) => { stop = setTimeout(() => no(new Error(`it did not answer any more within ${PAGE_LIMIT / 60000} minutes, while ${step}`)), PAGE_LIMIT); });
      try { await Promise.race([walk(), late]); } catch (e) { wrong.push(`${name}: ${e.message}`); }
      clearTimeout(stop);
      took.push([name, Date.now() - began]);
      await browser.cdp('Target.disposeBrowserContext', { browserContextId }).catch(() => {});
    }
  };
  await Promise.all([1, 2, 3].map(walker));
  await browser.close();
  server.close();
  console.log(`# ${PAGES.length} pages, ${pressed} things pressed; the longest: ${took.sort((a, b) => b[1] - a[1]).slice(0, 4).map(([name, ms]) => `${name} ${Math.round(ms / 1000)} s`).join(', ')}`);
  assert.deepStrictEqual(wrong.concat(whole.map((w) => 'the whole list was read for ' + w)), []);
  assert.ok(ONLY.length || pressed > 500, `only ${pressed} things were pressed: the walk no longer reaches the pages`);
});

test('a page\'s own list stays small', () => {
  const heavy = [];
  let sum = 0;
  for (const [name, file] of PAGES) {
    const kb = zlib.gzipSync(LISTS.english(words, name, file)).length / 1024;
    sum += kb;
    if (kb > 85) heavy.push(`${name}: ${Math.round(kb)} KB (node scripts/page-words.js --why ${name} says what fills it)`);
  }
  assert.deepStrictEqual(heavy, []);
  assert.ok(ONLY.length || sum / PAGES.length < 28, `${Math.round(sum / PAGES.length)} KB for the middle page, 23 when the lists were made`);
});

test('in another language: the same words, and only those that still fit the English', () => {
  const at = Object.keys(LISTS.pages()).includes('donate') ? 'donate' : PAGES[0][0];
  const own = JSON.parse(LISTS.answer(`/shared/words/es/${at}.json`)), all = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'es.json'), 'utf8'));
  const { current } = require('../../web/shared/i18n.js'), fits = current(all, words.en), list = words.of(LISTS.pages()[at]).keys;
  let n = 0;
  const get = (of, key) => key.split('.').reduce((o, k) => (o && typeof o === 'object' ? o[k] : undefined), of);
  for (const key of list) {
    const want = get(fits, key);
    if (typeof want === 'string') n++;
    assert.strictEqual(get(own, key), typeof want === 'string' ? want : undefined, key);
  }
  assert.ok(n > 100, `${n} words in Spanish`);
  assert.strictEqual(LISTS.answer('/shared/words/en/no-such-page.js'), null);
  assert.strictEqual(LISTS.answer('/shared/words/xx/donate.json'), null);
});

/** i18n.js as a page's own script runs it: `files` is what the server has, `lang` what the person chose. Returns i18n and what it read. */
function page(files, lang, before = {}) {
  const vm = require('node:vm'), asked = [];
  const ctx = {
    console, localStorage: { getItem: (k) => (k === 'humanity_language' ? lang : null), setItem() {} }, CustomEvent: function () {},
    document: { currentScript: {}, documentElement: { setAttribute() {}, style: {} }, querySelectorAll: () => [], addEventListener() {}, readyState: 'complete' },
    fetch: async (at) => { asked.push(at); const text = files[at.split('?')[0]]; return { ok: text !== undefined, json: async () => JSON.parse(text) }; },
    XMLHttpRequest: function () {
      this.open = (_how, at, later) => { assert.strictEqual(later, false); this.at = at; };
      this.send = () => { asked.push(this.at); const text = files[this.at.split('?')[0]]; this.status = text === undefined ? 404 : 200; this.responseText = text; };
    },
    dispatchEvent() {}, addEventListener() {}, navigator: { language: 'en' }, ...before,
  };
  ctx.window = ctx;
  vm.createContext(ctx);
  vm.runInContext(fs.readFileSync(path.join(ROOT, 'web', 'shared', 'i18n.js'), 'utf8'), ctx);
  return { i18n: ctx.i18n, asked };
}
const WHOLE = { '/shared/i18n-en.js': fs.readFileSync(path.join(ROOT, 'web', 'shared', 'i18n-en.js'), 'utf8'), '/data/i18n/es.json': fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'es.json'), 'utf8') };
const SHORT = { HOS_I18N_PAGE: { name: 'p', all: ['common.close'] }, HOS_I18N_EN: { common: { close: 'Close' } } };

test('a page whose list has the word reads nothing more', () => {
  const { i18n, asked } = page(WHOLE, 'en', SHORT);
  assert.strictEqual(i18n.t('common.close'), 'Close');
  assert.strictEqual(i18n.has('common.close_nothing'), false, 'a key under a beginning the list has whole does not exist');
  assert.deepStrictEqual(asked, []);
});

test('a word the list lacks: the whole list is read, once, and the word is there, never its key', () => {
  const { i18n, asked } = page(WHOLE, 'en', SHORT);
  assert.strictEqual(i18n.t('common.cancel'), en['common.cancel']);
  assert.strictEqual(i18n.t('no.such.word'), 'no.such.word');
  assert.strictEqual(i18n.has('no.such.word'), false);
  assert.deepStrictEqual(asked, ['/shared/i18n-en.js?for=common.cancel']);
  assert.ok(i18n.languages().length > 5, 'the languages come with it');
});

test('the same in Spanish: its own short list first, and the whole Spanish only for a word that lacks', () => {
  const { i18n, asked } = page({ ...WHOLE, '/shared/words/es/p.json': '{"common":{"close":"Cerrar"}}' }, 'es', SHORT);
  assert.strictEqual(i18n.t('common.close'), 'Cerrar');
  assert.deepStrictEqual(asked, ['/shared/words/es/p.json']);
  const all = JSON.parse(WHOLE['/data/i18n/es.json']);
  assert.strictEqual(i18n.t('common.cancel'), all.common.cancel);
  assert.deepStrictEqual(asked.slice(1), ['/shared/i18n-en.js?for=common.cancel', '/data/i18n/es.json']);
});

test('a server without the lists, also one that answers a page where a file is missing: every word is there', () => {
  for (const missing of [{}, { '/shared/words/es/p.json': '<!DOCTYPE html>' }]) {
    const plain = page({ ...WHOLE, ...missing }, 'en');
    assert.strictEqual(plain.i18n.t('common.close'), en['common.close']);
    const spanish = page({ ...WHOLE, ...missing }, 'es');
    assert.notStrictEqual(spanish.i18n.t('common.close'), en['common.close']);
    const half = page({ ...WHOLE, ...missing }, 'es', SHORT);
    assert.strictEqual(half.i18n.t('common.close'), spanish.i18n.t('common.close'), 'English came, Spanish did not: the whole Spanish');
  }
});
