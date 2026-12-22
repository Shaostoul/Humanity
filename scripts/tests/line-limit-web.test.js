// The website counts a chat line against the limit the relay applies, its role's own, said on
// sign-in (`my_limits`) and with a length refusal (`chat_refused`), not a guessed 2,000
// (2026-10-24). Run: node --test scripts/tests/line-limit-web.test.js
//
// setMyMaxChars and getMaxMsgLength are read out of web/chat/chat-ui.js and run in a vm.
// CHAT_UI=<path> points at another copy. Seen red 2026-10-24 against the chat-ui.js before this:
// "the limit functions are where the test expects them". (The red highlight itself was looked at
// in the browser on a throwaway page running the same code: the first 20 characters plain, the
// rest red on dark red, aligned with the box.)
'use strict';

const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const UI = process.env.CHAT_UI || path.join(__dirname, '..', '..', 'web', 'chat', 'chat-ui.js');
const APP = path.join(__dirname, '..', '..', 'web', 'chat', 'app.js');

function limits(role, room) {
  const src = fs.readFileSync(UI, 'utf8');
  const a = src.indexOf('let myMaxChars = 0;');
  const b = src.indexOf('const MAX_MSG_LENGTH');
  assert.ok(a >= 0 && b > a, 'the limit functions are where the test expects them');
  const ctx = vm.createContext({
    peerData: { me: { role } }, myKey: 'me', Number, Array,
    channelList: (room && room.channels) || [], activeChannel: (room && room.active) || 'global',
    HosRoles: require(path.join(__dirname, '..', '..', 'web', 'shared', 'roles.js')), // as web/chat/index.html loads it (BUG-332)
    document: { getElementById: () => null },
  });
  vm.runInContext(src.slice(a, b).replace('let myMaxChars', 'var myMaxChars') + ';globalThis.__l = { setMyMaxChars, getMaxMsgLength };', ctx);
  ctx.__l.ctx = ctx;
  return ctx.__l;
}

test('before the relay says, the old guess stands; after, its limit is the one counted', () => {
  const l = limits('');
  assert.strictEqual(l.getMaxMsgLength(), 2000, 'the guess before the relay has said');
  l.setMyMaxChars(280);
  assert.strictEqual(l.getMaxMsgLength(), 280, 'an unverified account counts against 280');
  l.setMyMaxChars(0);
  assert.strictEqual(l.getMaxMsgLength(), 280, 'a nonsense limit is ignored');
});

test('the page takes the limit from my_limits and from a length refusal', () => {
  const app = fs.readFileSync(APP, 'utf8');
  assert.match(app, /case 'my_limits':[\s\S]{0,200}setMyMaxChars\(msg\.max_chars\)/);
  assert.match(app, /reason === 'too_long' && msg\.limit && !msg\.channel_limit\) setMyMaxChars\(msg\.limit\)/);
});

// A ROOM'S OWN LONGEST LINE IS COUNTED THERE, AND ONLY THERE (GitHub #85, BUG-602, 2026-12-21). A
// first-time visitor's role allows 280 characters, and #feedback, where newcomers are asked for
// feedback, takes 10,000 (the channel list's `max_chars`): the box counts against 10,000 in
// #feedback and 280 in #global, and a refusal naming #feedback's own limit (`channel_limit`) is not
// taken as mine. The desktop twin: line_limit.rs
// `bug_602_a_rooms_own_longest_line_replaces_my_roles_there_and_only_there`. Seen red 2026-12-21
// against main's chat-ui.js (CHAT_UI): "#feedback's own limit, not my role's" (280, not 10000).
test("BUG-602: a room's own longest line is counted there, and only there", () => {
  const l = limits('', { channels: [{ id: 'global', max_chars: 0 }, { id: 'feedback', max_chars: 10000 }], active: 'global' });
  l.setMyMaxChars(280);
  assert.strictEqual(l.getMaxMsgLength(), 280, "#global: my role's limit");
  l.ctx.activeChannel = 'feedback';
  assert.strictEqual(l.getMaxMsgLength(), 10000, "#feedback's own limit, not my role's");
  l.ctx.activeChannel = 'global';
  assert.strictEqual(l.getMaxMsgLength(), 280, '#global keeps it');
});

// The relay measures room lines only (2026-10-24): a private message, a group's line and the
// scratch pad's are not held to it, so neither the red highlight nor the counter shows there, as
// in the desktop app (src/gui/pages/chat/line_limit.rs `measured`). Seen red against the
// chat-ui.js before this ("lineLimitApplies is where the test expects it").
function applies(view) {
  const src = fs.readFileSync(UI, 'utf8');
  const a = src.indexOf('function lineLimitApplies()');
  const end = a >= 0 ? src.slice(a).search(/\r?\n\}\r?\n/) : -1; // the function's closing brace
  assert.ok(a >= 0 && end > 0, 'lineLimitApplies is where the test expects it');
  const ctx = vm.createContext({
    activeDmPartner: view.dm || null, activeGroupId: view.group || null,
    window: { activeP2pGroup: view.p2p || null }, isScratchPad: () => !!view.scratch,
  });
  vm.runInContext(src.slice(a, a + end) + '\n}\n;globalThis.__a = lineLimitApplies;', ctx);
  return ctx.__a();
}

test('the limit is shown in a room and nowhere it does not apply', () => {
  assert.strictEqual(applies({}), true, 'a room');
  assert.strictEqual(applies({ dm: 'abc' }), false, 'a private message');
  assert.strictEqual(applies({ group: 'g1' }), false, 'a group');
  assert.strictEqual(applies({ p2p: { id: 'p1' } }), false, 'a P2P group');
  assert.strictEqual(applies({ scratch: true }), false, 'the scratch pad');
});

test('a line is counted in characters, as the server counts them', () => {
  const app = fs.readFileSync(APP, 'utf8');
  assert.match(app, /const charCount = Array\.from\(content\)\.length;\s*\n\s*if \(charCount > charLimit\)/, 'the send counts characters');
  const ui = fs.readFileSync(UI, 'utf8');
  assert.match(ui, /updateCharCounter\(Array\.from\(e\.target\.value\)\.length\)/, 'the counter counts characters');
});
