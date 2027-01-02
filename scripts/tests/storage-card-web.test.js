// Losing a phone, said plainly (2026-12-08; gap C11 of docs/design/mobile-pilot.md).
//
// (b) When the browser will not promise to keep this site's data, the chat page says so with what
// to do (web/chat/chat-storage-card.js, shown by web/chat/crypto.js requestPersistentStorage).
// (a) The recovery phrase step in both apps says what a lost device keeps and loses, and the
// number of days it names is the relay's own default.
//
// Run: node --test scripts/tests/storage-card-web.test.js
//
// Red first, 2026-12-08, each by breaking the code and watching the named assertion fail:
//  1: storageCardWanted returning true when granted ("a browser that promised: no card");
//  2: requestPersistentStorage without its HosStorageCard.show call ("a refusal is shown");
//  3: the close button's setItem removed ("Got it is remembered in this browser");
//  4: the default days in src/relay/storage/server_settings.rs changed to 31 ("the words name the
//     relay's own default").

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const read = (p) => fs.readFileSync(path.join(WEB, p), 'utf8').replace(/\r\n/g, '\n');
const en = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
const words = (key) => key.split('.').reduce((o, k) => (o && typeof o === 'object' ? o[k] : undefined), en);

/** A function sliced out of a script as it is, from `function name(` (or `async function`) to its
 *  closing brace. */
function sliceFunction(src, name) {
  const re = new RegExp('(async )?function ' + name + '\\(');
  const m = re.exec(src);
  assert.ok(m, name + ' is in the script');
  let depth = 0;
  for (let i = src.indexOf('{', m.index); i < src.length; i++) {
    if (src[i] === '{') depth++;
    if (src[i] === '}' && --depth === 0) return src.slice(m.index, i + 1);
  }
  throw new Error('unbalanced ' + name);
}

/** The smallest page the card needs: elements that hold children, attributes and listeners. */
function page() {
  const byId = {};
  function el(tag) {
    const e = {
      tagName: tag, children: [], attrs: {}, listeners: {}, textContent: '', parentNode: null,
      set id(v) { this._id = v; byId[v] = this; }, get id() { return this._id; },
      appendChild(c) { c.parentNode = this; this.children.push(c); if (c._id) byId[c._id] = c; return c; },
      insertBefore(c, ref) { c.parentNode = this; this.children.splice(this.children.indexOf(ref), 0, c); if (c._id) byId[c._id] = c; return c; },
      setAttribute(k, v) { this.attrs[k] = String(v); },
      addEventListener(k, f) { this.listeners[k] = f; },
      remove() { const p = this.parentNode; if (p) p.children.splice(p.children.indexOf(this), 1); if (this._id) delete byId[this._id]; },
    };
    return e;
  }
  const main = el('main');
  const messages = el('div');
  messages.id = 'messages';
  main.appendChild(messages);
  const document = { createElement: el, getElementById: (id) => byId[id] || null };
  return { document, main };
}

function loadCard(store) {
  const { document, main } = page();
  const window = { i18n: { t: (k) => words(k) || k }, localStorage: store };
  const ctx = { window, document };
  vm.createContext(ctx);
  vm.runInContext(read('chat/chat-storage-card.js'), ctx);
  return { card: window.HosStorageCard, document, main };
}

function memoryStore() {
  const m = {};
  return { getItem: (k) => (k in m ? m[k] : null), setItem: (k, v) => { m[k] = String(v); }, m };
}

test('the card is wanted unless the browser promised or the person dismissed it', () => {
  const { card } = loadCard(memoryStore());
  const store = (v) => ({ getItem: () => v });
  assert.strictEqual(card.wanted(true, store(null)), false, 'a browser that promised: no card');
  assert.strictEqual(card.wanted(false, store(null)), true, 'a refusal: the card');
  assert.strictEqual(card.wanted(undefined, store(null)), true, 'a browser that cannot be asked has not promised either');
  assert.strictEqual(card.wanted(false, store('1')), false, 'dismissed in this browser: no card');
  assert.strictEqual(card.wanted(false, { getItem: () => { throw new Error('private'); } }), true, 'storage that throws still shows it');
  assert.strictEqual(card.wanted(false, null), true, 'no storage at all still shows it');
});

test('a refusal is shown, a promise is not, and a browser with no way to ask counts as no promise', async () => {
  const src = read('chat/crypto.js');
  const fn = sliceFunction(src, 'requestPersistentStorage');
  async function run(navigator) {
    const shown = [];
    const ctx = { navigator, console: { log() {}, warn() {} }, window: { HosStorageCard: { show: (g) => shown.push(g) } } };
    vm.createContext(ctx);
    vm.runInContext(fn + '\nthis.requestPersistentStorage = requestPersistentStorage;', ctx);
    const got = await ctx.requestPersistentStorage();
    return { got, shown };
  }
  const refused = await run({ storage: { persist: async () => false } });
  assert.deepStrictEqual(refused, { got: false, shown: [false] }, 'a refusal is shown');
  const promised = await run({ storage: { persist: async () => true } });
  assert.deepStrictEqual(promised, { got: true, shown: [true] }, 'a promise is passed on, and the card says nothing');
  const none = await run({});
  assert.deepStrictEqual(none, { got: false, shown: [false] }, 'no way to ask: shown as not promised');
  const broken = await run({ storage: { persist: async () => { throw new Error('denied'); } } });
  assert.deepStrictEqual(broken, { got: false, shown: [false] }, 'a failed request: shown as not promised');
});

test('the card says it in plain words above the messages, once, and Got it is remembered in this browser', () => {
  const store = memoryStore();
  const { card, document, main } = loadCard(store);
  card.show(true);
  assert.strictEqual(document.getElementById('storage-card'), null, 'a promise: no card');
  card.show(false);
  card.show(false);
  const shown = main.children.filter((c) => c.id === 'storage-card');
  assert.strictEqual(shown.length, 1, 'shown once, above the messages, however often it is asked');
  assert.strictEqual(main.children[0].id, 'storage-card', 'above the messages');
  const el = shown[0];
  assert.strictEqual(el.attrs.role, 'note');
  const text = el.children.map((c) => c.textContent);
  for (const k of ['storage_card.title', 'storage_card.body', 'storage_card.help', 'storage_card.dismiss']) {
    assert.ok(words(k), k + ' is in en.json');
    assert.ok(text.includes(words(k)), k + ' is on the card');
  }
  const close = el.children.find((c) => c.tagName === 'button');
  assert.strictEqual(close.attrs['data-i18n-tip'], 'storage_card.dismiss_hint', 'the button carries its hint by key');
  assert.ok(words('storage_card.dismiss_hint'), 'the hint is in en.json');
  close.listeners.click();
  assert.strictEqual(document.getElementById('storage-card'), null, 'Got it hides it');
  assert.strictEqual(store.m.hos_storage_card, '1', 'Got it is remembered in this browser');
  card.show(false);
  assert.strictEqual(document.getElementById('storage-card'), null, 'and it does not come back');
});

test('only the chat page loads the card, before crypto.js asks', () => {
  const chat = read('chat/index.html');
  const at = (s) => chat.indexOf(s);
  assert.ok(at('src="/chat/chat-storage-card.js') > 0, 'the chat page loads it');
  assert.ok(at('src="/chat/chat-storage-card.js') < at('src="/chat/crypto.js'), 'before crypto.js');
  assert.ok(!read('pages/settings.html').includes('chat-storage-card.js'), 'Settings loads crypto.js but no card');
});

test('the words name the relay\'s own default, and say recovery phrase', () => {
  const rs = fs.readFileSync(path.join(ROOT, 'src', 'relay', 'storage', 'server_settings.rs'), 'utf8');
  const m = /fn default_dm_mailbox_ttl_days\(\) -> i64 \{ (\d+) \}/.exec(rs);
  assert.ok(m, 'the relay names its default');
  const days = m[1] + ' days';
  for (const k of ['onboarding.lost_device', 'onboarding.lost_device_web']) {
    assert.ok(words(k) && words(k).includes(days), k + ' names the relay\'s own default (' + days + ')');
  }
  for (const k of ['onboarding.lost_device', 'onboarding.lost_device_web', 'storage_card.title', 'storage_card.body', 'storage_card.help']) {
    assert.ok(!/seed phrase/i.test(words(k)), k + ' never says seed phrase');
  }
  assert.ok(/recovery phrase/.test(words('storage_card.body')), 'the card names the recovery phrase');
  const native = fs.readFileSync(path.join(ROOT, 'src', 'gui', 'pages', 'title_begin.rs'), 'utf8');
  assert.ok(native.includes('t("onboarding.lost_device")'), 'the app\'s recovery phrase step says it');
  assert.ok(read('chat/chat-onboarding.js').includes('i18n.t("onboarding.lost_device_web")'), 'the website\'s recovery phrase step says it');
});
