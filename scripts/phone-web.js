#!/usr/bin/env node
/**
 * The website at the operator's phone size (docs/design/phone-tester-path.md, 2026-11-27): each page
 * a tester walks (scripts/lib/phone-path.json) opened in a headless Chromium emulating his phone (a
 * OnePlus 9 Pro, 412 x 915 CSS pixels, touch), upright and turned sideways, and measured:
 *  - FIT: the page scrolls sideways, or something reaches past the screen's side without being in
 *    a row made to scroll sideways;
 *  - TAP: a control smaller than 44 x 44 CSS pixels (Apple's minimum, "a minimum tappable area of
 *    44x44 pt for all controls", and WCAG 2.2's 2.5.5, 44 by 44 CSS pixels). A link inside a
 *    sentence is exempt, as WCAG exempts it ("Inline: The target is in a sentence");
 *  - CUT: words cut off by the edge of what holds them, with no ellipsis to say so;
 *  - NAME: a button or a link that shows only a symbol or an icon, with no name for a screen reader
 *    to say and the hint card to open with (docs/design/ui-system.md "Hints");
 *  - KEYBOARD: a text box focused with the screen made as short as the keyboard leaves it (about
 *    330 CSS pixels upright and 190 sideways, as on his phone) is not on screen, or is covered by
 *    something fixed over it.
 * A tester on an iPhone has only the website (there is no iPhone app), so this is their path.
 *
 * Why WHY: the operator, 2026-11-27: "We still want to work on the phone since we need it to be
 * usable to have people test it for us."
 *
 * THE MACHINE RULES (CLAUDE.md, as scripts/browser-webrtc.js keeps them, whose launch it reuses):
 * the pages are served by this script on 127.0.0.1 (nothing listens beyond this computer; /api and
 * /ws answer 404, so no page reaches a real server); the browser is headless on a fresh profile in
 * the temp folder, driven over a pipe, never the operator's own, and every process it started is
 * gone at the end.
 *
 * Usage:
 *   node scripts/phone-web.js                 every page, both ways held, faults listed
 *   node scripts/phone-web.js --pages bugs,laws   these alone, each held; a page the list lacks is
 *                                             opened at its own address
 *   node scripts/phone-web.js --shots <dir>   also a screenshot of each page each way (PNG)
 *   node scripts/phone-web.js --json <file>   the faults as JSON
 * Exit 0 when no held page has a fault, 1 when one does, 2 when the browser could not run.
 * `just verify-phone-web` runs it. The measuring code is MEASURE (below), judged by
 * scripts/tests/phone-web.test.js against small pages built to fail each check.
 */
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const http = require('node:http');
const { spawn } = require('node:child_process');
const PLAT = require('./lib/platform.js');
const { browserArgs, findBrowser, frameReader } = require('./browser-webrtc.js');
const PAGE_WORDS = require('./page-words.js');

const ROOT = path.join(__dirname, '..');
const PATH_FILE = path.join(__dirname, 'lib', 'phone-path.json');

/** His phone upright and sideways, and what the keyboard leaves of each (CSS pixels). */
const VIEWS = [
  { name: 'upright', width: 412, height: 915, keyboardHeight: 915 - 330 },
  { name: 'sideways', width: 915, height: 412, keyboardHeight: 412 - 190 },
];
const TOUCH = 44;
const TABS = 4; // pages measured at once

/**
 * The measurement, run inside the page (as a function's source, so the test can run it on its own
 * pages). Returns { faults: [string], boxes: [selector] }: FIT, TAP, NAME and CUT faults now, and a
 * selector for each text box for the keyboard step.
 */
function MEASURE(touch) {
  const W = window.innerWidth;
  const faults = [];
  const shown = (el) => {
    for (let p = el; p && p.nodeType === 1; p = p.parentElement) {
      const s = getComputedStyle(p);
      if (s.display === 'none' || s.visibility === 'hidden' || Number(s.opacity) === 0) return false;
      if (p.tagName === 'DETAILS' && !p.open && p !== el && !el.closest('summary')) return false;
    }
    const r = el.getBoundingClientRect();
    // Visually hidden until focused (a skip link): wholly off the screen's side, or clipped to a pixel.
    if (r.right <= 0 || r.left >= W || r.bottom <= 0 || (r.width <= 1 && r.height <= 1)) return false;
    return r.width > 0 && r.height > 0;
  };
  const words = (el) => (el.getAttribute('aria-label') || el.innerText || el.value || el.placeholder || el.title || el.id || el.tagName).trim().replace(/\s+/g, ' ').slice(0, 40);
  /** The ROW made to scroll sideways that `el` is in, if any: a short strip (a row of chips or
   *  tabs), not a popup or a page body, whose sideways scroll is the fault itself. */
  const scroller = (el) => {
    for (let p = el.parentElement; p && p !== document.body; p = p.parentElement) {
      const s = getComputedStyle(p);
      if (/(auto|scroll)/.test(s.overflowX) && p.getBoundingClientRect().height < window.innerHeight / 3) return p;
    }
    return null;
  };
  const fixedOffscreen = (el, r) => {
    if (r.left < W && r.right > 0) return false;
    for (let p = el; p && p.nodeType === 1; p = p.parentElement) {
      const pos = getComputedStyle(p).position;
      if (pos === 'fixed' || pos === 'absolute') return true;
    }
    return false;
  };
  const doc = document.documentElement;
  if (doc.scrollWidth > W + 1) faults.push(`FIT: the page scrolls sideways (${doc.scrollWidth} wide on a ${W} screen)`);
  // A popup over the whole screen (a fixed layer covering it): only what is in it can be tapped.
  const H = window.innerHeight;
  const scope = (() => {
    for (let e = document.elementFromPoint(W / 2, H / 2); e && e !== document.body; e = e.parentElement) {
      const r = e.getBoundingClientRect();
      if (getComputedStyle(e).position === 'fixed' && r.width >= W * 0.9 && r.height >= H * 0.9) return e;
    }
    return document.body;
  })();
  if (scope !== document.body && scope.scrollWidth > scope.clientWidth + 1) {
    faults.push(`FIT: the popup scrolls sideways (${scope.scrollWidth} wide in ${scope.clientWidth})`);
  }
  /** Whether something else lies over `el` at its centre (when its centre is on the screen). */
  const covered = (el, r) => {
    const x = r.left + r.width / 2;
    const y = r.top + r.height / 2;
    if (x < 0 || y < 0 || x >= W || y >= H) return false;
    const top = document.elementFromPoint(x, y);
    return !!top && top !== el && !el.contains(top) && !top.contains(el) && !(el.closest('label') && el.closest('label').contains(top));
  };
  const past = [];
  for (const el of scope.querySelectorAll('*')) {
    if (!shown(el)) continue;
    const r = el.getBoundingClientRect();
    if (r.right <= W + 1 && r.left >= -1) continue;
    if (fixedOffscreen(el, r) || scroller(el)) continue;
    if (past.some((p) => p.contains(el))) continue;
    past.push(el);
    faults.push(`FIT: <${el.tagName.toLowerCase()}> "${words(el)}" reaches x ${Math.round(r.left)}..${Math.round(r.right)} on a ${W} screen`);
  }
  const CONTROLS = 'a[href], button, input:not([type=hidden]), select, textarea, summary, [role=button], [role=tab], [role=link], [role=checkbox], [role=switch], [onclick], [tabindex="0"]';
  for (const el of scope.querySelectorAll(CONTROLS)) {
    if (!shown(el) || el.disabled || covered(el, el.getBoundingClientRect())) continue;
    let target = el;
    const type = (el.getAttribute('type') || '').toLowerCase();
    if ((type === 'checkbox' || type === 'radio') && el.closest('label')) target = el.closest('label');
    // A link or a marked word inside a sentence (WCAG 2.5.5's inline exception).
    if (getComputedStyle(el).display === 'inline') {
      const block = el.parentElement;
      if (block && block.innerText.trim().length > el.innerText.trim().length + 8) continue;
    }
    // A control wrapped in another control is measured as the outer one.
    if (target !== el && target.matches(CONTROLS)) continue;
    if (el.parentElement && el.parentElement.closest(CONTROLS) && el.parentElement.closest(CONTROLS) !== el) continue;
    const r = target.getBoundingClientRect();
    if (r.width < touch - 0.5 || r.height < touch - 0.5) {
      faults.push(`TAP: <${el.tagName.toLowerCase()}> "${words(el)}" is ${Math.round(r.width)} x ${Math.round(r.height)} (a finger needs ${touch} x ${touch})`);
    }
  }
  for (const el of scope.querySelectorAll('button, a[href], summary, [role=button]')) {
    // A symbol or an icon with no name: nothing says what it is (docs/design/ui-system.md "Hints").
    if (!shown(el) || el.closest('[data-no-tip]') || /[\p{L}\p{N}]/u.test(el.innerText || '')) continue;
    if (['aria-label', 'data-tip-title', 'data-native-title', 'title'].some((k) => (el.getAttribute(k) || '').trim())) continue;
    if ([...el.querySelectorAll('img')].some((i) => i.alt.trim())) continue;
    faults.push(`NAME: <${el.tagName.toLowerCase()}> "${words(el)}" shows no words and has no name`);
  }
  for (const el of scope.querySelectorAll('*')) {
    if (!shown(el)) continue;
    const s = getComputedStyle(el);
    if (!/(hidden|clip)/.test(s.overflowX) || s.textOverflow === 'ellipsis') continue;
    if (el.scrollWidth <= el.clientWidth + 1) continue;
    const ownText = Array.from(el.childNodes).some((n) => n.nodeType === 3 && n.textContent.trim());
    if (!ownText) continue;
    faults.push(`CUT: <${el.tagName.toLowerCase()}> "${words(el)}" is cut off (${el.scrollWidth} wide in ${el.clientWidth})`);
  }
  const boxes = [];
  const all = scope.querySelectorAll('input:not([type=hidden]):not([type=checkbox]):not([type=radio]):not([type=button]):not([type=submit]):not([type=file]):not([type=range]):not([type=color]), textarea, [contenteditable=true]');
  all.forEach((el, i) => {
    if (!shown(el) || el.disabled || el.readOnly) return;
    el.setAttribute('data-phone-box', String(i));
    boxes.push(`[data-phone-box="${i}"]`);
  });
  return { faults, boxes };
}

/** The keyboard step for one box, in the page, after the screen was made as short as the keyboard leaves it. */
function KEYBOARD(selector) {
  const el = document.querySelector(selector);
  if (!el) return null;
  // Tapped: a box that already had focus is tapped again, which is when a phone brings it up.
  if (document.activeElement === el) el.blur();
  el.focus();
  const r = el.getBoundingClientRect();
  const H = window.innerHeight;
  const W = window.innerWidth;
  const name = (el.getAttribute('aria-label') || el.placeholder || el.name || el.id || el.tagName).trim().slice(0, 40);
  // The line being typed must show: the whole box, or for a box taller than that its first line
  // (40 px), where an empty box's cursor is.
  const line = Math.min(r.height, 40);
  if (r.top + line > H + 1 || r.top < -1 || r.right > W + 1) return `KEYBOARD: the text box "${name}" at y ${Math.round(r.top)}..${Math.round(r.bottom)} is not on the ${H}-high screen the keyboard leaves`;
  const x = Math.min(W - 1, Math.max(0, r.left + r.width / 2));
  const y = Math.min(H - 1, Math.max(0, r.top + line / 2));
  const top = document.elementFromPoint(x, y);
  if (top && top !== el && !el.contains(top) && !top.contains(el)) return `KEYBOARD: the text box "${name}" is covered by <${top.tagName.toLowerCase()}> "${(top.innerText || '').trim().slice(0, 30)}"`;
  return '';
}

/**
 * COVER (2026-12-20), in the page: the footer opened, as a person who pressed its tab leaves it, and
 * the page scrolled to its end, the page's lowest words must stand clear of the shell's bands at the
 * bottom: the unfinished-software strip (or the corners' bottom bar) and the open footer. Words in a
 * box that scrolls inside the page count where that box shows them (clipped by it), so a box as tall
 * as the window that runs on under the footer is caught too. The footer is folded again after, so the
 * keyboard step finds the page as it was. Seen red that day on the Menu and Settings pages: the
 * footer's band (151 px at 412 wide) lay over their last lines, as the page kept room for the strip
 * only. Returns '' or the fault.
 */
async function COVER() {
  const tab = document.getElementById('footer-toggle');
  const footer = document.getElementById('site-footer');
  if (!tab || !footer || getComputedStyle(footer).display === 'none') return '';
  const W = window.innerWidth;
  const H = window.innerHeight;
  // A popup over the whole screen (a dialog, the first-run guide) is what is being measured: the
  // page under it is not reachable, so there is no end of it to read.
  for (let e = document.elementFromPoint(W / 2, H / 2); e && e !== document.body; e = e.parentElement) {
    const r = e.getBoundingClientRect();
    if (getComputedStyle(e).position === 'fixed' && r.width >= W * 0.9 && r.height >= H * 0.9) return '';
  }
  const wasFolded = footer.classList.contains('collapsed');
  if (wasFolded) tab.click();
  await new Promise((r) => setTimeout(r, 450)); // its slide
  window.scrollTo(0, (document.scrollingElement || document.documentElement).scrollHeight);
  await new Promise((r) => setTimeout(r, 200));
  let bandTop = H;
  for (const id of ['site-footer', 'hos-wip-strip', 'hos-corners-bottom']) {
    const el = document.getElementById(id);
    if (!el || el.hidden || getComputedStyle(el).display === 'none') continue;
    const r = el.getBoundingClientRect();
    if (r.height > 0 && r.top < H) bandTop = Math.min(bandTop, r.top);
  }
  const SHELL = '.hub-nav, .nav-separator, .site-footer, .hos-wip-strip, #mobile-hub-drawer, #mobile-hub-backdrop, #hos-corners-bottom, .hos-chat-box, #hos-help-panel, script, style, noscript, template';
  let low = null;
  for (const el of document.body.querySelectorAll('*')) {
    if (el.closest(SHELL)) continue;
    const ownText = Array.from(el.childNodes).some((n) => n.nodeType === 3 && n.textContent.trim());
    if (!ownText) continue;
    const r = el.getBoundingClientRect();
    if (r.width <= 0 || r.height <= 0) continue;
    let top = r.top;
    let bottom = r.bottom;
    let fixed = false;
    let shown = true;
    for (let p = el; p && p !== document.body && p.nodeType === 1; p = p.parentElement) {
      const s = getComputedStyle(p);
      if (s.display === 'none' || s.visibility === 'hidden' || Number(s.opacity) === 0) { shown = false; break; }
      // What a shut fold holds still has a box in Chromium (2026-12-22: Laws, Ops and Home plans failed on it).
      if (p.tagName === 'DETAILS' && !p.open && p !== el && !el.closest('summary')) { shown = false; break; }
      if (s.position === 'fixed') { fixed = true; break; }
      if (p !== el && !/visible/.test(s.overflowY)) {
        const c = p.getBoundingClientRect();
        top = Math.max(top, c.top);
        bottom = Math.min(bottom, c.bottom);
      }
    }
    if (!shown || fixed || bottom - top < 4 || top >= H) continue;
    if (!low || bottom > low.bottom) low = { el, bottom };
  }
  if (wasFolded) tab.click();
  await new Promise((r) => setTimeout(r, 300));
  window.scrollTo(0, 0);
  if (!low || low.bottom <= bandTop + 1) return '';
  const words = (low.el.innerText || '').trim().replace(/\s+/g, ' ').slice(0, 40);
  return `COVER: with the footer open and the page at its end, "${words}" ends at y ${Math.round(low.bottom)}, under the shell's bands at the bottom from y ${Math.round(bandTop)}`;
}

/** A static server for web/ laid out as nginx serves it (scripts/nginx/humanity.conf, scripts/sync-web-root.sh).
 *  `answers.current` (set before each page) maps a route to the repo file it answers with. */
// HOS_SLOW=<ms> makes the browser tests meet a slow machine here instead of on GitHub: every file and
// answer comes a random while late, up to that long (a data file at least half of it), and the page
// runs at a quarter of the speed. A test that reads the page before its last file has come fails with it.
// Try it on any test that opens a page: HOS_SLOW=1500 node --test scripts/tests/<name>.test.js
const SLOW = Math.max(0, Number(process.env.HOS_SLOW) || 0);

function serve(answers = { current: null }) {
  const TYPES = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css', '.json': 'application/json', '.svg': 'image/svg+xml', '.png': 'image/png', '.ico': 'image/x-icon', '.woff2': 'font/woff2', '.ttf': 'font/ttf', '.txt': 'text/plain', '.md': 'text/markdown', '.webp': 'image/webp', '.jpg': 'image/jpeg' };
  // HOS_WEB_DIR serves another copy of web/, to see a test red on it.
  const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
  // HOS_WEB_SENT is a folder of the copies a server sends in place of our files, without comments (scripts/bare-web.js). rig-tests.js
  // makes it, so a page is tested as it is sent; a test that reads a script's own text still reads ours.
  const SENT = process.env.HOS_WEB_SENT || '';
  const sent = (f) => { const copy = path.join(SENT, path.relative(WEB, f)); return SENT && f.startsWith(WEB + path.sep) && fs.existsSync(copy) ? copy : f; };
  const candidates = (p) => {
    if (p === '/chat' || p === '/chat/') return [path.join(WEB, 'chat', 'index.html')];
    if (p.startsWith('/chat/')) return [path.join(WEB, p), path.join(WEB, p + '.html')];
    if (p === '/') return [path.join(WEB, 'pages', 'index.html')];
    if (p.startsWith('/shared/')) return [path.join(WEB, p)];
    if (p.startsWith('/assets/')) return [path.join(ROOT, p)];
    if (p.startsWith('/data/')) return [path.join(ROOT, p)];
    if (p.startsWith('/pages/')) return [path.join(WEB, p)];
    const base = p.replace(/^\/+/, '');
    return [path.join(WEB, 'pages', base), path.join(WEB, 'pages', base + '.html'), path.join(WEB, base)];
  };
  const server = http.createServer((req, res) => {
    const late = !SLOW ? 0 : /\.json|^\/api\//.test(req.url || '') ? SLOW * (0.5 + Math.random() / 2) : Math.random() * SLOW * 0.2;
    if (late) setTimeout(() => answer(req, res), late); else answer(req, res);
  });
  function answer(req, res) {
    const p = decodeURIComponent((req.url || '/').split('?')[0].split('#')[0]);
    // A page's own stand-in answers (phone-path.json `api`: a route and a JSON file in the repo),
    // so a page is measured as a real server's answer lays it out (2026-11-30: the privacy page's
    // own section, filled). Every other /api route still answers 404.
    const canned = answers.current && answers.current[p];
    if (canned && !p.includes('..')) {
      res.writeHead(200, { 'content-type': 'application/json' });
      res.end(fs.readFileSync(path.join(ROOT, canned)));
      return;
    }
    if (p.startsWith('/api/') || p.startsWith('/ws') || p.includes('..')) {
      res.writeHead(404, { 'content-type': 'application/json' });
      res.end('{"error":"no server in the phone check"}');
      return;
    }
    // A page's own words, made as it asks for them. A page that then reads the whole list lacked one: said here, and the run fails.
    const words = p.startsWith('/shared/words/') ? PAGE_WORDS.answer(p, WEB) : null;
    if (words !== null) {
      res.writeHead(200, { 'content-type': TYPES[path.extname(p)] });
      res.end(words);
      return;
    }
    const lacked = p === '/shared/i18n-en.js' && /[?&]for=([^&]+)/.exec(req.url || '');
    if (lacked) {
      console.error(`MISSING WORD: ${decodeURIComponent(lacked[1])} is not in the list of ${(req.headers.referer || '').replace(/^https?:\/\/[^/]+/, '') || 'a page'} (scripts/page-words.js says how a page's words are found)`);
      process.exitCode = 1;
    }
    for (const f of candidates(p)) {
      if (fs.existsSync(f) && fs.statSync(f).isFile()) {
        res.writeHead(200, { 'content-type': TYPES[path.extname(f).toLowerCase()] || 'application/octet-stream' });
        fs.createReadStream(sent(f)).pipe(res);
        return;
      }
    }
    // A missing address shows our own page at that address, as nginx does (error_page 404, scripts/nginx/humanity.conf).
    res.writeHead(404, { 'content-type': 'text/html' });
    res.end(fs.readFileSync(candidates('/404.html').find((f) => fs.existsSync(f))));
  }
  return new Promise((resolve) => server.listen(0, '127.0.0.1', () => resolve(server)));
}

function sleep(ms) {
  return new Promise((r) => setTimeout(r, ms));
}

function parseArgs(argv) {
  const o = { pages: null, shots: null, json: null };
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === '--pages') o.pages = String(argv[++i] || '').split(',').filter(Boolean);
    else if (argv[i] === '--shots') o.shots = argv[++i];
    else if (argv[i] === '--json') o.json = argv[++i];
  }
  return o;
}

/** A Chromium on a fresh profile, driven over its pipe: { cdp, close }.
 *
 * IT HOLDS THE PROGRAM OPEN ONLY WHILE SOMEBODY WAITS FOR ITS ANSWER, and ends with the program. A test that gave up while its browser was
 * still starting leaves nobody to close it: on a busy PC (2027-01-01) two test files never ended for that. And a browser or a tab that breaks
 * says so to whoever waits for it, rather than never answering. */
async function openBrowser() {
  const exe = findBrowser();
  if (!exe) return null;
  const profile = fs.mkdtempSync(path.join(require('./lib/scratch.js').dir(), `hum_phone_web_${process.pid}_`));
  // The operator keeps a share of his PC (CLAUDE.md): a test and the browser it starts run below normal
  // priority, as builds and rigs do. On Windows a child of a below-normal process starts below normal too,
  // so this one is lowered first. 2026-12-23: 214 browser processes at normal priority starved a game.
  PLAT.lowerPriority(process.pid);
  const child = spawn(exe, browserArgs(profile), { stdio: ['ignore', 'ignore', 'pipe', 'pipe', 'pipe'], windowsHide: true });
  let exited = false;
  const endWithUs = () => child.kill();
  process.once('exit', endWithUs);
  child.on('exit', () => { exited = true; process.off('exit', endWithUs); broke(() => true, 'the browser ended'); });
  child.stderr.on('data', () => {});
  const toBrowser = child.stdio[3];
  toBrowser.on('error', () => {});
  child.stdio[4].on('error', () => {});
  let nextId = 1;
  const waiting = new Map();
  const events = [];
  const pipes = [child, ...child.stdio.slice(2)];
  const hold = () => { for (const p of pipes) if (waiting.size) p.ref(); else p.unref(); };
  const broke = (whose, why) => {
    for (const [id, w] of waiting) if (whose(w)) { waiting.delete(id); w.reject(new Error(`${w.method}: ${why}`)); }
    hold();
  };
  child.stdio[4].on('data', frameReader((msg) => {
    if (msg.id && waiting.has(msg.id)) {
      const w = waiting.get(msg.id);
      waiting.delete(msg.id);
      hold();
      if (msg.error) w.reject(new Error(`${w.method}: ${msg.error.message}`));
      else w.resolve(msg.result);
    } else if (msg.method) {
      events.push(msg);
      if (msg.method === 'Inspector.targetCrashed') broke((w) => w.sessionId === msg.sessionId, 'the tab broke');
    }
  }));
  async function cdp(method, params = {}, sessionId) {
    const result = await send(method, params, sessionId);
    if (SLOW && method === 'Target.attachToTarget') await send('Emulation.setCPUThrottlingRate', { rate: 4 }, result.sessionId);
    return result;
  }
  function send(method, params, sessionId) {
    const id = nextId++;
    const msg = { id, method, params };
    if (sessionId) msg.sessionId = sessionId;
    return new Promise((resolve, reject) => {
      if (exited) return reject(new Error(`${method}: the browser ended`));
      waiting.set(id, { resolve, reject, method, sessionId });
      hold();
      toBrowser.write(JSON.stringify(msg) + '\0');
    });
  }
  let lowering = null;
  async function close() {
    clearInterval(lowering);
    try { await Promise.race([cdp('Browser.close'), sleep(3000)]); } catch { /* going */ }
    for (let i = 0; i < 50 && !exited; i++) await sleep(100);
    if (!exited) PLAT.killTree(child.pid, { force: true });
    for (const p of PLAT.listProcesses().filter((q) => q.cmd && q.cmd.includes(profile))) PLAT.killTree(p.pid, { tree: false });
    for (let i = 0; i < 20; i++) {
      try { fs.rmSync(profile, { recursive: true, force: true }); break; } catch { await sleep(250); }
    }
  }
  // Chromium raises its drawing and network processes above the one that starts them (seen 10 and 8
  // beside a parent at 6), and with no graphics card in use the drawing one does the most work. It starts
  // more of them later, for a page opened and one kept ready (2026-12-25: at normal in 8 starts of 8), so
  // this looks twice a second for as long as the browser is open.
  async function lower() {
    const { processInfo } = await cdp('SystemInfo.getProcessInfo');
    for (const p of processInfo) PLAT.lowerPriority(p.id);
  }
  try {
    await lower();
    lowering = setInterval(() => lower().catch(() => {}), 500);
    lowering.unref();
  } catch { /* a browser that cannot say keeps its own priorities */ }
  return { cdp, close, events, exe };
}

/** Evaluate `fn(...args)` in the page, each of `args` as JSON, its value back. Until 2027-01-02 only the first went along: a
 *  test that handed over two, the second what to wait for, never waited. */
async function run(cdp, sessionId, fn, ...args) {
  const r = await cdp('Runtime.evaluate', { expression: `(${fn.toString()})(${args.map((a) => String(JSON.stringify(a))).join(', ')})`, returnByValue: true, awaitPromise: true }, sessionId);
  if (r.exceptionDetails) throw new Error(`in the page: ${r.exceptionDetails.text} ${(r.exceptionDetails.exception || {}).description || ''}`);
  return r.result.value;
}

/** A TEST WAITS FOR A STATE, NEVER FOR A NUMBER OF MILLISECONDS: what takes 300 ms here takes 30 seconds on a PC that builds the game
 *  beside it. Asks `ask()` until `good` of its answer, twice in a row (not a state in passing), and gives the answer. One that never
 *  comes is given as it was last, for the test to say what was wrong with it. An `ask` that fails is asked again (a page between two
 *  loads has nothing to run in), unless the browser or the tab is gone. */
async function until(ask, good = Boolean, { every = 50, limit = 120000 } = {}) {
  const end = Date.now() + limit;
  for (let yes = 0, last, wrong; ; await sleep(every)) {
    try {
      last = await ask();
      wrong = null;
      yes = good(last) ? yes + 1 : 0;
    } catch (e) {
      if (/: the (browser ended|tab broke)$/.test(e.message)) throw e;
      wrong = e;
      yes = 0;
    }
    if (yes === 2) return last;
    if (Date.now() > end) { if (wrong) throw wrong; return last; }
  }
}

async function emulate(cdp, sessionId, width, height) {
  await cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 2, mobile: true, screenWidth: width, screenHeight: height }, sessionId);
  await cdp('Emulation.setTouchEmulationEnabled', { enabled: true, maxTouchPoints: 5 }, sessionId);
  // A headless page never has the window's focus, so ":focus" would never match; a phone's page has it.
  await cdp('Emulation.setFocusEmulationEnabled', { enabled: true }, sessionId);
  // A phone's screen answers "pointer: coarse" and "hover: none", as the pages' touch rules ask.
  await cdp('Emulation.setEmulatedMedia', { features: [{ name: 'pointer', value: 'coarse' }, { name: 'hover', value: 'none' }, { name: 'any-pointer', value: 'coarse' }, { name: 'any-hover', value: 'none' }] }, sessionId);
}

/** What a page needs before it is measured (phone-path.json's `setup`), run in the page. */
function SETUP(kind) {
  if (kind === 'named') localStorage.setItem('humanity_name', 'Tester');
  if (kind === 'identity') {
    if (!localStorage.getItem('humanity_name')) localStorage.setItem('humanity_name', 'Tester');
  }
  return true;
}

/**
 * What is opened on a page after it loads (phone-path.json's `then`), run in the page.
 * "wizard:N": the chat's guide (web/chat/chat-onboarding.js) at its step N, as Help opens it.
 */
async function THEN(kind) {
  // "people" and "my_code" (2026-11-30): the chat's People list and My code (web/chat/chat-people.js).
  if (kind === 'people' || kind === 'my_code') {
    // chat-people.js loads near the end of the page: on a busy machine it can come after the wait.
    for (let i = 0; i < 100 && typeof window.openMyCode !== 'function'; i++) await new Promise((r) => setTimeout(r, 100));
    if (typeof window.openMyCode !== 'function') return 'chat-people.js did not load';
    if (kind === 'people') window.openPeopleSheet(); else window.openMyCode();
    const id = kind === 'people' ? 'people-sheet' : 'my-code-sheet';
    const shown = document.getElementById(id);
    return shown && !shown.hidden ? true : `no #${id} open`;
  }
  const m = /^wizard:(\d+)$/.exec(kind || '');
  if (!m) return false;
  showOnboardingWizard();
  const wait = async (ok) => {
    for (let i = 0; i < 50 && !ok(); i++) await new Promise((r) => setTimeout(r, 100));
    return ok();
  };
  const at = () => { const d = document.querySelector('#onboarding-overlay'); return d ? d.innerText : ''; };
  for (let i = 0; i < Number(m[1]); i++) {
    if (!(await wait(() => document.getElementById('ob-next')))) return false;
    const before = at();
    document.getElementById('ob-next').click();
    await wait(() => at() !== before);
  }
  // The step shown must be the one asked for ("N of 6" on the guide, "N de 6" in Spanish), or the
  // check measured another step and proved nothing.
  const step = new RegExp(`(^|\\D)${Number(m[1]) + 1} \\S+ \\d`);
  if (await wait(() => step.test(at()))) return true;
  return `showing "${at().slice(0, 30).replace(/\s+/g, ' ')}" (${document.querySelectorAll('#onboarding-overlay').length} guide(s) open)`;
}

/** Measure `page` on `view`: its faults, and a screenshot written to `shots` when asked. */
/** Wait until the page is loaded with its fonts, then two seconds for what its scripts draw and move.
 *  A flat three seconds from the navigation measured a page still loading on a busy computer. */
async function settled(cdp, sessionId) {
  await until(() => run(cdp, sessionId, async () => {
    if (location.href === 'about:blank' || document.readyState !== 'complete') return false;
    await document.fonts.ready;
    return true;
  }));
  await sleep(2000);
}

async function measurePage(cdp, sessionId, origin, page, view, shots) {
  await emulate(cdp, sessionId, view.width, view.height);
  if (page.setup) {
    // A new visitor starts with nothing kept; then the setup, on a page of the same site.
    if (page.setup === 'named') await cdp('Storage.clearDataForOrigin', { origin, storageTypes: 'all' }, sessionId);
    await cdp('Page.navigate', { url: origin + '/robots.txt' }, sessionId);
    await sleep(300);
    await run(cdp, sessionId, SETUP, page.setup);
  }
  // A fresh page each time: the same address with only its #part changed would not load again.
  await cdp('Page.navigate', { url: 'about:blank' }, sessionId);
  await cdp('Page.navigate', { url: origin + page.url }, sessionId);
  await settled(cdp, sessionId);
  if (page.then) {
    const opened = await run(cdp, sessionId, THEN, page.then);
    if (opened !== true) return [`SETUP: could not open "${page.then}", ${opened} (the page was not measured where it should be)`];
  }
  const { faults, boxes } = await run(cdp, sessionId, MEASURE, TOUCH);
  if (shots) {
    const shot = await cdp('Page.captureScreenshot', { format: 'png' }, sessionId);
    fs.writeFileSync(path.join(shots, `web_${page.name}_${view.name}.png`), Buffer.from(shot.data, 'base64'));
  }
  // The footer opened: the page's end still comes clear of the shell's bands at the bottom.
  const cover = await run(cdp, sessionId, COVER, null);
  if (cover) faults.push(cover);
  // The keyboard: the screen made as short as the keyboard leaves it, each box focused in turn.
  await emulate(cdp, sessionId, view.width, view.keyboardHeight);
  await sleep(300);
  for (const sel of boxes.slice(0, 8)) {
    const f = await run(cdp, sessionId, KEYBOARD, sel);
    await sleep(150);
    if (f) faults.push(f);
  }
  return faults;
}

/** The pages to open: the whole list, or the `names` asked for. A page asked for by name is held, on
 *  the list or not: until 2026-12-22 a name the list lacked was dropped without a word, so
 *  `--pages laws` passed having looked at nothing. A name that is no page of the website throws. */
function pagesOf(all, names) {
  if (!names) return all;
  return names.map((name) => {
    const known = all.find((p) => p.name === name);
    if (known) return { ...known, held: true };
    if (!/^[\w-]+$/.test(name) || !fs.existsSync(path.join(ROOT, 'web', 'pages', name + '.html'))) throw new Error('the website has no page "' + name + '"');
    return { name, url: '/' + name, held: true };
  });
}

async function main() {
  const opts = parseArgs(process.argv.slice(2));
  const list = pagesOf(JSON.parse(fs.readFileSync(PATH_FILE, 'utf8')).pages, opts.pages);
  if (opts.shots) fs.mkdirSync(opts.shots, { recursive: true });
  const browser = await openBrowser();
  if (!browser) {
    console.log('[phone-web] FAILED: no Chromium browser found (Chrome or Edge); set HOS_BROWSER to one');
    process.exit(2);
  }
  const results = [];
  let failed = false;
  // TABS pages at a time, each tab with a server of its own (a page's stand-in answers are its server's),
  // and each page's lines printed together as it finishes.
  const servers = [];
  const waiting = [...list];
  const tab = async () => {
    const answers = { current: null };
    const server = await serve(answers);
    servers.push(server);
    const origin = `http://127.0.0.1:${server.address().port}`;
    const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
    await browser.cdp('Page.enable', {}, sessionId);
    await browser.cdp('Runtime.enable', {}, sessionId);
    for (let page = waiting.shift(); page; page = waiting.shift()) {
      answers.current = page.api || null;
      const lines = [];
      for (const view of VIEWS) {
        let faults;
        try {
          faults = await measurePage(browser.cdp, sessionId, origin, page, view, opts.shots);
        } catch (e) {
          faults = [`ERROR: ${e.message}`];
        }
        results.push({ page: page.name, held: !!page.held, view: view.name, faults });
        const mark = faults.length ? (page.held ? 'FAIL' : 'list') : 'ok  ';
        lines.push(`[phone-web] ${mark} ${page.name} ${view.name}: ${faults.length} fault(s)`, ...faults.map((f) => `    ${f}`));
        if (page.held && faults.length) failed = true;
      }
      console.log(lines.join('\n'));
    }
  };
  try {
    await Promise.all(Array.from({ length: Math.min(TABS, list.length) }, tab));
  } finally {
    await browser.close();
    servers.forEach((s) => s.close());
  }
  if (opts.json) fs.writeFileSync(opts.json, JSON.stringify(results, null, 2));
  const total = results.reduce((n, r) => n + r.faults.length, 0);
  console.log(`[phone-web] ${failed ? 'FAILED' : 'passed'}: ${total} fault(s) in ${results.length} page views${opts.shots ? `; screenshots in ${opts.shots}` : ''}`);
  process.exit(failed ? 1 : 0);
}

module.exports = { MEASURE, KEYBOARD, COVER, SETUP, THEN, VIEWS, TOUCH, serve, openBrowser, run, until, emulate, settled, parseArgs, pagesOf };

if (require.main === module) {
  main().catch((e) => {
    console.log(`[phone-web] FAILED: ${e && e.stack ? e.stack : e}`);
    process.exit(2);
  });
}
