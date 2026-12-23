// The website's coin checker (docs/design/wallet.md, "Checking a coin"): what the server says about a
// coin is all shown, in words, as text and nothing else, and what was not read is said to be so.
// Run: node --test scripts/tests/coin-check-web.test.js
//
// The page (wallet-app.js) and the drawing (coin-facts.js) run as they are served, with the real words,
// over a stand-in page and server. The reports are those the desktop's test draws too
// (src/gui/pages/coin_check_tests.rs); the decoder's own test holds them to what it says of the saved
// accounts. HOS_WEB_DIR points it at another copy of web/. Seen red 2026-12-22 with each of 23 parts of the
// page and the drawing taken out of such a copy.
'use strict';

const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const H = require('./wallet-harness.js');

const REPORTS = path.join(H.ROOT, 'tests', 'fixtures', 'coins', 'reports');
const report = (name) => JSON.parse(fs.readFileSync(path.join(REPORTS, name), 'utf8'));
const HOS = 'AzcCv3gSfkBag43jLMsfXEv3UiHy9BDFnVDPMFVGpump';
const WORDS = JSON.parse(fs.readFileSync(path.join(H.ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
const say = (key, vars = {}) => key.split('.').reduce((o, k) => o[k], WORDS)
  .replace(/\{\{(\w+)\}\}/g, (_, gap) => vars[gap]).replace(/\[\[([^\]]+)\]\]/g, '$1');

/** An element with only what the page uses. `innerHTML` is not there to be used. */
class El {
  constructor(tag) { Object.assign(this, { tag, children: [], text: '', className: '', style: {}, value: '', disabled: false, dataset: {}, on: {} }); this.classes = new Set(); }
  get classList() { return { toggle: (c, on) => (on ? this.classes.add(c) : this.classes.delete(c)) }; }
  get textContent() { return this.text; }
  set textContent(text) { this.text = String(text); this.children = []; }
  set innerHTML(_) { throw new Error('markup made from what a server said'); }
  appendChild(el) { this.children.push(el); }
  replaceChildren(...els) { this.children = els; }
  querySelector() { return new El('any'); }
  addEventListener(name, f) { this.on[name] = f; }
  setAttribute() {}
  /** Every text in it, from the top. */
  lines() { return [this.text, ...this.children.flatMap((c) => c.lines())].filter(Boolean); }
}

/** The Wallet page opened by somebody with no wallet; `answer(body)` is the server. */
async function open(answer) {
  const els = {};
  const el = (id) => els[id] || (els[id] = new El(id));
  const tabs = ['tab-overview', 'tab-check'].map((id) => Object.assign(el(id), { id }));
  const asked = [];
  let start;
  const window = {
    console: { log() {}, warn() {}, error() {} }, navigator: { language: 'en' }, AbortSignal, Date, setTimeout,
    localStorage: { getItem: () => null, setItem() {} }, HosWallet: {}, getPqRecoverySeed: async () => null,
    document: {
      getElementById: el, createElement: (tag) => new El(tag), addEventListener: (name, f) => { if (name === 'DOMContentLoaded') start = f; },
      querySelectorAll: (q) => (q === '.tab-panel' ? tabs : []), querySelector: () => null, documentElement: new El('html'),
    },
    dispatchEvent() {}, addEventListener() {}, CustomEvent: class {},
    fetch: async (url, init) => {
      asked.push([url, JSON.parse(init.body)]);
      const got = await answer(JSON.parse(init.body));
      return { ok: got.status === 200, status: got.status, json: async () => JSON.parse(got.body) };
    },
  };
  window.window = window;
  vm.createContext(window);
  for (const file of ['shared/i18n-en.js', 'shared/i18n.js', 'shared/coin-facts.js', 'pages/wallet-app.js']) {
    vm.runInContext(fs.readFileSync(path.join(H.WEB, file), 'utf8'), window, { filename: file });
  }
  await window.i18n.load('en');
  await start();
  const settle = () => new Promise((done) => { setTimeout(done, 10); });
  const check = async (address) => {
    el('coin-address').value = address;
    el('coin-form').on.submit({ preventDefault() {} });
    await settle();
  };
  const shown = () => (el('coin-told').style.display === 'none' ? [] : el('coin-report').lines());
  return { el, asked, check, shown, settle, why: () => el('coin-why').text, tabs };
}

const answering = (result) => async () => ({ status: 200, body: JSON.stringify({ result }) });

test('everything the server says of a coin is shown, in its order, with the notice first and the limits last', async () => {
  for (const [name, address] of [['pump-fee-to-github.json', HOS], ['dollar-newer.json', '2b1kV6DkPAnxd5ixfnxCpjxmKwqjjaYmCZfHsFu24GXo']]) {
    const told = report(name);
    const p = await open(answering(told));
    assert.ok(p.tabs[1].classes.has('active'), 'the checker is there for somebody without a wallet');
    await p.check(` ${address}\n`);
    assert.deepStrictEqual(p.asked, [['/api/v2/solana/read', { network: 'mainnet', ask: { coin: { address } } }]], 'the address, and nothing about who asks');
    const known = { all: [], part: [say('coin_check.part_known')], no: [say('coin_check.not_known')] };
    const sentence = (s) => say(s.say, s.with);
    assert.deepStrictEqual(p.shown(), [
      ...(told.notice ? [sentence(told.notice)] : []),
      say('coin_check.checked', { address }),
      ...told.answers.flatMap((a) => [sentence(a.ask), ...known[a.known], ...[a.answer, a.rows || [], a.after || [], a.means].flat().map(sentence)]),
      say('coin_check.read_at', { time: new Date(told.read_at).toLocaleString() }),
      say('coin_check.limits'),
    ]);
    assert.ok(!p.shown().join(' ').includes('undefined'));
    assert.strictEqual(p.why(), '');
  }
});

test('a gap is shown as a gap: not known, and words this page does not have', async () => {
  const told = report('pump-fee-to-github.json');
  told.answers = told.answers.slice(0, 2);
  Object.assign(told.answers[0], { known: 'no', answer: [{ say: 'coin_facts.of_a_later_day' }] });
  told.answers[1].rows = [{ say: 'wallet.confirmed' }]; // another page's words are not the checker's to say
  const p = await open(answering(told));
  await p.check(HOS);
  const count = (words) => p.shown().filter((line) => line === words).length;
  assert.deepStrictEqual([count(say('coin_check.not_known')), count(say('coin_check.newer')), count(say('wallet.confirmed'))], [1, 2, 0]);
});

test('a name made of markup is shown as the letters it is', async () => {
  const told = report('pump-fee-to-github.json');
  told.answers[0].answer[0].with.name = '<img src=x onerror=alert(1)>';
  const p = await open(answering(told));
  await p.check(HOS); // El throws at innerHTML
  assert.ok(p.shown()[3].includes('"<img src=x onerror=alert(1)>"'), p.shown()[3]);
});

test('why nothing was checked is said, for each way there can be no answer', async () => {
  let next;
  const p = await open(async () => { if (!next) throw new TypeError('Failed to fetch'); return next; });
  for (const pasted of ['', 'not an address', '5'.repeat(88)]) {
    await p.check(pasted);
    assert.strictEqual(p.why(), say('coin_check.not_address'));
  }
  assert.deepStrictEqual(p.asked, [], 'what is no address, a key pasted by mistake, never leaves the page');
  const other = JSON.stringify({ result: { ...report('pump-fee-to-github.json'), address: H.SYSTEM } });
  for (const [status, body, key] of [
    [403, '{"error":"feature_disabled"}', 'off'], [400, '{"error":"bad_question"}', 'not_address'], [429, 'Too Many Requests', 'too_many'],
    [502, '{"error":"solana_unreachable"}', 'solana_silent'], [422, '{"error":"solana_refused"}', 'solana_silent'],
    [422, 'unknown variant `coin`', 'not_here'], [404, '', 'not_here'], [502, '<html>', 'unreachable'], [200, other, 'not_here'],
  ]) {
    next = { status, body };
    await p.check(HOS);
    assert.deepStrictEqual([p.why(), p.shown()], [say('coin_check.' + key), []], `${status} ${body.slice(0, 40)}`);
  }
  next = null;
  await p.check(HOS);
  assert.strictEqual(p.why(), say('coin_check.unreachable'));
});

test('one coin at a time, and an earlier answer does not stand beside a later question', async () => {
  let answer;
  const p = await open(() => new Promise((done) => { answer = done; }));
  await p.check(HOS);
  assert.strictEqual(p.why(), say('coin_check.checking'));
  await p.check(H.SYSTEM);
  assert.strictEqual(p.asked.length, 1, 'a second press waits for the first');
  answer({ status: 200, body: JSON.stringify({ result: report('pump-fee-to-github.json') }) });
  await p.settle();
  assert.ok(p.shown().length > 10);
  await p.check(H.SYSTEM);
  assert.deepStrictEqual([p.why(), p.shown()], [say('coin_check.checking'), []]);
});

test('an account leads to the coin it holds by one press', async () => {
  const told = { address: H.SYSTEM, answers: [], read_at: 1, instead: HOS };
  const p = await open(answering(told));
  await p.check(H.SYSTEM);
  assert.strictEqual(p.el('coin-instead').style.display, '');
  p.el('coin-instead').on.click();
  await p.settle();
  assert.deepStrictEqual(p.asked.map((a) => a[1].ask.coin.address), [H.SYSTEM, HOS]);
  const plain = await open(answering(report('pump-fee-to-github.json')));
  await plain.check(HOS);
  assert.strictEqual(plain.el('coin-instead').style.display, 'none');
});

test('the drawing names no coin, writes no colour and offers no trade', () => {
  const read = (file) => fs.readFileSync(path.join(H.WEB, file), 'utf8');
  const [js, css] = [read('shared/coin-facts.js'), read('shared/coin-facts.css')];
  assert.ok(!js.includes(HOS) && !/\bHOS\b/.test(js) && !read('pages/wallet-app.js').includes(HOS));
  assert.ok(!/#[0-9a-f]{3,8}\b|rgba?\(|--(success|danger|warning|accent)/i.test(css.replace(/\/\*[\s\S]*?\*\//g, '')));
  const panel = read('pages/wallet.html').split('id="tab-check"')[1].split('<!-- Receive Modal -->')[0];
  assert.deepStrictEqual([...panel.matchAll(/href="([^"]*)"/g)].map((m) => m[1]), ['/bugs'], 'no door out but the one for a wrong answer');
});
