// A NEWCOMER AND OUR OWN SERVER, BY THE WEBSITE (2027-01-02; GitHub #285). A browser with nothing in it opens the
// chat's entry form on a server with nothing in it, reads how old one must be, types a name, presses Enter, is in,
// says something, and erases the account again. Then every table of that server's database is read: nothing of them
// is left. The full check had found, a day before the package went live, that the chat page did not load the file with
// the age's yes: Enter let nobody in, and no test pressed it against a real server.
//
// Run: just verify-newcomer-web
// It starts a server (scripts/lib/throwaway-relay.js: a copy of the built program, --headless, a fresh folder, a free
// port, 127.0.0.1 only, stopped by its PID however this ends) and a Chromium, so it is not among `just rig-tests`
// (scripts/test-discovery.json). GitHub runs it on every push, where the program has just been built (verify.yml, the
// Linux build). NEWCOMER_RELAY_EXE=<path> names another build of this tree; a build of other sources is refused, and
// on GitHub (CI) that is a failure, never a skip. HOS_WEB_DIR=<a copy of web/> serves another website, to see it red.
//
// Seen red SEENRED.

'use strict';

const { test, before, after } = require('node:test');
const assert = require('node:assert');
const { execFileSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const PW = require('../phone-web.js');
const TR = require('../lib/throwaway-relay.js');
const SCRATCH = require('../lib/scratch.js');
const { runFreshGate } = require('../lib/src-fingerprint.js');

const ROOT = path.resolve(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const AGE = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'rules', 'age.json'), 'utf8')).to_join;
const NAME = 'Newcomer_Test';
const SAID = 'Hello, I am new here.';
// A step that has not come after this long will not come. Longer than a new account's first minute, in which the server
// holds its words back and the page keeps them (chat_gate.rs NEW_IDENTITY_GRACE_SECS, chat-outbox.js).
const LIMIT = { limit: 150000 };

const built = process.env.NEWCOMER_RELAY_EXE
  ? [path.resolve(process.env.NEWCOMER_RELAY_EXE)]
  : ['debug', 'release'].map((kind) => path.join(ROOT, 'target', kind, TR.EXE_NAME));
const exe = built.find((f) => fs.existsSync(f));
const fresh = exe ? runFreshGate(exe, [], { stdio: 'pipe' }) : null;
const cannot = !exe ? `no built server: ${built.join(', ')}`
  : fresh.status !== 0 ? `${exe} is not built from these sources:\n${fresh.stdout}${fresh.stderr}` : false;
const skip = cannot && !process.env.CI ? cannot : false;

let server = null, browser = null, folder = null, page;

/** The website beside the server, as scripts/sync-web-root.sh lays it out, without the pictures of assets/. */
function layOut(client) {
  for (const part of ['chat', 'shared', 'pages']) fs.cpSync(path.join(WEB, part), path.join(client, part), { recursive: true });
  for (const f of fs.readdirSync(path.join(WEB, 'pages'))) {
    if (f.endsWith('.html')) fs.copyFileSync(path.join(WEB, 'pages', f), path.join(client, f));
  }
  execFileSync(process.execPath, [path.join(ROOT, 'scripts', 'page-words.js'), '--out', path.join(client, 'shared', 'words')], { stdio: 'pipe' });
}

before(async () => {
  if (skip) return;
  assert.ok(!cannot, cannot);
  const port = await TR.freePort();
  // The server takes a page's connection from the addresses it is told are its own (src/relay/origins.rs).
  server = await TR.startRelay({
    sourceExe: exe, expectSha256: fresh.result.exe_sha256, prefix: 'newcomer-web-', port,
    env: { ALLOWED_ORIGINS: `http://127.0.0.1:${port}` },
  });
  assert.ok(server.health, 'the server does not answer:\n' + server.logText().slice(-3000));
  layOut(path.join(server.dir, 'client'));
  browser = await PW.openBrowser();
  assert.ok(browser, 'no Chrome, Chromium or Edge here');
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  page = { cdp: (m, p = {}) => browser.cdp(m, p, sessionId), run: (fn, ...args) => PW.run(browser.cdp, sessionId, fn, ...args) };
  await page.cdp('Page.enable');
  await page.cdp('Runtime.enable');
  await page.cdp('Emulation.setDeviceMetricsOverride', { width: 1280, height: 900, deviceScaleFactor: 1, mobile: false });
  await page.cdp('Page.addScriptToEvaluateOnNewDocument', { source: 'window.__wrong = [];'
    + "addEventListener('error', (e) => __wrong.push(e.message)); addEventListener('unhandledrejection', (e) => __wrong.push(String(e.reason && e.reason.message || e.reason)));" });
});

after(async () => {
  if (browser) browser.close();
  if (server) await server.stop();
  if (folder) fs.rmSync(folder, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
});

/** Ask the page until `good`, and say what it looked like when that never came. */
async function seen(what, ask, good = Boolean, ...args) {
  const got = await PW.until(() => page.run(ask, ...args), good, LIMIT);
  if (good(got)) return got;
  const shot = path.join(process.env.NEWCOMER_SHOTS || SCRATCH.dir(), 'newcomer.png');
  fs.writeFileSync(shot, Buffer.from((await page.cdp('Page.captureScreenshot', { format: 'png' })).data, 'base64'));
  const wrong = await page.run(() => ({ at: location.href, wrong: window.__wrong, says: document.body.innerText.slice(0, 1500) }));
  assert.fail(`${what}: ${JSON.stringify(got)}\nthe page: ${JSON.stringify(wrong)}\na picture: ${shot}\nthe server:\n${server.logText().slice(-3000)}`);
}

/** Where the middle of what `pick` finds stands, in view. */
const middle = (pick) => page.run((how) => {
  const e = document.querySelector(how);
  e.scrollIntoView({ block: 'center' });
  const r = e.getBoundingClientRect();
  return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
}, pick);
const mouse = (type, at) => page.cdp('Input.dispatchMouseEvent', { type, ...at, button: 'left', buttons: type === 'mouseReleased' ? 0 : 1, clickCount: 1 });
/** Name the button in `where` that says the words of `key`: one made in script carries nothing else to find it by. */
const named = (where, key, name) => page.run((w, k, n) => {
  const b = [...document.querySelectorAll(w + ' button')].find((x) => x.offsetParent && x.textContent.trim() === i18n.t(k));
  if (b) b.dataset.test = n;
  return !!b;
}, where, key, name);
async function press(pick) {
  const at = await middle(pick);
  await mouse('mousePressed', at);
  await mouse('mouseReleased', at);
}
async function type(words) {
  await page.cdp('Input.insertText', { text: words });
  await page.cdp('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r' });
  await page.cdp('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13 });
}

/** The tables of the database at `file` that hold any of `marks`, and in each such row which columns (with the row's
 *  `kind` where it has one); each table is read whole. */
function holds(file, marks) {
  process.removeAllListeners('warning');
  const { DatabaseSync } = require('node:sqlite');
  const db = new DatabaseSync(file);
  const raw = marks.flatMap((m) => [Buffer.from(m, 'utf8'), ...(/^[0-9a-f]{32,}$/.test(m) ? [Buffer.from(m, 'hex')] : [])]);
  const has = (v) => (typeof v === 'string' ? marks.some((m) => v.includes(m))
    : v instanceof Uint8Array ? raw.some((m) => Buffer.from(v.buffer, v.byteOffset, v.byteLength).includes(m)) : false);
  const found = {};
  let tables = 0;
  for (const { name } of db.prepare("SELECT name FROM sqlite_master WHERE type = 'table'").all()) {
    tables++;
    const rows = db.prepare(`SELECT * FROM "${name}"`).all()
      .map((row) => ({ kind: row.kind, in: Object.keys(row).filter((column) => has(row[column])) }))
      .filter((row) => row.in.length)
      .map((row) => [row.kind, ...row.in].filter(Boolean).join(': '));
    if (rows.length) found[name] = rows;
  }
  db.close();
  return { found, tables };
}

/** Copy the running server's database, its log of late writes with it, and read the copy. */
function holdsNow(marks) {
  folder = folder || fs.mkdtempSync(path.join(SCRATCH.dir(), 'newcomer-db-'));
  for (const end of ['', '-wal', '-shm']) fs.rmSync(path.join(folder, 'copy.db' + end), { force: true });
  for (const end of ['', '-wal']) {
    if (fs.existsSync(server.dbPath + end)) fs.copyFileSync(server.dbPath + end, path.join(folder, 'copy.db' + end));
  }
  return holds(path.join(folder, 'copy.db'), marks);
}

test('a newcomer reads the age, joins by the chat\'s entry form, speaks, erases the account, and the server keeps nothing of them', { skip, timeout: 600000 }, async () => {
  // The way the welcome step leads somebody who says they have an account, and who then finds they have not.
  await page.cdp('Page.navigate', { url: `${server.httpUrl}/chat#restore` });
  await seen('the window for the 24 words', () => !!document.querySelector('#login-restore-overlay button'));
  assert.ok(await named('#login-restore-overlay', 'common.cancel', 'cancel'), 'that window has a Cancel');
  await press('[data-test=cancel]');

  const form = await seen('the entry form with how old one must be', (age) => {
    const box = document.getElementById('name-input'), line = [...document.querySelectorAll('#login-screen *')].filter((e) => e.textContent.trim() === i18n.t('rules.age_line', { age }));
    const r = line.length && line[line.length - 1].getBoundingClientRect();
    return { name: !!box && !!box.offsetParent, line: !!r && r.height > 0 && r.top >= 0 && r.bottom <= innerHeight, yes: localStorage.getItem('humanity_old_enough') };
  }, (d) => d.name && d.line, AGE);
  assert.equal(form.yes, null, 'nobody has said yes yet');

  await press('#name-input');
  await type(NAME);
  await seen('the newcomer is in', () => document.getElementById('chat-screen').style.display !== 'none' && !document.getElementById('msg-input').disabled);
  assert.equal(await page.run(() => localStorage.getItem('humanity_old_enough')), String(AGE), 'entering is the yes, kept in this browser');

  await press('#msg-input');
  await type(SAID);
  const key = await seen('what the newcomer said', (said) => {
    const row = [...document.querySelectorAll('.message[data-from]')].find((m) => m.textContent.includes(said));
    return row ? row.dataset.from : '';
  }, Boolean, SAID);
  assert.match(key, /^[0-9a-f]{64,}$/, 'their key');
  const { didFor } = await import(pathToFileURL(path.join(ROOT, 'web', 'shared', 'org-log.js')));
  const did = didFor(new Uint8Array(Buffer.from(key, 'hex')), require('../../web/shared/blake3.js').hash);
  // By their name, their key, the start of their key, and the short name the server makes of it.
  const marks = [NAME, key, key.slice(0, 32), did];
  let now;
  for (const end = Date.now() + LIMIT.limit; ; await new Promise((r) => setTimeout(r, 3000))) {
    now = holdsNow(marks);
    if ((now.found.messages && now.found.registered_names) || Date.now() > end) break;
  }
  assert.ok(now.found.messages && now.found.registered_names, `the server knows them while they are there, so this reading finds them: ${JSON.stringify(now)}`);

  // The account's own menu, its Erase, five seconds held, and the name typed.
  await page.run(() => toggleIdentityMenu());
  await seen('the account menu', () => { const b = document.querySelector('#account-data-controls button'); return !!b && !!b.offsetParent; });
  assert.ok(await named('#account-data-controls', 'privacy.erase.button', 'erase'), 'the account menu has Erase');
  await press('[data-test=erase]');
  await seen('the question before the erase', () => { const b = document.querySelector('.hold-confirm-go'); return !!b && !!b.offsetParent; });
  const go = await middle('.hold-confirm-go');
  await mouse('mousePressed', go);
  let answered = false;
  for (const end = Date.now() + LIMIT.limit; !answered && Date.now() < end; await new Promise((r) => setTimeout(r, 200))) {
    answered = await page.cdp('Page.handleJavaScriptDialog', { accept: true, promptText: NAME }).then(() => true, () => false);
  }
  await mouse('mouseReleased', go);
  assert.ok(answered, 'the page asks for the name before it erases');
  await seen('the account is erased, and the entry form is back', () => document.getElementById('login-screen').style.display !== 'none'
    && localStorage.getItem('humanity_account_erased') === 'erased' && !localStorage.getItem('humanity_name'));

  const file = server.dbPath;
  server.kill();
  const left = holds(file, marks);
  assert.ok(left.tables > 20, `the whole database was read: ${left.tables} tables`);
  assert.deepEqual(left.found, {}, 'nothing of them is left on the server');
  assert.deepEqual(await page.run(() => window.__wrong), [], 'the page had no error on the way');
});
