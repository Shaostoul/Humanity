// Messages that reach a closed phone, on the website (2026-11-30, docs/design/notifications.md
// section 13, gaps C1 and C10 of docs/design/mobile-pilot.md):
//  1. The iPhone card ("Add to Home Screen to get message notifications"): wanted on iOS in a
//     browser that is not the Home Screen app, never on Android or a computer, never once
//     dismissed, and still shown when storage throws (a private window).
//  2. It is drawn only on the chat page: chat-notify.js, which draws it, is loaded by no other page.
//  3. Its words, and the join page's, are keys in data/i18n/en.json.
//  4. The join page builds the app's link exactly as data/links/kinds.json's join kind reads it (the
//     scheme, the path, the parameter names, the required one present), joins its own server when
//     the link names none or names one with a login before its host, and its Android button falls
//     back to the Download page when the app is not there.
//  5. A group invitation (chatpeople's [[hum:group-invite:v1]]<ticket>) never shows its ticket in a
//     notice or the list, even with "who and the message": "Invitation to <group>", as the app's
//     notice says it; every other message's words pass as they are.
//  6. The /add page's Open in the HumanityOS app (Android) hands the app the add link exactly as
//     data/links/kinds.json's add kind reads it.
//
// Run: node --test scripts/tests/chat-reach-web.test.js   (in `just rig-tests`)
//
// Red first, 2026-11-30, each by breaking the code and watching the named assertion fail:
//  1: iosHomeCardWanted without its standalone check ("opened from the Home Screen: no card");
//  2: chat-notify.js added to web/pages/settings.html for the check ("only the chat page loads
//     chat-notify.js"); 4: linkFor writing `srv=` ("the join kind's parameters"), and serverOf
//     without the `@` refusal ("a login before the host is not joined"); 5: shownText passing every
//     text as it is ("the group name, as the app says it"); 6: appLink writing `srv=` ("srv is one
//     of the add kind's parameters").

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const read = (p) => fs.readFileSync(path.join(WEB, p), 'utf8').replace(/\r\n/g, '\n');
const en = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
const kinds = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'links', 'kinds.json'), 'utf8'));
const words = (key) => key.split('.').reduce((o, k) => (o && typeof o === 'object' ? o[k] : undefined), en);

/** A function sliced out of a script as it is, from `function name(` to its closing brace. */
function sliceFunction(src, name) {
  const start = src.indexOf('  function ' + name + '(');
  assert.ok(start >= 0, 'no function ' + name);
  const end = src.indexOf('\n  }\n', start);
  assert.ok(end > start, 'no end for ' + name);
  return src.slice(start, end + 4);
}

function iosRule() {
  const src = read('chat/chat-notify.js');
  const ctx = {};
  vm.createContext(ctx);
  vm.runInContext("var IOS_CARD_KEY = 'hos_ios_home_card';\n" + sliceFunction(src, 'iosHomeCardWanted'), ctx);
  return ctx.iosHomeCardWanted;
}

const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1';
const ANDROID = 'Mozilla/5.0 (Linux; Android 13; CPH2387) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0 Mobile Safari/537.36';
const DESKTOP = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0 Safari/537.36';
const win = (standalone) => ({ matchMedia: () => ({ matches: standalone }) });
const store = (v) => ({ getItem: () => v });

test('the iPhone card is wanted on iOS outside the Home Screen app, and nowhere else', () => {
  const wanted = iosRule();
  assert.strictEqual(wanted({ userAgent: IPHONE }, win(false), store(null)), true, 'an iPhone in Safari: the card');
  assert.strictEqual(wanted({ userAgent: IPHONE }, win(true), store(null)), false, 'opened from the Home Screen: no card');
  assert.strictEqual(wanted({ userAgent: IPHONE, standalone: true }, win(false), store(null)), false, "Safari's own standalone flag: no card");
  assert.strictEqual(wanted({ userAgent: IPHONE }, win(false), store('1')), false, 'dismissed: no card');
  assert.strictEqual(wanted({ userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)', platform: 'MacIntel', maxTouchPoints: 5 }, win(false), store(null)), true, 'an iPad says it is a Mac with a touch screen');
  assert.strictEqual(wanted({ userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)', platform: 'MacIntel', maxTouchPoints: 0 }, win(false), store(null)), false, 'a Mac: no card');
  assert.strictEqual(wanted({ userAgent: ANDROID }, win(false), store(null)), false, 'Android has the app and Web Push without it: no card');
  assert.strictEqual(wanted({ userAgent: DESKTOP }, win(false), store(null)), false, 'a computer: no card');
  assert.strictEqual(wanted({ userAgent: IPHONE }, win(false), { getItem: () => { throw new Error('private'); } }), true, 'storage that throws still shows it');
});

test('only the chat page loads chat-notify.js, which draws the card, and its words are keys', () => {
  const pages = [];
  const walk = (dir) => {
    for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
      const p = path.join(dir, e.name);
      if (e.isDirectory()) walk(p);
      else if (e.name.endsWith('.html') && /<script[^>]*src="[^"]*chat-notify\.js/.test(fs.readFileSync(p, 'utf8'))) pages.push(path.relative(WEB, p).replace(/\\/g, '/'));
    }
  };
  walk(WEB);
  assert.deepStrictEqual(pages, ['chat/index.html'], 'only the chat page loads chat-notify.js');
  const src = read('chat/chat-notify.js');
  assert.ok(/function wire\(\) \{[^}]*showIosHomeCard\(\);/.test(src), 'the chat page draws the card when it wires up');
  for (const key of ['ios_home_title', 'ios_home_step1', 'ios_home_step2', 'ios_home_why', 'ios_home_dismiss', 'ios_home_dismiss_hint']) {
    assert.ok(src.includes("'notifications." + key + "'"), 'the card uses notifications.' + key);
    assert.ok(typeof words('notifications.' + key) === 'string', 'notifications.' + key + ' is not in en.json');
  }
});

function joinPage(href, ua) {
  const ctx = {
    URL,
    encodeURIComponent,
    location: new URL(href),
    navigator: { userAgent: ua || ANDROID },
    document: { readyState: 'loading', addEventListener: () => {} },
  };
  ctx.window = ctx;
  vm.createContext(ctx);
  vm.runInContext(read('pages/join-app.js'), ctx);
  return ctx.HosJoin;
}

test("the join page builds the app's link as the data file's join kind reads it", () => {
  const join = kinds.kinds.find((k) => k.id === 'join');
  assert.ok(join, 'data/links/kinds.json has the join kind');
  const J = joinPage('https://village.example/join?name=Barangay%20San%20Isidro');
  const s = J.serverOf('https://village.example/join?name=Barangay%20San%20Isidro');
  assert.strictEqual(s.server, 'https://village.example', "with no server named, the page's own");
  assert.strictEqual(s.name, 'Barangay San Isidro');
  const link = J.linkFor(s);
  const [scheme, rest] = link.split('://');
  assert.strictEqual(scheme, kinds.scheme, "the data file's scheme");
  const [p, query] = rest.split('?');
  assert.strictEqual(p, join.path, "the join kind's path");
  const params = new URLSearchParams(query);
  const names = join.params.map((x) => x.name);
  for (const name of params.keys()) assert.ok(names.includes(name), "the join kind's parameters: " + name + ' is not one');
  for (const x of join.params.filter((x) => x.required)) assert.ok(params.get(x.name), 'the required ' + x.name + ' is in the link');
  assert.strictEqual(params.get('server'), 'https://village.example');
  assert.strictEqual(params.get('name'), 'Barangay San Isidro');

  const unnamed = J.serverOf('https://village.example/join');
  assert.strictEqual(unnamed.name, 'village.example', 'no name: the host');
  assert.ok(!J.linkFor(unnamed).includes('name='), 'no name in the link when none was given');
  assert.strictEqual(J.serverOf('https://village.example/join?server=https%3A%2F%2Fother.example%2F').server, 'https://other.example', 'a named server, its slash taken off');
  assert.strictEqual(J.serverOf('https://village.example/join?server=https%3A%2F%2Fvillage.example%40evil.example').server, 'https://village.example', 'a login before the host is not joined');
  assert.strictEqual(J.serverOf('https://village.example/join?server=javascript%3Aalert(1)').server, 'https://village.example', 'not an address: the page\'s own server');
  assert.strictEqual(J.serverOf('https://village.example/join?name=%07A%0Ab').name, 'A\nb'.replace(/\n/g, ''), 'control characters removed from the name');

  const intent = J.intentFor(s, 'https://village.example/download');
  assert.ok(intent.startsWith('intent://join?server='), 'the intent form of the same link');
  assert.ok(intent.includes(';scheme=' + kinds.scheme + ';'), 'with its scheme');
  assert.ok(intent.includes(';package=us.united_humanity.humanityos;'), "with the app's package, so no other app takes it");
  assert.ok(intent.includes(';S.browser_fallback_url=' + encodeURIComponent('https://village.example/download') + ';end'), 'the Download page without the app');
  for (const key of ['heading', 'address', 'open_app', 'open_app_hint', 'get_app', 'web_chat', 'iphone', 'privacy', 'copy', 'copy_hint', 'copied']) {
    assert.ok(typeof words('join_page.' + key) === 'string', 'join_page.' + key + ' is not in en.json');
  }
});

/** chat-notify.js's shownText over the real chat-people.js parseInvite and en.json's words. */
function shownTextOf() {
  const src = read('chat/chat-notify.js');
  const people = require(path.join(WEB, 'chat', 'chat-people.js'));
  const T = (key, vars) => String(words(key)).replace(/\{\{(\w+)\}\}/g, (_, k) => (vars && vars[k] !== undefined ? vars[k] : ''));
  const ctx = { String, window: { hosPeople: people }, T };
  vm.createContext(ctx);
  const marker = src.match(/var INVITE_MARKER = '([^']+)';/);
  assert.ok(marker, 'chat-notify.js names the invitation marker');
  vm.runInContext("var INVITE_MARKER = '" + marker[1] + "';\n" + sliceFunction(src, 'shownText'), ctx);
  return { shownText: ctx.shownText, marker: marker[1], people };
}

test("a group invitation's ticket never shows in a notice: its group's name does", () => {
  const { shownText, marker, people } = shownTextOf();
  assert.strictEqual(marker, people.INVITE_MARKER, "chat-notify.js's marker is chat-people.js's");
  const ticket = Buffer.from(JSON.stringify({ v: 1, g: 'grp-1', n: 'Garden club', i: 'invite-id', s: 'signature' })).toString('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
  const text = marker + ticket;
  assert.ok(people.parseInvite(text), 'the stand-in ticket reads as an invitation');
  const shown = shownText(text);
  assert.strictEqual(shown, 'Invitation to Garden club', 'the group name, as the app says it');
  assert.ok(!shown.includes(ticket) && !shown.includes('[[hum:'), 'nothing of the ticket or the marker');
  assert.strictEqual(shownText(marker + 'not-a-ticket!'), 'Invitation to a group', 'an unreadable ticket still shows none of it');
  assert.strictEqual(shownText('see you at the garden'), 'see you at the garden', 'other words pass as they are');
  const src = read('chat/chat-notify.js');
  const decide = sliceFunction(src, 'decide');
  const cleaned = decide.indexOf('c = Object.assign({}, c, { text: shownText(c.text) });');
  assert.ok(cleaned > 0, 'decide cleans the text first');
  assert.ok(cleaned < decide.indexOf('listAdd(') && cleaned < decide.indexOf('R.words('), 'before the list keeps it and the notice says it');
});

test("the /add page's app button hands the app the add link as the data file's add kind reads it", () => {
  const add = kinds.kinds.find((k) => k.id === 'add');
  assert.ok(add, 'data/links/kinds.json has the add kind');
  const { appLink } = require(path.join(WEB, 'pages', 'add-app.js'));
  const code = '3yQfA1b2C3d4E5f6G7h8J9';
  const intent = appLink('https://village.example', code, 'https://village.example/download');
  const m = intent.match(/^intent:\/\/([^?#]+)\?([^#]*)#Intent;scheme=([^;]+);package=([^;]+);S\.browser_fallback_url=([^;]+);end$/);
  assert.ok(m, 'an intent link: ' + intent);
  assert.strictEqual(m[1], add.path, "the add kind's path");
  assert.strictEqual(m[3], kinds.scheme, "the data file's scheme");
  assert.strictEqual(m[4], 'us.united_humanity.humanityos', "the app's package");
  assert.strictEqual(decodeURIComponent(m[5]), 'https://village.example/download', 'the Download page without the app');
  const params = new URLSearchParams(m[2]);
  for (const name of params.keys()) assert.ok(add.params.some((x) => x.name === name), name + " is one of the add kind's parameters");
  for (const x of add.params.filter((p) => p.required)) assert.ok(params.get(x.name), 'the required ' + x.name + ' is there');
  assert.strictEqual(params.get('server'), 'https://village.example');
  assert.strictEqual(params.get('code'), code);
  const html = read('pages/add.html');
  assert.ok(/id="add-open-app"[^>]*hidden/.test(html), 'the app button is hidden until the page knows it is on Android');
});
