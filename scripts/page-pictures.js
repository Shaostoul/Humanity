#!/usr/bin/env node
/**
 * The website's pages as pictures (2027-01-01): each page named, whole, as wide as a computer's window and as his
 * phone holds it. For a look at a page without this PC: the Pictures workflow runs it on GitHub's machines
 * (`gh workflow run pictures.yml --ref <branch> -f web="widgets settings"`, the run's `web-pictures`).
 *
 * It serves and opens the pages as scripts/phone-web.js does, with its own functions: on 127.0.0.1 alone, no
 * page reaches a real server, a browser of its own that is gone at the end. It measures nothing.
 *
 * Usage: node scripts/page-pictures.js --out <dir> widgets settings
 * Exit 0 when every page was drawn, 2 when the browser could not run.
 */
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const { serve, openBrowser, run, emulate, settled, pagesOf } = require('./phone-web.js');

/** The most of a page that is drawn, in CSS pixels from its top. */
const TALLEST = 6000;

/** A computer's window: a mouse, and no touch. */
async function window_(cdp, sessionId, width, height) {
  await cdp('Emulation.setTouchEmulationEnabled', { enabled: false }, sessionId);
  await cdp('Emulation.setEmulatedMedia', { features: [{ name: 'pointer', value: 'fine' }, { name: 'hover', value: 'hover' }] }, sessionId);
  await cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false }, sessionId);
}

const VIEWS = [
  { name: 'computer', width: 1280, height: 900, as: window_ },
  { name: 'phone', width: 412, height: 915, as: emulate },
];

/** Run in the page: everything that waits to be scrolled to is asked for now, and how tall a window would show it all:
 *  a page scrolls in a box of its own between the corner menus, or as a whole. */
async function WHOLE() {
  const pictures = [...document.images];
  pictures.forEach((i) => { i.loading = 'eager'; });
  await Promise.race([Promise.all(pictures.map((i) => i.decode().catch(() => null))), new Promise((r) => setTimeout(r, 8000))]);
  const scrolls = (e) => e.clientWidth > innerWidth / 2 && /auto|scroll/.test(getComputedStyle(e).overflowY);
  const inside = [...document.querySelectorAll('body *')].filter(scrolls).map((e) => e.scrollHeight - e.clientHeight);
  const page = Math.max(document.documentElement.scrollHeight, document.body.scrollHeight) - innerHeight;
  return innerHeight + Math.max(0, page, ...inside);
}

async function main() {
  const args = process.argv.slice(2);
  const at = args.indexOf('--out');
  const out = at >= 0 ? args.splice(at, 2)[1] : '';
  if (!out || !args.length) throw new Error('say where to and which: --out <dir> widgets settings');
  const pages = pagesOf([], args);
  fs.mkdirSync(out, { recursive: true });
  const browser = await openBrowser();
  if (!browser) {
    console.log('[page-pictures] no Chromium browser found (Chrome or Edge); set HOS_BROWSER to one');
    process.exit(2);
  }
  const server = await serve({ current: null });
  try {
    const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
    await browser.cdp('Page.enable', {}, sessionId);
    await browser.cdp('Runtime.enable', {}, sessionId);
    for (const page of pages) {
      for (const view of VIEWS) {
        await view.as(browser.cdp, sessionId, view.width, view.height);
        await browser.cdp('Page.navigate', { url: 'about:blank' }, sessionId);
        await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${page.url}` }, sessionId);
        await settled(browser.cdp, sessionId);
        // A taller window may show more that wants room (what fills in as it is seen): asked again until it is enough.
        let height = view.height;
        for (let n = 0; n < 4; n++) {
          const whole = Math.min(await run(browser.cdp, sessionId, WHOLE), TALLEST);
          if (whole <= height) break;
          height = whole;
          await view.as(browser.cdp, sessionId, view.width, height);
          await new Promise((r) => setTimeout(r, 700));
        }
        const shot = await browser.cdp('Page.captureScreenshot', { format: 'png' }, sessionId);
        const file = path.join(out, `${page.name}_${view.name}.png`);
        fs.writeFileSync(file, Buffer.from(shot.data, 'base64'));
        console.log(`[page-pictures] ${file} ${view.width} x ${height}`);
      }
    }
  } finally {
    await browser.close();
    server.close();
  }
}

if (require.main === module) main().catch((e) => { console.error(`[page-pictures] ${e.message}`); process.exit(1); });
