// The website's chat button and chat box (docs/design/navigation-redesign.md 13.17, 2026-12-18):
// the mirror of the desktop app's src/gui/chat_box.rs and widgets/chat_button.rs, drawn by
// web/shared/shell.js. The operator: "I think the bell should just open chat. ... Then we could
// just have a resizable box appear for the chat at the bottom right. Like the button expands."
//
// Run: node --test scripts/tests/chat-box-web.test.js
//
// What it proves, with shell.js run whole as a page loads it (wip-shell-harness.js):
//  1. On a computer's page the button opens the box, which holds the Chat page itself
//     (/chat/?box=1), its corner closes it again, and whether it is open is kept.
//  2. On the Chat page the button goes back to where you were (only an address of this site); on a
//     phone it opens the Chat page and remembers the page it was opened from.
//  3. The box's size is held in its room as chat_box.rs `place` holds it.
//  4. With the four corners the button stands on its band, on the outside of Society's end, and the
//     number is the bell's alone (13.28).
//  5. The counts the chat tells (chat-notify.js renderCounts) reach the button's pill, dot and
//     words, from the Chat page itself or from the box's own frame only.
//  6. Inside the box the page is the chat alone: no button, no corners, and its Alt+C (or its
//     corner, were it shown) asks the page around it to close the box.
//  7. Alt+C, from data/keybindings/web.json, presses the button.
//
// The box's look (where it stands, the tint round it, the grips) is CSS, looked at in a browser;
// HOS_WEB_DIR points the shell at another copy of web/ (how each was seen red).
//
// Seen red 2026-12-18, each by breaking shell.js once and running this file: chatPress without its
// toggle ("pressed: the box is open"); chatGoBack without the //-check ("an address of another site
// goes Home"); chatBoxPlace with no share cap ("never wider than nine tenths of the window");
// navCornersApply without the band ("the band stands between the free middle and Society");
// the message listener without its frame check ("another frame's counts are not the chat's");
// navTopBar without its box check ("inside the box: no corners"); the dispatcher without `acts`
// ("Alt+C opens the box").

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const { loadShell, t } = require('./wip-shell-harness.js');

const SETTINGS = 'humanity_settings';
const KEPT = 'hos_chat_box';

/** Every element the shell made with `cls` among its classes. */
function made(shell, cls) {
  return shell.appended.filter((e) => String(e.className || '').split(/\s+/).includes(cls));
}

/** A page, laid out enough for the box: the window's size, the strip's height, and the shell's
 *  chat buttons found by class as a page's querySelectorAll finds them. */
function page(opts = {}) {
  const shell = loadShell(Object.assign({ icons: true }, opts));
  const c = shell.ctx;
  c.innerHeight = opts.height || 900;
  shell.html.clientWidth = opts.width || 1400;
  c.getComputedStyle = () => ({ getPropertyValue: (k) => (k === '--hos-wip-h' ? '26px' : '') });
  c.document.querySelectorAll = (sel) => (sel === '.hos-chat-any' ? made(shell, 'hos-chat-any') : []);
  return shell;
}

/** The rows' button: the one fixed under the nav. */
function rowsButton(shell) {
  return made(shell, 'hos-chat-btn').find((e) => e.id === 'hos-chat-button');
}

function click(el) {
  (el.listeners.click || []).forEach((f) => f({ preventDefault() {}, stopPropagation() {} }));
}

const kept = (shell) => JSON.parse(shell.local.get(KEPT) || '{}');

test('1. on a page the button opens the box with the chat in it, its corner closes it, and it is kept', () => {
  const shell = page({ local: { [SETTINGS]: { nav_top_bar: 'rows' } } });
  const btn = rowsButton(shell);
  assert.ok(btn, 'the rows\' chat button, under the nav');
  assert.strictEqual(btn.attrs['aria-label'], t('chat_box.button'));
  assert.strictEqual(btn.attrs['data-tip-desc'], t('chat_box.button_hint'));
  assert.strictEqual(made(shell, 'hos-chat-box').length, 0, 'no box until it is opened');
  click(btn);
  assert.strictEqual(kept(shell).open, true, 'pressed: the box is open');
  const box = made(shell, 'hos-chat-box')[0];
  assert.ok(box && box.hidden === false, 'the box shows');
  const frame = made(shell, 'hos-chat-box-frame')[0];
  assert.strictEqual(frame.attrs.src, '/chat/?box=1', 'the Chat page itself, one chat');
  assert.strictEqual(shell.rootStyle['--hos-box-w'], '440px', 'its size, where the box and the tint read it');
  assert.ok('data-chat-box-open' in shell.html.attrs, 'the page knows it is open (the tint keeps off it)');
  assert.strictEqual(btn.attrs['aria-expanded'], 'true', 'the button says the box is open');
  const corner = made(shell, 'hos-chat-btn').find((e) => e.attrs['data-chat-kind'] === 'box');
  assert.ok(corner, 'the box\'s top-left corner is the chat button');
  assert.strictEqual(corner.attrs['data-tip-desc'], t('chat_box.close_hint'));
  click(corner);
  assert.strictEqual(kept(shell).open, false, 'its corner closes it');
  assert.strictEqual(box.hidden, true, 'hidden, its chat kept connected');
  assert.ok(!('data-chat-box-open' in shell.html.attrs));
  // Opened again on the next page: it is kept.
  const next = page({ local: { [KEPT]: { open: true, width: 500, height: 400 } } });
  next.readDone();
  assert.ok(made(next, 'hos-chat-box')[0], 'kept open: the next page shows it');
  assert.strictEqual(next.rootStyle['--hos-box-w'], '500px', 'at its kept size');
});

test('2. on Chat the button goes back; on a phone it opens Chat', () => {
  const chat = page({ path: '/chat', session: { hos_chat_from: '/pages/notes.html' } });
  const btn = rowsButton(chat);
  assert.strictEqual(btn.attrs['data-tip-desc'], t('chat_box.button_hint_chat'));
  assert.strictEqual(btn.attrs['aria-expanded'], 'true', 'on Chat it is lit, as the desktop\'s is');
  click(btn);
  assert.strictEqual(chat.ctx.location.href, '/pages/notes.html', 'back to the page Chat was opened from');
  assert.strictEqual(made(chat, 'hos-chat-box').length, 0, 'never a box on Chat');
  const away = page({ path: '/chat', session: { hos_chat_from: '//elsewhere.example/x' } });
  click(rowsButton(away));
  assert.strictEqual(away.ctx.location.href, '/', 'an address of another site goes Home');
  const phone = page({ path: '/pages/tasks.html' });
  phone.ctx.matchMedia = () => ({ matches: true, addEventListener() {} });
  click(rowsButton(phone));
  assert.strictEqual(phone.ctx.location.href, '/chat', 'a phone opens the Chat page');
  assert.strictEqual(phone.session.get('hos_chat_from'), '/pages/tasks.html', 'and remembers where it was');
  assert.strictEqual(made(phone, 'hos-chat-box').length, 0, 'never a box on a phone');
});

test('3. the box is held in its room as the desktop holds it', () => {
  const shell = page();
  const place = shell.ctx.hosChatBox.place;
  const at = (room, w, h) => JSON.parse(JSON.stringify(place(room, w, h)));
  assert.deepStrictEqual(at({ width: 1400, height: 800 }, 440, 480), { width: 440, height: 480 }, 'its size where it fits');
  assert.strictEqual(at({ width: 1000, height: 800 }, 2000, 480).width, 900, 'never wider than nine tenths of the window');
  assert.strictEqual(at({ width: 1400, height: 800 }, 100, 100).width, 320, 'never narrower than the least');
  assert.strictEqual(at({ width: 1400, height: 800 }, 100, 100).height, 240, 'never shorter than the least');
  assert.strictEqual(at({ width: 300, height: 800 }, 440, 480).width, 300, 'a window narrower than the least: all of it');
  assert.strictEqual(at({ width: 1400, height: 200 }, 440, 480).height, 200, 'never taller than its room');
});

test('4. with the four corners the button stands on its band, outside Society\'s end', () => {
  const shell = page({ local: { [SETTINGS]: { nav_top_bar: 'Corners' } } });
  const order = shell.appended.filter((e) => /hos-bar-gap|hos-band-chat|hos-sec/.test(String(e.className)) && (e.attrs['data-corner'] === 'bottom_right' || /hos-bar-gap|hos-band-chat/.test(String(e.className))));
  const names = order.map((e) => (/hos-band-chat/.test(e.className) ? 'chat' : /hos-bar-gap/.test(e.className) ? 'gap' : 'society'));
  assert.deepStrictEqual(names.slice(-3), ['gap', 'chat', 'society'], 'the band stands between the free middle and Society');
  const band = made(shell, 'hos-band-chat')[0];
  assert.strictEqual(band.attrs['aria-label'], t('chat_box.button'));
  assert.strictEqual(band.attrs['data-tip-desc'], t('chat_box.button_hint_corners'));
  // The number is on the bell, once; the chat button keeps the dot of a conversation unread.
  const bell = made(shell, 'hos-band-bell')[0];
  const says = (e) => e.attrs['aria-label'];
  // Its two numbers (13.32, 2026-12-25): from people above it, from the game below it; none for nothing, and 9+.
  // Seen red 2026-12-25 with a zero drawn and with the two the other way round.
  let before = 0;
  const numbers = () => made(shell, 'hos-bell-n').slice(before).map((e) => [e.attrs['data-place'], e.textContent, e.style.color, e.attrs['aria-hidden']]);
  const waits = (people, game) => { before = made(shell, 'hos-bell-n').length; shell.fire('hos-chat-counts', { type: 'hos-chat-counts', detail: { unseen: people + game, groups: [people, game], chats: 0 } }); };
  const named = (...each) => t('common.label_value', { label: t('notifications.channel'), value: each.join(t('common.clause_separator')) });
  const people = (n) => t('notifications.count_people', { count: String(n) }), game = (n) => t('notifications.count_game', { count: String(n) });
  waits(3, 2);
  assert.strictEqual(says(bell), named(people(3), game(2)), 'the bell says how many of each');
  assert.deepStrictEqual(numbers(), [['above', '3', 'var(--realm-life-number)', 'true'], ['below', '2', 'var(--realm-play-number)', 'true']], 'people\'s above it in Life\'s color, the game\'s below it in Play\'s');
  waits(0, 12);
  assert.strictEqual(says(bell), named(game(12)), 'only what waits is said');
  assert.deepStrictEqual(numbers().map((n) => n.slice(0, 2)), [['below', '9+']], 'no zero, and past nine, 9+');
  assert.strictEqual(says(band), t('chat_box.button'), 'not on the chat button too');
  assert.strictEqual(made(shell, 'hos-chat-pill').length, 0, 'nor a third number in the window');
  shell.fire('hos-chat-counts', { type: 'hos-chat-counts', detail: { unseen: 0, chats: 2 } });
  assert.strictEqual(says(bell), t('notifications.channel'), 'none waiting: no number, whatever is unread');
  assert.strictEqual(says(band), t('chat_box.button') + ', ' + t('chat_box.unread_conversations', { count: '2' }), 'a conversation unread: the chat button\'s');
  const css = fs.readFileSync(path.join(WEB, 'shared', 'shell.js'), 'utf8');
  assert.match(css, /:root\[data-topbar="corners"\] #hos-chat-button[^{]*\{ display: none !important; \}/, 'the rows\' button gives way to the band');
  assert.match(css, /\.hos-band-clock, \.hos-band-download, \.hos-band-chat \{ --hos-band: var\(--realm\);/, 'the band in its corner\'s colour, Society\'s');
  // The box's edge and its inward tint: the chat's own realm, Society's blue (corners.rs chat_colour).
  assert.strictEqual(shell.rootStyle['--hos-chat-realm'], 'var(--realm-society)', 'the chat\'s realm colour, for the box');
  assert.match(css, /:root\[data-topbar="corners"\] \.hos-chat-box \{ border: [^;]*var\(--hos-chat-realm/, 'the box edged in it');
});

test('5. the counts reach the button: the pill, the dot and the words, from the chat only', () => {
  const shell = page({ local: { [SETTINGS]: { nav_top_bar: 'rows' } } });
  const btn = rowsButton(shell);
  shell.fire('hos-chat-counts', { type: 'hos-chat-counts', detail: { unseen: 3, chats: 1 } });
  assert.strictEqual(btn.attrs['aria-label'], t('chat_box.button') + ', ' + t('chat_box.button_notices', { count: '3' }) + ', ' + t('chat_box.unread_conversations', { count: '1' }));
  const pills = made(shell, 'hos-chat-pill');
  assert.strictEqual(pills[pills.length - 1].textContent, '3', 'the pill: the notices not opened');
  shell.fire('hos-chat-counts', { type: 'hos-chat-counts', detail: { unseen: 0, chats: 2 } });
  assert.ok(made(shell, 'hos-chat-dot').length > 0, 'no notice waiting: the dot for a conversation unread');
  shell.fire('hos-chat-counts', { type: 'hos-chat-counts', detail: { unseen: 150, chats: 0 } });
  assert.strictEqual(made(shell, 'hos-chat-pill').pop().textContent, '99+', 'then 99+');
  // From the box's frame: its counts, and nobody else's.
  click(btn);
  const box = made(shell, 'hos-chat-box')[0];
  const chatWindow = {};
  box.querySelector('iframe').contentWindow = chatWindow;
  const origin = 'https://united-humanity.us';
  shell.fire('message', { origin, source: {}, data: { type: 'hos-chat-counts', unseen: 7, chats: 0 } });
  assert.notStrictEqual(shell.ctx.hosChatBox.counts().unseen, 7, 'another frame\'s counts are not the chat\'s');
  shell.fire('message', { origin: 'https://elsewhere.example', source: chatWindow, data: { type: 'hos-chat-counts', unseen: 7, chats: 0 } });
  assert.notStrictEqual(shell.ctx.hosChatBox.counts().unseen, 7, 'nor another site\'s');
  shell.fire('message', { origin, source: chatWindow, data: { type: 'hos-chat-counts', unseen: 7, chats: 0 } });
  assert.strictEqual(shell.ctx.hosChatBox.counts().unseen, 7, 'the box\'s chat tells the counts');
  shell.fire('message', { origin, source: chatWindow, data: { type: 'hos-chat-box-close' } });
  assert.strictEqual(kept(shell).open, false, 'and can close its box');
});

test('6. inside the box the page is the chat alone, and asks the page around it to close', () => {
  const inside = page({ path: '/chat/', search: '?box=1', framed: true, local: { [SETTINGS]: { nav_top_bar: 'Corners' } } });
  assert.ok('data-in-chat-box' in inside.html.attrs, 'marked before the first paint');
  assert.strictEqual(inside.ctx.hosNav.topBar(), 'rows', 'inside the box: no corners');
  assert.strictEqual(made(inside, 'hos-corner').length, 0);
  assert.strictEqual(rowsButton(inside), undefined, 'no chat button inside the chat');
  inside.ctx.hosChatBox.press();
  assert.deepStrictEqual(JSON.parse(JSON.stringify(inside.posted)), [{ data: { type: 'hos-chat-box-close' }, origin: 'https://united-humanity.us' }], 'its page closes the box, told on this site only');
  // A visitor's chat goes on to the page that reads it (/chat/read), in the same frame: still the box's.
  const read = page({ path: '/chat/read', framed: true, frameElement: { closest: (sel) => (sel === '#hos-chat-box' ? {} : null) } });
  assert.ok('data-in-chat-box' in read.html.attrs, 'the box\'s, whatever page of the site its frame goes on to');
  assert.ok(!('data-in-chat-box' in page({ path: '/chat/read', framed: true, frameElement: { closest: () => null } }).html.attrs), 'another frame of the site is not the box');
  // The same address as a page of its own is the Chat page, not the box.
  const own = page({ path: '/chat/', search: '?box=1' });
  assert.ok(!('data-in-chat-box' in own.html.attrs), 'not in a frame: the whole page');
});

test('7. Alt+C presses the button (data/keybindings/web.json)', async () => {
  const shell = page();
  await shell.settle();
  const key = (code, alt) => shell.fireDoc('keydown', { key: 'c', code, altKey: alt, ctrlKey: false, shiftKey: false, metaKey: false, target: { closest: () => null }, preventDefault() {} });
  key('KeyC', false);
  assert.notStrictEqual(kept(shell).open, true, 'C alone does nothing');
  key('KeyC', true);
  assert.strictEqual(kept(shell).open, true, 'Alt+C opens the box');
  key('KeyC', true);
  assert.strictEqual(kept(shell).open, false, 'and closes it');
  const typing = { key: 'c', code: 'KeyC', altKey: true, target: { closest: () => ({}) }, preventDefault() {} };
  shell.fireDoc('keydown', typing);
  assert.strictEqual(kept(shell).open, false, 'never while typing');
});
