// The website's Donate, Organisations and Recovery look like the app's (2026-12-22,
// docs/design/web-native-parity.md, rung 4), and a form's row is one shared widget: Profile, Market and
// Organisations each had their own.
//
// Run: node --test scripts/tests/forms-look-web.test.js
//
// What it proves:
//  1. Each page is in the shared frame, on the shared widgets, with nothing bold and every control hinted.
//  2. A form's row is theme.css's, its words as wide as widgets::form_row's, on every page that has one.
//  3. On the screen Donate's title, cards, circle and buttons have the sizes and colours of
//     src/gui/pages/donate.rs, and a card is as wide as its words (its Money part: money-web.test.js).
//  4. Organisations has its buttons right of the title, and its forms are the app's rows with round choices
//     (src/gui/pages/orgs.rs).
//  5. Recovery's words are the app's (settings.recovery.*), its four cards look like it, and taking the
//     pieces back asks on a line of the page: no browser box, and nothing is sent until the red button.
//  6. A phone holds each page.
//
// 3 to 6 run the pages in a headless browser and skip, saying so, where there is none. CI has one.
// HOS_WEB_DIR points 1 and 2 at another copy of web/ (used to see them red).

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const read = (...p) => fs.readFileSync(path.join(WEB, ...p), 'utf8').replace(/\r\n/g, '\n');
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
const PAGES = ['donate', 'orgs', 'recovery'];

// Seen red 2026-12-22 on the website before it (HOS_WEB_DIR): "donate: the shared page frame".
test('each page has the shared frame and widgets, and nothing bold', () => {
  for (const p of PAGES) {
    const html = read('pages', p + '.html');
    assert.match(html, /<(main|div) (class="hos-page( dense)? column" id="page-app"|id="page-app" class="hos-page( dense)? column")/, p + ': the shared page frame');
    assert.doesNotMatch(html, /font-weight:\s*(500|600|700|800|900|bold)|<strong|<b[ >]/, p + ': nothing bold');
    for (const m of html.replace(/<!--[\s\S]*?-->/g, '').matchAll(/<(button|input|select|textarea)\b[^>]*>/g)) {
      // Or the Money part's bar, which opens what is under it (money-view.css).
      assert.match(m[0], /class="(hos-(button|text|select|check|radio)\b|money-bar")/, p + ': ' + m[0].slice(0, 90));
      assert.match(m[0], /data-i18n-tip=/, p + ' hints: ' + m[0].slice(0, 90));
    }
  }
  for (const f of ['donate-app.js', 'orgs-app.js', 'recovery-app.js']) assert.doesNotMatch(read('pages', f), /\.innerHTML|\bconfirm\(/, f + ' builds its parts and asks on the page');
});

// Seen red 2026-12-22 on the website before it (HOS_WEB_DIR): "theme.css has the form row".
test("a form's row is the shared one, its words as wide as the app's", () => {
  const wide = /const LABEL_WIDTH: f32 = ([\d.]+);/.exec(fs.readFileSync(path.join(ROOT, 'src', 'gui', 'widgets', 'form_row.rs'), 'utf8'))[1];
  const css = read('shared', 'theme.css');
  assert.ok(css.includes('.hos-form-row > label:first-child, .hos-form-row > .hos-form-words { flex: 0 0 ' + parseFloat(wide) + 'px;'), 'theme.css has the form row, its words ' + wide + ' wide');
  for (const f of fs.readdirSync(path.join(WEB, 'pages')).filter((n) => /\.(html|js)$/.test(n))) {
    assert.doesNotMatch(read('pages', f), /\b(prof-row|market-field|og-field)\b/, f + ' has its own form row');
  }
});

let server = null, browser = null, last = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

const FUNDING = {
  enabled: true,
  addresses: [{ network: 'Solana (SOL)', type: 'address', value: 'So1anaExampleAddress11111111111111111111111', label: 'Send SOL or SPL tokens' }],
};

/** `page` at `width`, its server answers the test's own. Returns run(fn, arg) in the page. */
async function open(page, width, ready) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  // One page at a time (a page behind another waits), each in a browser context of its own: storage and
  // locks are not shared, so a page still closing on a busy computer never keeps the organisations from
  // the next one. Seen red 2026-12-22 with the last page left open: "never came: the form".
  if (last) await browser.cdp('Target.disposeBrowserContext', { browserContextId: last });
  last = (await browser.cdp('Target.createBrowserContext', {})).browserContextId;
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank', browserContextId: last });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  const answers = { '/api/server-info': { name: 'Test', funding: FUNDING }, '/api/v2/recovery/asks': [] };
  const source = `(() => { const real = window.fetch, own = ${JSON.stringify(answers)}; window.sent = []; window.boxes = 0;
    window.confirm = () => { window.boxes += 1; return false; };
    window.fetch = (u, i) => { const p = new URL(u, location.href).pathname; if (i && i.method === 'POST') { window.sent.push(p); return Promise.resolve(new Response('{}', { status: 200, headers: { 'content-type': 'application/json' } })); }
      return own[p] ? Promise.resolve(new Response(JSON.stringify(own[p]), { status: 200, headers: { 'content-type': 'application/json' } })) : real(u, i); }; })()`;
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/${page}` }, sessionId);
  const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
  await run(async (sel) => {
    window.until = async (f, what) => { for (let i = 0; i < 1200; i++) { if (f()) return; await new Promise((r) => setTimeout(r, 100)); }
      throw new Error('never came: ' + what + ' in ' + document.querySelector('#page-app').innerText.slice(0, 1500).replace(/\s+/g, ' ')); };
    await until(() => document.querySelector(sel), sel);
    await document.fonts.ready;
    const probe = (css, prop) => { const p = document.createElement('p'); p.style.cssText = css; document.body.append(p); const v = getComputedStyle(p)[prop]; p.remove(); return v; };
    window.look = (s) => { const e = typeof s === 'string' ? document.querySelector(s) : s; if (!e) throw new Error('no ' + s); const c = getComputedStyle(e), r = e.getBoundingClientRect(); return { size: c.fontSize, hue: c.color, ground: c.backgroundColor, edge: c.borderTopColor, round: c.borderTopLeftRadius, wide: Math.round(r.width), tall: Math.round(r.height), left: Math.round(r.left), top: Math.round(r.top) }; };
    window.theme = () => ({
      size: Object.fromEntries(['sm', 'base', 'xl', '3xl'].map((n) => [n, probe(`font-size:var(--text-${n})`, 'fontSize')])),
      hue: Object.fromEntries(['text', 'text-secondary', 'text-muted', 'accent', 'success', 'warning', 'info', 'danger'].map((n) => [n, probe(`color:var(--${n})`, 'color')])),
    });
    window.bold = () => [...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth && e.textContent && parseInt(getComputedStyle(e).fontWeight, 10) > 400).map((e) => e.tagName + '.' + e.className);
    window.widest = () => Math.max(document.documentElement.scrollWidth, ...[...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth).map((e) => Math.ceil(e.getBoundingClientRect().right)));
    window.press = (words) => { const b = [...document.querySelectorAll('#page-app button')].find((e) => e.offsetWidth && e.textContent.trim() === words); if (!b) throw new Error('no button ' + words); b.click(); };
  }, ready);
  return run;
}

/** Donate once everything it fetches is drawn: its lists of cards, and what giving goes to. */
const DONATE_DRAWN = 'body:has(#ways-grid .donate-icon):has(#free-grid .hos-icon):has(#source-grid .donate-icon):has(#faq-list > *):has(.giving-server) .giving-amount';

// The page says what giving is for, each thing once (2027-01-01). Before, the licences came first, Patreon stood
// alone above the other three, and "not tax-deductible" was said five times.
// Seen red 2027-01-01 with Patreon's card given a row of its own: "1280: one size"; and with a card saying it too:
// "'not tax-deductible' once on the page and once in its question, the licences once", 2 for 1. And with the coin's
// address, one long word, not allowed to break: "412: nor with the questions open: 463".
test('Donate starts with what giving is for, has four equal ways, and says each thing once', { skip }, async () => {
  for (const [width, across] of [[1280, 4], [412, 2]]) {
    const d = await (await open('donate', width, DONATE_DRAWN))(() => {
      const at = (e) => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map(Math.round); };
      const ways = [...document.querySelectorAll('#ways-grid > *')], page = document.querySelector('#page-app');
      const order = ['.donate-for', '#donate-needs .hos-icon', '#ways-section', '#free-section', '#giving-steps', '#giving-wishes', '#giving-servers', '#source-grid', '#faq-section', '.donate-licence'].map((s) => at(document.querySelector(s))[1]);
      return {
        names: ways.map((w) => w.querySelector('h3').textContent), says: ways.map((w) => w.querySelector('a').getAttribute('aria-label')), at: ways.map(at), order, widest: widest(), opened: (document.querySelectorAll('.faq-item').forEach((q) => { q.open = true; }), widest()), coin: document.querySelector('.faq-item:last-child .faq-a').textContent,
        gives: ways.map((w) => at(w.querySelector('a'))[1] - at(w)[1]), links: ways.map((w) => w.querySelector('a').href), free: [...document.querySelectorAll('#free-grid > a')].map((a) => [a.getAttribute('href'), a.innerText, !!a.dataset.tipDesc]),
        tax: page.textContent.split('not tax-deductible').length - 1, folded: [...document.querySelectorAll('.faq-a')].map((a) => a.textContent).join(' ').split('not tax-deductible').length - 1, agpl: page.textContent.split('AGPL').length - 1,
        made: document.querySelector('#free-section #give-made-section h3').textContent,
      };
    });
    assert.deepEqual(d.names, ['Patreon', 'GitHub Sponsors', 'PayPal', 'Cash App'], 'the four ways, Patreon first');
    assert.deepEqual(d.says, d.names.map((n) => EN.donate.give_on.replace('{{network}}', n)), 'four buttons say Give: a screen reader hears which');
    assert.equal(new Set(d.at.map((r) => r[2] + 'x' + r[3])).size, 1, width + ': one size: ' + JSON.stringify(d.at));
    assert.deepEqual(d.at.map((r) => r[1]), d.at.map((r, i) => d.at[i - (i % across)][1]), width + ': ' + across + ' to a row: ' + JSON.stringify(d.at));
    assert.equal(new Set(d.at.map((r) => r[0])).size, across, width + ': under each other');
    assert.ok(Math.max(...d.gives) - Math.min(...d.gives) <= 1, width + ': their buttons in line: ' + d.gives);
    assert.deepEqual(d.order, [...d.order].sort((a, b) => a - b), width + ': what it is for, the ways, without money, what it goes to, the questions, the licences');
    assert.deepEqual([d.tax - d.folded, d.folded, d.agpl], [1, 1, 1], '"not tax-deductible" once on the page and once in its question, the licences once');
    assert.ok(d.free.length >= 6 && d.free.every(([href, words, hint]) => href && words.includes('\n') && hint), 'a way without money: its place, name, line and hint: ' + JSON.stringify(d.free));
    assert.equal(d.made, EN.give_made.heading, 'giving something you made is with them');
    assert.ok(d.widest <= width, width + ': nothing past the edge: ' + d.widest);
    assert.ok(d.opened <= width, width + ': nor with the questions open: ' + d.opened);
    // What the coin is, how the commission works, what holding it does not give, what can happen to the price.
    assert.deepEqual([d.coin.split('\n\n').length, /\b(he|him|his)\b/i.test(d.coin)], [4, false], 'the coin in four short paragraphs, nobody called he');
  }
});

/** Someone signed in on this browser: made-up keys, nothing kept. */
const signedIn = async () => {
  const noble = await import('/shared/vendor/noble-pq.bundle.js');
  const seed = new Uint8Array(32).fill(7), k = noble.ml_dsa65.keygen(seed);
  window.getPqRecoverySeed = async () => seed;
  window.getPqIdentity = async () => ({ dilithiumPublicHex: [...k.publicKey].map((b) => b.toString(16).padStart(2, '0')).join(''), dilithiumSecret: k.secretKey });
  window.pqSignMessage = async (key, m) => noble.ml_dsa65.sign(m, key);
  window.getPqSignedAuth = async () => ({ signed: true });
  const kept = await crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
  window.getPqOrgsKey = async () => kept;
  // Open the form to start an organisation.
  window.startOne = async () => {
    const start = document.getElementById('og-found'); // it stands by the title once you are in an organisation; what it does is the same before
    start.click(); start.click(); // two draws at once leave one page (was two forms)
    await until(() => document.querySelector('#og-view .hos-form-row'), 'the form');
    await new Promise((r) => setTimeout(r, 300));
  };
};

test("Donate's title, cards and goal have the app's sizes and colours", { skip }, async () => {
  const d = await (await open('donate', 1280, DONATE_DRAWN))(() => ({ ...theme(), title: look('.donate-hero h1'), sub: look('.donate-hero .donate-for'), head: look('.donate-section h2'), icon: look('.donate-icon'), name: look('.donate-head .donate-name, .donate-head h3'), url: look('.donate-url'), goal: look('.giving-amount'), cards: [...document.querySelectorAll('.donate-card')].filter((e) => e.offsetWidth).map((e) => look(e).wide), page: look('#page-app').wide, bold: bold() }));
  assert.ok(Math.abs(parseFloat(d.title.size) - parseFloat(d.size['3xl']) - 8) < 0.1, 'the title 8 larger than the title size');
  assert.deepEqual([d.sub.size, d.head.size, d.name.size, d.goal.size], [d.size.xl, d.size.xl, d.size.xl, d.size['3xl']], 'the sizes');
  assert.deepEqual([d.icon.wide, d.icon.tall, d.icon.round, d.icon.hue], [44, 44, '50%', 'rgb(255, 255, 255)'], 'paint_icon: a circle 44 across, its letters white');
  assert.deepEqual([d.url.hue, d.goal.hue], [d.hue.text, d.hue.accent], 'the colours');
  assert.ok(d.cards.length && Math.min(...d.cards) < d.page - 200, 'a card is as wide as its words: ' + d.cards);
  assert.deepEqual(d.bold, [], 'nothing bold');
});

test("Organisations has its buttons by the title, and the app's rows and round choices", { skip }, async () => {
  const run = await open('orgs', 1280, '.og-head');
  await run(signedIn);
  const o = await run(async () => {
    await startOne();
    document.getElementById('og-actions').hidden = false; // the two buttons by the title are there once you are in an organisation
    const rows = [...document.querySelectorAll('#og-view .hos-form-row')], words = rows.map((r) => look(r.firstElementChild)), radio = [...document.querySelectorAll('#og-view .hos-radio')];
    const send = [...document.querySelectorAll('#og-view .hos-button.primary')].pop();
    const d = { ...theme(), title: look('h1'), buttons: [...document.querySelectorAll('.og-head .hos-button')].map((e) => look(e)), head: look('#og-view h2'), words, boxes: rows.map((r) => look(r.children[1]).left), radio: look(radio[0]), names: new Set(radio.map((r) => r.name)).size, chosen: radio.map((r) => r.checked), ready: send.disabled, bold: bold(), unhinted: [...document.querySelectorAll('#page-app button, #page-app input, #page-app textarea')].filter((e) => !e.dataset.tipDesc).map((e) => e.outerHTML.slice(0, 80)) };
    radio[2].click(); d.moved = radio.map((r) => r.checked);
    return d;
  });
  // Beside the title, or in one row under it where the column has no room for both (2026-12-23: three buttons here, two in the app).
  assert.ok(o.title.size === o.size['3xl'] && o.buttons.every((b) => Math.abs(b.top - o.buttons[0].top) < 1) && (o.buttons[0].left > o.title.left + 200 || (o.buttons[0].left === o.title.left && o.buttons[0].top >= o.title.top + o.title.tall)), 'the title at the left, its buttons in one row beside it or under it: ' + JSON.stringify([o.title, o.buttons]));
  assert.deepEqual([o.head.size, o.head.hue], [o.size.xl, o.hue.accent], "a form's heading");
  assert.deepEqual([o.words.map((w) => w.wide), o.words.map((w) => w.size), new Set(o.boxes).size], [[140, 140, 140], Array(3).fill(o.size.base), 1], "form_row: the words 140 wide, the boxes in one line down");
  assert.deepEqual([o.names, o.chosen, o.moved], [1, [true, false, false], [false, false, true]], 'who sees the list: one of three round choices');
  assert.strictEqual(o.ready, true, 'Start waits for a name');
  assert.deepEqual([o.unhinted, o.bold], [[], []], 'every control hinted, nothing bold');
});

test("Recovery says the app's words, and taking the pieces back asks on the page", { skip }, async () => {
  const run = await open('recovery', 1280, '#mine-status > p');
  const out = await run(() => ({ mine: document.querySelector('#mine-status').textContent, help: document.querySelector('#help-asking').textContent, acts: look('#mine-choose').wide, cards: document.querySelectorAll('.hos-card').length, form: look('#help-code').wide }));
  assert.deepEqual([out.mine, out.help, out.acts, out.form, out.cards], [EN.recovery_page.not_signed_in, EN.recovery_page.help_not_signed_in, 0, 0, 4], 'signed out: said, with no button that does nothing');
  await run(signedIn);
  const r = await run(async () => {
    document.querySelector('#mine-again').click(); document.querySelector('#help-check').click();
    await until(() => document.querySelector('#mine-choose').offsetWidth && /No one keeps/.test(document.querySelector('#mine-status').textContent), 'my own setup');
    await until(() => document.querySelector('#help-asking > p').textContent.startsWith('Nobody'), 'who asks');
    const d = { ...theme(), title: look('h1'), head: look('#mine h2'), intro: look('.rec-second'), warn: look('.rec-warn'), help: document.querySelector('#help-asking').textContent, choose: document.querySelector('#mine-choose').textContent, go: look('#mine-choose'), sure: look('#mine-sure').tall };
    document.querySelector('#mine-withdraw').hidden = false; document.querySelector('#mine-withdraw').click();
    d.asked = [look('#mine-sure').tall > 0, document.querySelector('#mine-sure p').textContent, look('#mine-sure-yes').ground, window.boxes, window.sent.slice()];
    document.querySelector('#mine-sure-no').click(); d.kept = [look('#mine-sure').tall, window.sent.length];
    document.querySelector('#mine-withdraw').click(); document.querySelector('#mine-sure-yes').click();
    await until(() => document.querySelector('#mine-msg').textContent, 'the answer');
    d.done = [document.querySelector('#mine-msg').textContent, look('#mine-msg').hue, window.sent.slice(), look('#mine-sure').tall];
    d.bold = bold();
    return d;
  });
  const S = EN.settings.recovery;
  assert.deepEqual([r.title.size, r.head.size, r.intro.size, r.warn.hue], [r.size['3xl'], r.size.base, r.size.sm, r.hue.warning], 'the sizes');
  assert.deepEqual([r.help, r.choose, r.go.ground, r.sure], [S.nobody_asking, S.choose, r.hue.accent, 0], "the app's words, and Choose the one orange button");
  assert.deepEqual(r.asked, [true, S.take_back_warning.replace(/\[\[|\]\]/g, ''), r.hue.danger, 0, []], 'it asks on the page and sends nothing yet');
  assert.deepEqual(r.kept, [0, 0], 'Keep them closes the question');
  assert.deepEqual(r.done, [EN.settings.recovery_net.withdrawn, r.hue.success, ['/api/v2/recovery/withdraw'], 0], 'the red button takes them back, once');
  assert.deepEqual(r.bold, [], 'nothing bold');
});

test('a phone holds each page', { skip }, async () => {
  const at = { donate: DONATE_DRAWN, orgs: '.og-head', recovery: '#mine-status > p' };
  for (const p of PAGES) {
    const run = await open(p, 412, at[p]);
    if (p !== 'donate') await run(signedIn);
    const wide = await run(async (name) => {
      if (name === 'orgs') await startOne();
      if (name === 'recovery') document.querySelectorAll('#page-app [hidden]').forEach((e) => { e.hidden = false; });
      return widest();
    }, p);
    assert.ok(wide <= 412, p + ' reaches ' + wide + ' px on a phone 412 wide');
  }
});
