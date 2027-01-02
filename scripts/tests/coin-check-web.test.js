// Check a coin on the website (docs/design/coin-check.md): what the server says about a
// coin is all shown, in words, as text and nothing else, and what was not read is said to be so.
// Run: node --test scripts/tests/coin-check-web.test.js
//
// The bar on the Donate page (coin-check.js) and the drawing (coin-facts.js) run as they are served, with the real words,
// over a stand-in page and server. The reports are those the desktop's test draws too
// (src/gui/pages/coin_check_tests.rs); the decoder's own test holds them to what it says of the saved
// accounts. HOS_WEB_DIR points it at another copy of web/. Seen red 2026-12-22 with each of 23 parts of the
// page and the drawing taken out of such a copy, and 2026-12-23 with each of 32 parts of the example,
// of the price's time and address, and of reading a coin again.
'use strict';

const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const SYSTEM = '1'.repeat(32); // an address that is no coin

const REPORTS = path.join(ROOT, 'tests', 'fixtures', 'coins', 'reports');
const report = (name) => JSON.parse(fs.readFileSync(path.join(REPORTS, name), 'utf8'));
const HOS = 'AzcCv3gSfkBag43jLMsfXEv3UiHy9BDFnVDPMFVGpump';
const KNOWN = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'coins', 'known_programs.json'), 'utf8'));
const WORDS = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
const say = (key, vars = {}) => key.split('.').reduce((o, k) => o[k], WORDS)
  .replace(/\{\{(\w+)\}\}/g, (_, gap) => vars[gap]).replace(/\[\[([^\]]+)\]\]/g, '$1');

/** An element with only what the page uses. `innerHTML` is not there to be used. */
class El {
  constructor(tag) { Object.assign(this, { tag, children: [], text: '', className: '', style: {}, value: '', disabled: false, dataset: {}, attributes: {}, on: {} }); this.classes = new Set(); }
  get tagName() { return this.tag; }
  get previousElementSibling() { return this.parentNode.children[this.parentNode.children.indexOf(this) - 1]; }
  get classList() { return { toggle: (c, on) => (on ? this.classes.add(c) : this.classes.delete(c)) }; }
  get textContent() { return this.text; }
  set textContent(text) { this.text = String(text); this.children = []; }
  set innerHTML(_) { throw new Error('markup made from what a server said'); }
  appendChild(el) { this.children.push(el); el.parentNode = this; }
  replaceChildren(...els) { this.children = []; els.forEach((el) => this.appendChild(el)); }
  replaceWith(el) { this.parentNode.children.splice(this.parentNode.children.indexOf(this), 1, el); el.parentNode = this.parentNode; }
  querySelector() { return new El('any'); }
  addEventListener(name, f) { this.on[name] = f; }
  setAttribute(name, value) { this.attributes[name] = value; }
  focus() { this.focused = true; }
  select() { [this.selectionStart, this.selectionEnd] = [0, this.value.length]; }
  /** Every text in it, from the top. */
  lines() { return [this.text, ...this.children.flatMap((c) => c.lines())].filter(Boolean); }
}

/**
 * The Donate page with the bar pressed, unless `closed`; `answer(body)` is the server, whose data names
 * `example` as the coin the checker opens on. `known` is asked for that data file when it is given.
 */
async function open(answer, { example = '', closed = false, known = async () => ({ ...KNOWN, example }) } = {}) {
  const els = {};
  const page = fs.readFileSync(path.join(WEB, 'pages', 'donate.html'), 'utf8');
  const el = (id) => {
    if (els[id]) return els[id];
    els[id] = new El(id);
    if (new RegExp(`<[^>]* id="${id}"[^>]* style="display:none"`).test(page)) els[id].style.display = 'none';
    return els[id];
  };
  el('coin-check').hidden = /id="coin-check" hidden/.test(page);
  const asked = [], copied = [], on = {}, past = [];
  let start;
  // A clock the test moves: what waits a second or more waits for that.
  let now = Date.now(), waits = [];
  const window = {
    console: { log() {}, warn() {}, error() {} }, AbortSignal,
    navigator: { language: 'en', clipboard: { writeText: async (text) => { copied.push(text); } } },
    Date: class extends Date { static now() { return now; } },
    setTimeout: (f, ms) => { if (ms < 1000) return setTimeout(f, ms); const one = { f, at: now + ms }; waits.push(one); return one; },
    clearTimeout: (one) => { waits = waits.filter((w) => w !== one); },
    localStorage: { getItem: () => null, setItem() {} },
    document: {
      getElementById: el, createElement: (tag) => new El(tag), hidden: false, addEventListener: (name, f) => { if (name === 'DOMContentLoaded') start = f; else on[name] = f; },
      querySelectorAll: () => [], querySelector: () => null, documentElement: new El('html'),
    },
    dispatchEvent() {}, addEventListener() {}, CustomEvent: class {},
    // What the coin traded for is a part of its own (coin-prices.js, held by coin-prices-web.test.js).
    CoinPrices: { show: (place, coin) => past.push([place, coin]) },
    fetch: async (url, init) => {
      if (url === '/data/coins/known_programs.json') { const file = await known(); return { ok: !!file, json: async () => file }; }
      asked.push([url, JSON.parse(init.body)]);
      const got = await answer(JSON.parse(init.body));
      return { ok: got.status === 200, status: got.status, json: async () => JSON.parse(got.body) };
    },
  };
  window.window = window;
  vm.createContext(window);
  for (const file of ['shared/i18n-en.js', 'shared/i18n.js', 'shared/coin-facts.js', 'shared/coin-check.js']) {
    vm.runInContext(fs.readFileSync(path.join(WEB, file), 'utf8'), window, { filename: file });
  }
  await window.i18n.load('en');
  await start();
  const press = async () => { el('coin-bar').on.click(); await settle(); };
  const settle = () => new Promise((done) => { setTimeout(done, 10); });
  const check = async (address) => {
    el('coin-address').value = address;
    el('coin-form').on.submit({ preventDefault() {} });
    await settle();
  };
  const shown = () => (el('coin-told').style.display === 'none' ? [] : el('coin-report').lines());
  await settle();
  if (!closed) await press();
  const seen = (id) => el(id).style.display !== 'none';
  const later = async (seconds) => {
    now += seconds * 1000;
    const due = waits.filter((w) => w.at <= now);
    waits = waits.filter((w) => w.at > now);
    due.forEach((w) => w.f());
    await settle();
  };
  const hide = async (hidden) => { window.document.hidden = hidden; on.visibilitychange(); await settle(); };
  return { el, asked, past, copied, later, hide, check, shown, settle, seen, document: window.document, why: () => el('coin-why').text, press };
}

const answering = (result) => async () => ({ status: 200, body: JSON.stringify({ result }) });

test('everything the server says of a coin is shown, in its order, with the notice first and the limits last', async () => {
  for (const [name, address] of [['pump-fee-to-github.json', HOS], ['dollar-newer.json', '2b1kV6DkPAnxd5ixfnxCpjxmKwqjjaYmCZfHsFu24GXo']]) {
    const told = report(name);
    const p = await open(answering(told));
    assert.deepStrictEqual([p.el('coin-check').hidden, p.el('coin-bar').attributes['aria-expanded']], [false, 'true']);
    await p.check(` ${address}\n`);
    assert.deepStrictEqual(p.asked, [['/api/v2/coin/check', { address }]], 'the address, and nothing about who asks');
    const known = { all: [], part: [say('coin_check.part_known')], no: [say('coin_check.not_known')] };
    const time = new Date(told.read_at).toLocaleString();
    const sentence = (s) => say(s.say, { time, ...s.with });
    const address_ = (written) => (written ? [written, say('common.copy')] : []);
    assert.deepStrictEqual(p.shown(), [
      ...(told.notice ? [sentence(told.notice)] : []),
      told.ticker,
      say('coin_check.checked', { address }),
      ...told.answers.flatMap((a) => [sentence(a.ask), ...known[a.known], ...[a.answer, a.rows || []].flat().map(sentence), ...address_(a.look_up), ...[a.after || [], a.means].flat().map(sentence)]),
      say('coin_check.read_at', { time }),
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
  told.answers[1].rows = [{ say: 'common.copy' }]; // another page's words are not the checker's to say
  const p = await open(answering(told));
  await p.check(HOS);
  const count = (words) => p.shown().filter((line) => line === words).length;
  assert.deepStrictEqual([count(say('coin_check.not_known')), count(say('coin_check.newer')), count(say('common.copy'))], [1, 2, 0]);
});

test('a name made of markup is shown as the letters it is', async () => {
  const told = report('pump-fee-to-github.json');
  told.answers[0].answer[0].with.name = '<img src=x onerror=alert(1)>';
  const p = await open(answering(told));
  told.ticker = '"$<b>x</b>"';
  await p.check(HOS); // El throws at innerHTML
  assert.strictEqual(p.shown()[1], '"$<b>x</b>"');
  assert.ok(p.shown()[4].includes('"<img src=x onerror=alert(1)>"'), p.shown()[4]);
});

test('why nothing was checked is said, for each way there can be no answer', async () => {
  let next;
  const p = await open(async () => { if (!next) throw new TypeError('Failed to fetch'); return next; });
  for (const pasted of ['', 'not an address', '5'.repeat(88)]) {
    await p.check(pasted);
    assert.strictEqual(p.why(), say('coin_check.not_address'));
  }
  assert.deepStrictEqual(p.asked, [], 'what is no address, a key pasted by mistake, never leaves the page');
  const other = JSON.stringify({ result: { ...report('pump-fee-to-github.json'), address: SYSTEM } });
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

test('one coin at a time, the last one asked about, and no earlier answer beside a later question', async () => {
  const answers = [];
  const p = await open(() => new Promise((done) => { answers.push(done); }));
  const answer = (n, result) => { answers[n]({ status: 200, body: JSON.stringify({ result }) }); return p.settle(); };
  await p.check(HOS);
  assert.strictEqual(p.why(), say('coin_check.checking'));
  await p.check(HOS);
  assert.strictEqual(p.asked.length, 1, 'a second press asks nothing twice');
  await p.check(SYSTEM);
  assert.strictEqual(p.asked.length, 2, 'another coin need not wait for the first');
  await answer(0, report('pump-fee-to-github.json'));
  assert.deepStrictEqual([p.why(), p.shown()], [say('coin_check.checking'), []], 'the first answer is not the one waited for');
  await answer(1, { address: SYSTEM, answers: [], read_at: 1 });
  assert.strictEqual(p.shown()[0], say('coin_check.checked', { address: SYSTEM }));
  await p.check(HOS);
  assert.deepStrictEqual([p.why(), p.shown()], [say('coin_check.checking'), []]);
});

test('the checker opens on the example, says that it is one, and has its answers at once', async () => {
  const told = report('pump-fee-to-github.json');
  const p = await open(answering(told), { example: HOS });
  assert.deepStrictEqual(p.asked.map((a) => a[1].address), [HOS]);
  assert.strictEqual(p.el('coin-address').value, HOS);
  assert.deepStrictEqual([p.seen('coin-example'), p.seen('coin-example-told')], [true, true]);
  assert.deepStrictEqual([p.el('coin-line').text, p.el('coin-line').attributes['data-i18n']], [say('coin_check.maker_example'), 'coin_check.maker_example']);
  assert.deepStrictEqual(p.shown().slice(0, 3), [say(told.notice.say), '$HOS', say('coin_check.checked', { address: HOS })], 'its notice first, on the first look');
  // Another coin: its answers take the place of the example's, and nothing calls it one.
  p.el('coin-another').on.click();
  assert.deepStrictEqual([p.el('coin-address').value, p.el('coin-address').focused, p.seen('coin-example')], ['', true, false]);
  assert.ok(p.shown().length > 10, 'the answers stay until another coin is checked');
  await p.check(SYSTEM);
  assert.strictEqual(p.why(), say('coin_check.not_here'), 'this server answers about one coin only');
  const other = await open(async (body) => ({ status: 200, body: JSON.stringify({ result: { ...told, notice: undefined, address: body.address } }) }), { example: HOS });
  await other.check(SYSTEM);
  assert.deepStrictEqual([other.seen('coin-example'), other.seen('coin-example-told'), other.shown()[1]], [false, false, say('coin_check.checked', { address: SYSTEM })]);
});

test('a server that names no example has an empty box and asks nothing, and another example is not called HOS', async () => {
  for (const named of [{ example: '' }, { example: 'AzcCv3' }, { known: async () => null }, { known: async () => ({}) }]) {
    const p = await open(answering(null), named);
    assert.deepStrictEqual([p.asked, p.el('coin-address').value, p.why(), p.seen('coin-example')], [[], '', '', false]);
    assert.ok([undefined, 'coin_check.maker'].includes(p.el('coin-line').attributes['data-i18n']));
  }
  const p = await open(answering({ address: SYSTEM, answers: [], read_at: 1 }), { example: SYSTEM });
  assert.deepStrictEqual([p.asked.length, p.seen('coin-example'), p.el('coin-line').text], [1, true, say('coin_check.maker')]);
});

test('opening the page asks nothing about a coin: pressing the bar does', async () => {
  const p = await open(answering(report('pump-fee-to-github.json')), { example: HOS, closed: true });
  assert.deepStrictEqual([p.asked, p.el('coin-address').value, p.el('coin-check').hidden], [[], '', true]);
  await p.press();
  await p.press();
  assert.deepStrictEqual([p.el('coin-check').hidden, p.el('coin-bar').attributes['aria-expanded']], [true, 'false']);
  await p.press();
  assert.deepStrictEqual([p.asked.length, p.el('coin-address').value], [1, HOS], 'once, and what is there is not asked for again');
});

test('the example never takes the place of what somebody typed', async () => {
  let file;
  const p = await open(answering(report('pump-fee-to-github.json')), { known: () => new Promise((done) => { file = done; }) });
  p.el('coin-address').value = 'So1111'; // typed before the example is there
  file({ ...KNOWN, example: HOS });
  await p.settle();
  assert.deepStrictEqual([p.el('coin-address').value, p.asked], ['So1111', []]);
  await p.press();
  await p.press();
  assert.deepStrictEqual([p.el('coin-address').value, p.asked], ['So1111', []]);
  const emptied = await open(answering(report('pump-fee-to-github.json')), { example: HOS });
  emptied.el('coin-another').on.click();
  await emptied.press();
  await emptied.press();
  assert.deepStrictEqual([emptied.el('coin-address').value, emptied.asked.length], ['', 1], 'nor of a box somebody emptied');
});

test('an example that could not be read says so beside its address, and is asked for again', async () => {
  let next = { status: 502, body: '{"error":"solana_unreachable"}' };
  const p = await open(async () => next, { example: HOS });
  assert.deepStrictEqual([p.el('coin-address').value, p.why(), p.shown(), p.seen('coin-example')], [HOS, say('coin_check.solana_silent'), [], true]);
  next = { status: 200, body: JSON.stringify({ result: report('pump-fee-to-github.json') }) };
  await p.press();
  await p.press();
  assert.deepStrictEqual([p.asked.length, p.why(), p.shown()[1]], [2, '', '$HOS']);
  next = { status: 502, body: '{"error":"solana_unreachable"}' };
  await p.check(SYSTEM);
  p.el('coin-another').on.click();
  assert.strictEqual(p.why(), '', 'what was said of the address that is gone goes with it');
});

test('the coin shown is read again each minute while somebody can see it, and only what changed is drawn anew', async () => {
  const told = report('pump-fee-to-github.json');
  let next = told;
  const p = await open(async () => (next ? { status: 200, body: JSON.stringify({ result: next }) } : { status: 502, body: '{"error":"solana_unreachable"}' }), { example: HOS });
  const pool = told.answers.find((a) => a.look_up).look_up;
  const find = (from, text) => (from.text === text ? from : from.children.map((c) => find(c, text)).find(Boolean));
  const [notice, copy] = [say(told.notice.say), say('common.copy')].map((text) => find(p.el('coin-report'), text));
  const chart = new El('chart');
  p.past[0][0].appendChild(chart); // what coin-prices.js draws there
  p.el('coin-address').value = 'half an addr'; // being typed, and nobody's business
  await p.later(59);
  assert.strictEqual(p.asked.length, 1);
  // Its price, its time and its pool are others now.
  const at = told.read_at + 60000;
  next = JSON.parse(JSON.stringify(told).replaceAll(pool, SYSTEM));
  next.read_at = at;
  const price = next.answers.find((a) => a.look_up).answer[0].with;
  price.sol = '0.0000009';
  await p.later(1);
  assert.deepStrictEqual(p.asked.map((a) => a[1].address), [HOS, HOS]);
  const time = new Date(at).toLocaleString();
  assert.ok(p.shown().includes(say('coin_facts.price_is_dollars', price)) && p.shown().includes(say('coin_check.read_at', { time })));
  assert.ok(find(p.el('coin-report'), say(told.notice.say)) === notice && find(p.el('coin-report'), say('common.copy')) === copy, 'what did not change is the same element');
  assert.deepStrictEqual(p.past.map(([place, coin]) => [place === p.past[0][0], coin]), [[true, HOS], [true, HOS]], 'its chart is asked for again too, in its place');
  assert.ok(chart.parentNode === p.past[0][0] && p.past[0][0].children[0] === chart, 'and the report leaves it alone');
  await copy.on.click();
  assert.deepStrictEqual([p.copied, copy.text], [[SYSTEM], say('common.copied')], 'the pool it was read from last');
  await p.later(2);
  assert.deepStrictEqual([copy.text, p.el('coin-address').value, p.why()], [say('common.copy'), 'half an addr', '']);
  // Not while nobody can see it, and at once when they can again.
  await p.hide(true);
  await p.later(600);
  assert.strictEqual(p.asked.length, 2, 'a hidden page asks nothing');
  await p.hide(false);
  assert.strictEqual(p.asked.length, 3);
  await p.press();
  await p.later(600);
  assert.strictEqual(p.asked.length, 3, 'nor does a closed bar');
  await p.press();
  assert.strictEqual(p.asked.length, 4);
  assert.strictEqual(p.el('coin-fresh').text, say('coin_check.kept_fresh'));
  // What does not come is said, beside the older answers and their time, and is asked for again.
  next = null;
  await p.later(60);
  assert.deepStrictEqual([p.asked.length, p.el('coin-fresh').text], [5, say('coin_check.not_fresh', { time })]);
  assert.ok(p.shown().includes(say('coin_check.read_at', { time })));
  next = told;
  await p.later(60);
  assert.deepStrictEqual([p.asked.length, p.el('coin-fresh').text], [6, say('coin_check.kept_fresh')]);
});

test('a coin that is read again never takes the place of one asked about since', async () => {
  const answers = [];
  const p = await open(() => new Promise((done) => { answers.push(done); }));
  const answer = (n, result) => { answers[n]({ status: 200, body: JSON.stringify({ result }) }); return p.settle(); };
  await p.check(HOS);
  await answer(0, report('pump-fee-to-github.json'));
  await p.later(60);
  await p.check(SYSTEM);
  assert.deepStrictEqual([p.why(), p.shown()], [say('coin_check.checking'), []]);
  await answer(2, { address: SYSTEM, answers: [], read_at: 1 });
  await answer(1, report('pump-fee-to-github.json')); // too late
  assert.strictEqual(p.shown()[0], say('coin_check.checked', { address: SYSTEM }));
});

test('an account leads to the coin it holds by one press', async () => {
  const told = { address: SYSTEM, answers: [], read_at: 1, instead: HOS };
  const p = await open(answering(told));
  await p.check(SYSTEM);
  assert.strictEqual(p.el('coin-instead').style.display, '');
  p.el('coin-instead').on.click();
  await p.settle();
  assert.deepStrictEqual(p.asked.map((a) => a[1].address), [SYSTEM, HOS]);
  const plain = await open(answering(report('pump-fee-to-github.json')));
  await plain.check(HOS);
  assert.strictEqual(plain.el('coin-instead').style.display, 'none');
});

test('the press that enters the box selects the whole address, and the next puts the caret there', async () => {
  const p = await open(answering(report('pump-fee-to-github.json')), { example: HOS });
  const box = p.el('coin-address');
  const press = (from, to) => { box.on.pointerdown(); p.document.activeElement = box; [box.selectionStart, box.selectionEnd] = [from, to]; box.on.click(); return [box.selectionStart, box.selectionEnd]; };
  assert.deepStrictEqual(press(7, 7), [0, HOS.length]);
  assert.deepStrictEqual(press(7, 7), [7, 7]);
  p.document.activeElement = null;
  assert.deepStrictEqual(press(3, 9), [3, 9], 'what was dragged over stays');
});

test('the drawing names no coin, writes no colour and offers no trade', () => {
  const read = (file) => fs.readFileSync(path.join(WEB, file), 'utf8');
  const [js, css] = [read('shared/coin-facts.js'), read('shared/coin-facts.css')];
  assert.ok(!js.includes(HOS) && !/\bHOS\b/.test(js) && !read('shared/coin-check.js').includes(HOS));
  assert.ok(!/#[0-9a-f]{3,8}\b|rgba?\(|--(success|danger|warning|accent)/i.test(css.replace(/\/\*[\s\S]*?\*\//g, '')));
  const panel = read('pages/donate.html').split('id="check-a-coin"')[1].split('</section>')[0];
  assert.deepStrictEqual([...panel.matchAll(/href="([^"]*)"/g)].map((m) => m[1]), ['/bugs'], 'no door out but the one for a wrong answer');
});
