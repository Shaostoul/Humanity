// Which way the chat's words run, in a REAL browser (2026-12-22, docs/design/names.md section 4):
// web/chat/messages.css on message rows as web/chat/app.js builds them, an author and a body. An
// Arabic or Hebrew line reads from the right with the @names in their places, another line of the
// same message in English reads from the left, and a name in Arabic turns nothing round it.
//
// The browser follows scripts/phone-web.js (127.0.0.1 only, a fresh profile, gone at the end).
// Seen red 2026-12-22 with `.message .body`'s `unicode-bidi: plaintext` taken out ("مرحبا comes
// first, from the right"), and with `.mention` out of the isolate rule ("the 7 stays after the name").
'use strict';

const test = require('node:test');
const assert = require('node:assert');
const path = require('path');

const PW = require(path.join(__dirname, '..', 'phone-web.js'));

/** Run in the page: draw one message a text and answer where each piece starts, from the left. */
async function IN_PAGE(texts) {
  document.head.innerHTML = '<link rel="stylesheet" href="/chat/messages.css">';
  await new Promise((ok, bad) => { const l = document.head.firstChild; l.onload = ok; l.onerror = () => bad(new Error('messages.css')); });
  return texts.map((pieces) => {
    const row = document.createElement('div');
    row.className = 'message';
    row.style.width = '900px';
    const body = document.createElement('div');
    body.className = 'body';
    for (const p of pieces) {
      if (!p.startsWith('@')) { body.append(p); continue; }
      const name = document.createElement('span');
      name.className = 'mention';
      name.textContent = p;
      body.append(name);
    }
    row.append(body);
    document.body.append(row);
    return [...body.childNodes].map((n) => {
      const r = document.createRange();
      r.selectNodeContents(n);
      const boxes = [...r.getClientRects()].filter((b) => b.width > 0);
      return { left: Math.round(Math.min(...boxes.map((b) => b.left))), right: Math.round(Math.max(...boxes.map((b) => b.right))) };
    });
  });
}

test('each line of a message runs the way its own words do, and a name turns nothing round it', async () => {
  const server = await PW.serve();
  const browser = await PW.openBrowser();
  assert.ok(browser, 'a Chromium browser to run in (Chrome or Edge; HOS_BROWSER names another)');
  try {
    const { targetInfos } = await browser.cdp('Target.getTargets');
    const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId: targetInfos.find((t) => t.type === 'page').targetId, flatten: true });
    await browser.cdp('Page.enable', {}, sessionId);
    await browser.cdp('Runtime.enable', {}, sessionId);
    await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/robots.txt` }, sessionId);
    await new Promise((r) => setTimeout(r, 500));
    const [arabic, mixed, english] = await PW.run(browser.cdp, sessionId, IN_PAGE, [
      ['مرحبا', '@Ada', ' و ', '@小明'],
      ['שלום ', '@Ada', '\nand in English ', '@محمد'],
      ['hello ', '@محمد', ', 7 of us are here'],
    ]);
    const order = (line) => line.map((p, i) => [p.left, i]).sort((a, b) => a[0] - b[0]).map((p) => p[1]);
    assert.deepStrictEqual(order(arabic), [3, 2, 1, 0], `مرحبا comes first, from the right: ${JSON.stringify(arabic)}`);
    assert.ok(mixed[1].right <= mixed[0].left, `the Hebrew line runs from the right: ${JSON.stringify(mixed)}`);
    assert.ok(mixed[2].right <= mixed[3].left + 1, `and the English line under it from the left: ${JSON.stringify(mixed)}`);
    assert.ok(english[1].right <= english[2].left, `the 7 stays after the name: ${JSON.stringify(english)}`);
  } finally {
    await browser.close();
    server.close();
  }
});
