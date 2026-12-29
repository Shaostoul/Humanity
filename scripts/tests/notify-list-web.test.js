// Notifications rung 2 on the website, part 1 (2026-10-31, docs/design/notifications.md): the
// in-app list (the chat's Notices since 2026-12-18), the quiet-hours exceptions, the conversation mute,
// the room's level, the reply / contact-request / Commons kinds, and Settings' Muted list and
// exception switches. The decision itself is the shared cases' (notify-rules-web.test.js); this
// holds the chat's glue to it.
//
// Run: node --test scripts/tests/notify-list-web.test.js   (in `just rig-tests`)
//
// With the real notify-rules.js, events.js and chat-notify.js run in node:vm over a stand-in page,
// socket and localStorage, and functions sliced out of chat-ui.js, chat-privacy.js and
// settings-app.js as they are:
//  1. What the rule lets through is listed and counted; a burst is one entry; a line on screen is
//     not listed; the message is kept only when the person's setting shows it.
//  2. The exceptions arrive with the server's set and are what the rule reads; a change of one on
//     the Settings page goes, alone.
//  3. A muted conversation and a room's level, as the chat keeps them, reach the rule.
//  4. notifyNewMessage names the kind: a mention, else a reply to MY line, else an ordinary line.
//  5. A contact request notifies only when it came live, as its own kind.
//  6. A shared room's line notifies only while live and from someone not blocked.
//  7. Settings: the unread Do Not Disturb section and "Notification Sound" are gone, the two
//     exceptions are there, and the Muted list unmutes.
//  9. The chat button's counts (the notices not opened, the conversations unread) count rooms AND
//     direct messages, as the desktop's chat_box.rs does (2026-12-18).
// 10. The Notices are a place in the chat's list (2026-12-18, the desktop's chat/notices.rs): the
//     row stands just under the scratch pad's with the count; opening it shows the list where a
//     conversation would be and marks them seen; opening a room closes it; an entry opens its
//     conversation.
// 12. What comes from people and what comes from the game are counted apart, for the bell's two numbers, and
//     stand under a heading each (2026-12-25, navigation-redesign.md 13.32).
//
// Red first, 2026-10-31, each by breaking the code and watching the named assertion fail:
//  1: listAdd without the fold ("a burst is one entry"); the text kept for 'name' ("who, never
//     what"); 2: prefsData reading quiet_friends as `!== false` ("off unless the server says
//     on"); 3: loadMutes dropping `people` ("a muted conversation"); 4: the reply test reading
//     `where.reply_from` alone ("a reply to someone else's line"); 5: receiveContactRequest
//     ignoring `live` ("a page of old requests never notifies"); 6: the wrapper without its age
//     check ("a link catching up"); 7: the Muted list's Unmute leaving the mute ("Unmute clears it").
//  9 (2026-12-18): unreadChats counting rooms alone, as it did ("an unread DM: one conversation").
// 10 (2026-12-18): see the test's own comment.

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const read = (p) => fs.readFileSync(path.join(WEB, p), 'utf8').replace(/\r\n/g, '\n');
// Objects made inside a vm context have its prototypes; compare them as plain JSON.
const plain = (v) => JSON.parse(JSON.stringify(v));
const notificationsFile = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'notifications', 'notifications.json'), 'utf8'));

function storage(initial) {
  const m = new Map(Object.entries(initial || {}));
  return {
    getItem: (k) => (m.has(k) ? m.get(k) : null),
    setItem: (k, v) => m.set(k, String(v)),
    removeItem: (k) => m.delete(k),
  };
}

function slice(src, start, endMark) {
  const a = src.indexOf(start);
  assert.ok(a >= 0, 'no ' + start);
  const b = src.indexOf(endMark, a);
  assert.ok(b > a, 'no end for ' + start);
  return src.slice(a, b + endMark.length);
}

/** The chat page's notification pieces over stand-ins, with notifyNewMessage and its globals;
 *  `setup(ctx)` runs before chat-notify.js loads (the page's other scripts come first). */
function chatPage(stored, setup) {
  const sent = [];
  const notices = [];
  const ctx = {
    console, JSON, Math, Date, Object, Array, String, Number, Promise, Map, Set,
    setTimeout: () => 0,
    location: { origin: 'https://example.test' },
    localStorage: storage(stored),
    fetch: () => new Promise(() => {}),
    document: { readyState: 'complete', getElementById: () => null, addEventListener: () => {}, removeEventListener: () => {} },
    addEventListener: () => {},
    addNotice: (text, color) => notices.push({ text, color }),
    i18n: { t: (k) => k, hint: () => {} },
    ws: { readyState: 1, send: (s) => sent.push(JSON.parse(s)) },
    // chat-ui.js's globals notifyNewMessage reads.
    windowFocused: false, unreadCount: 0, startTitleFlash: () => {}, myName: 'Ann', myKey: 'me', goesByHere: () => false,
    activeChannel: 'global', activeDmPartner: null, activeGroupId: null, soundEnabled: true,
    playNotificationChime: () => {},
  };
  ctx.window = ctx;
  ctx.globalThis = ctx;
  vm.createContext(ctx);
  vm.runInContext(read('shared/events.js'), ctx, { filename: 'events.js' });
  vm.runInContext(read('shared/names.js'), ctx, { filename: 'names.js' });
  vm.runInContext(read('shared/notify-rules.js'), ctx, { filename: 'notify-rules.js' });
  ctx.HosNotifyRules.use(notificationsFile);
  if (setup) setup(ctx);
  vm.runInContext(read('chat/chat-notify.js'), ctx, { filename: 'chat-notify.js' });
  vm.runInContext(slice(read('chat/chat-ui.js'), 'function notifyNewMessage(', '\n}\n'), ctx, { filename: 'chat-ui.js#notifyNewMessage' });
  return { ctx, sent, notices };
}

const PREFS = { type: 'notification_prefs_data', dm: true, mentions: true, tasks: true, dnd_start: null, dnd_end: null };
const AWAY = { focused: false, on_screen: false, desktop: true, sound: true };
const dm = (key, text) => ({ kind: 'dm', from_me: false, server: 'https://example.test', room: null, conversation: 'dm:' + key, sender: 'Ben', room_name: '', text, from_friend: false });

test('1. what the rule lets through is listed: a burst is one entry, the screen and the text as chosen', () => {
  const page = chatPage({});
  const N = page.ctx.HosChatNotify;
  N.prefsData(PREFS);
  assert.strictEqual(N.decide(dm('k1', 'meet at noon'), AWAY).list, true);
  assert.strictEqual(N.list().length, 1);
  assert.strictEqual(N.unseen(), 1);
  assert.strictEqual(N.list()[0].text, null, 'who, never what, by default');
  // The burst guard holds a second line inside 5 seconds back (too_soon): not listed.
  assert.strictEqual(N.decide(dm('k1', 'again'), AWAY).why, 'too_soon');
  assert.strictEqual(N.list().length, 1);
  // A line on screen with the tab in front: no entry.
  assert.strictEqual(N.decide(dm('k2', 'x'), { focused: true, on_screen: true, desktop: true, sound: true }).why, 'on_screen');
  assert.strictEqual(N.list().length, 1);
  // The tab in front on another conversation: listed (the focused-window case).
  page.ctx.localStorage.setItem('humanity_settings', JSON.stringify({ 'notif-show': 'name_and_text' }));
  assert.strictEqual(N.decide(dm('k3', 'see you'), { focused: true, on_screen: false, desktop: true, sound: false }).list, true);
  assert.strictEqual(N.list()[0].text, 'see you', 'kept: the person shows the message');
  assert.strictEqual(N.unseen(), 2);
});

test('1b. a later notice for an unseen conversation folds into its entry', () => {
  const page = chatPage({});
  const N = page.ctx.HosChatNotify;
  N.prefsData(PREFS);
  const realNow = Date.now;
  let t = realNow();
  page.ctx.Date.now = () => t; // the burst guard reads seconds; step past it
  try {
    N.decide(dm('k1', 'one'), AWAY);
    t += 10000;
    N.decide(Object.assign(dm('k1', 'two'), { sender: 'Ben B' }), AWAY);
  } finally {
    page.ctx.Date.now = realNow;
  }
  assert.strictEqual(N.list().length, 1, 'a burst is one entry');
  assert.strictEqual(N.list()[0].sender, 'Ben B', 'with the latest sender');
  assert.strictEqual(N.unseen(), 1);
});

test('2. the exceptions come with the server set; a Settings change of one goes alone', () => {
  const page = chatPage({});
  const N = page.ctx.HosChatNotify;
  const quiet = Object.assign({}, PREFS, { dnd_start: '00:00', dnd_end: '23:59' });
  N.prefsData(quiet);
  const friend = Object.assign(dm('k1', 'hi'), { from_friend: true });
  assert.strictEqual(N.decide(friend, AWAY).why, 'quiet_hours', 'off unless the server says on');
  N.prefsData(Object.assign({}, quiet, { quiet_friends: 'yes' }));
  assert.strictEqual(N.decide(friend, AWAY).why, 'quiet_hours', 'off unless the server says on (a malformed value too)');
  N.prefsData(Object.assign({}, quiet, { quiet_friends: true }));
  assert.strictEqual(N.decide(friend, AWAY).why, 'notify', "a friend's DM comes through");
  assert.strictEqual(page.ctx.localStorage.getItem('hos_quiet_friends'), 'true', 'and this browser keeps the server copy');
  // The Settings page's switch is queued alone and sent alone.
  const p2 = chatPage({ hos_notify_pending: JSON.stringify({ quiet_mentions: true }) });
  p2.ctx.hos.emit('socket-identified');
  assert.deepStrictEqual(plain(p2.sent), [{ type: 'update_notification_prefs', quiet_mentions: true }]);
});

test('3. a muted conversation and a room level reach the rule', () => {
  const now = Math.floor(Date.now() / 1000);
  const page = chatPage({
    hos_notify_mutes: JSON.stringify({ everything: null, servers: {}, rooms: {}, people: { 'dm:k1': 0 } }),
    hos_notify_levels: JSON.stringify({ 'https://example.test|global': 'all' }),
  });
  const N = page.ctx.HosChatNotify;
  N.prefsData(PREFS);
  assert.strictEqual(N.decide(dm('k1', 'hi'), AWAY).why, 'person_muted', 'a muted conversation');
  assert.strictEqual(N.decide(dm('k2', 'hi'), AWAY).why, 'notify');
  const line = { kind: 'room_line', from_me: false, server: 'https://example.test', room: 'global', conversation: 'global', sender: 'Cy', room_name: 'global', text: 'hello' };
  assert.strictEqual(N.decide(line, AWAY).why, 'notify', 'a room set to every line');
  assert.strictEqual(N.decide(Object.assign({}, line, { room: 'random', conversation: 'random' }), AWAY).why, 'room_level', 'another room at mentions');
  assert.match(N.dmBellHtml('k1'), /row-mute muted/, 'the muted mark on the row');
  assert.ok(!/muted/.test(N.dmBellHtml('k2').split('"')[1]), 'none on another');
  assert.ok(now > 0);
});

test('4. notifyNewMessage names the kind: a mention, a reply to my line, an ordinary line', () => {
  const page = chatPage({ hos_notify_levels: JSON.stringify({ 'https://example.test|global': 'all', 'https://example.test|lobby': 'all' }) });
  const N = page.ctx.HosChatNotify;
  N.prefsData(PREFS);
  const kinds = () => N.list().map((e) => e.kind);
  page.ctx.notifyNewMessage('Ben', 'hey @ann', false, { room: 'global' });
  assert.deepStrictEqual(plain(kinds()), ['mention']);
  page.ctx.notifyNewMessage('Ben', 'agreed', false, { room: 'random', reply_from: 'me' });
  assert.strictEqual(kinds()[0], 'reply', 'a reply to my line');
  page.ctx.notifyNewMessage('Ben', 'agreed', false, { room: 'news', reply_from: 'k9' });
  assert.strictEqual(N.list().length, 2, "a reply to someone else's line is an ordinary line: news is at mentions");
  page.ctx.notifyNewMessage('Cy', 'just chatting', false, { room: 'lobby' });
  assert.strictEqual(kinds()[0], 'room_line', 'every line, in a room set to it');
});

test('5. a contact request notifies only when it came live, as its own kind', () => {
  const calls = [];
  const ctx = {
    myKey: 'me',
    reachStore: () => ({ isBlocked: () => false, addContactRequest: () => true }),
    reachCurrent: () => ({ message: 'everyone' }),
    reachDisplayName: () => 'Cy',
    reachSay: () => {},
    i18n: { t: (k) => k },
    renderRequestsEverywhere: () => {},
    notifyNewMessage: (...a) => calls.push(a),
    Number, Date,
  };
  vm.createContext(ctx);
  vm.runInContext(slice(read('chat/chat-privacy.js'), 'function receiveContactRequest(', '\n}\n'), ctx);
  ctx.receiveContactRequest({ key: 'k5', ts: 1 });
  assert.strictEqual(calls.length, 0, 'a page of old requests never notifies');
  ctx.receiveContactRequest({ key: 'k5', ts: 1 }, true);
  assert.strictEqual(calls.length, 1);
  assert.strictEqual(calls[0][2], true);
  assert.deepStrictEqual(plain(calls[0][3]), { kind: 'contact_request', conversation: 'dm:k5' });
  assert.strictEqual(calls[0][1], '', 'who, never what: a request carries no words of theirs to show');
});

test('6. a shared room line notifies only while live and from someone not blocked', () => {
  const calls = [];
  const ctx = {
    _origHandleMessage: () => {},
    localStorage: storage({}),
    myKey: 'me',
    resolveSenderName: (n) => n,
    notifyNewMessage: (...a) => calls.push(a),
    isBlockedKey: (k) => k === 'bad',
    activeChannel: 'global',
    window: { HosChatNotify: { FEDERATED_LIVE_MS: 5 * 60 * 1000 } },
    Date, Number, String,
  };
  ctx.HosChatNotify = ctx.window.HosChatNotify;
  vm.createContext(ctx);
  vm.runInContext('var handleMessage; ' + slice(read('chat/chat-ui.js'), 'handleMessage = function(msg) {\n  _origHandleMessage(msg);', '\n};\n'), ctx);
  const fed = (o) => Object.assign({ type: 'federated_chat', server_name: 'B', from_name: 'Cy', from_key: 'k9', content: '@ann hi', channel: 'global', timestamp: Date.now() }, o);
  ctx.handleMessage(fed({}));
  assert.strictEqual(calls.length, 1);
  assert.strictEqual(calls[0][0], 'Cy (B)');
  // With its author's key, so the level set on their profile card applies (per-person controls).
  assert.deepStrictEqual(plain(calls[0][3]), { room: 'global', from_key: 'k9' });
  ctx.handleMessage(fed({ timestamp: Date.now() - 6 * 60 * 1000 }));
  assert.strictEqual(calls.length, 1, 'a link catching up');
  ctx.handleMessage(fed({ from_key: 'bad' }));
  assert.strictEqual(calls.length, 1, 'someone I blocked');
  ctx.handleMessage(fed({ from_key: 'me' }));
  assert.strictEqual(calls.length, 1, 'my own line from the other server');
  // A reply on a local line carries the replied-to author.
  ctx.handleMessage({ type: 'chat', from: 'k2', from_name: 'Ben', content: 'yes', channel: 'global', timestamp: 1, reply_to: { from: 'me' } });
  assert.strictEqual(calls[1][3].reply_from, 'me');
  assert.strictEqual(calls[1][3].from_key, 'k2', 'a local line carries its author too');
});

test('7. Settings: the unread section is gone, the exceptions are there, the Muted list unmutes', () => {
  const html = read('pages/settings.html');
  assert.ok(!html.includes('id="sec-dnd"'), 'the unread Do Not Disturb section is gone');
  assert.ok(!html.includes('pref-notif-sound'), 'and the unread Notification Sound switch');
  for (const id of ['pref-push-quiet-friends', 'pref-push-quiet-mentions']) {
    assert.match(html, new RegExp('id="' + id + '"[^>]*data-on-change="savePushPref\\(this\\)"'), id + ' names itself');
  }
  assert.ok(html.includes('id="notif-muted-list"'), 'the Muted list');
  const src = read('pages/settings-app.js');
  const els = { 'pref-push-quiet-friends': { id: 'pref-push-quiet-friends', checked: true } };
  // A tiny DOM for the Muted list: rows of elements whose buttons can be clicked.
  const made = [];
  function el(tag) {
    const e = { tag, children: [], textContent: '', className: '', listeners: {}, appendChild(c) { this.children.push(c); return c; }, setAttribute() {}, addEventListener(t, f) { this.listeners[t] = f; } };
    Object.defineProperty(e, 'innerHTML', { set() { e.children = []; }, get() { return ''; } });
    made.push(e);
    return e;
  }
  const list = el('div');
  const ctx = {
    JSON, Object, Math, Date, parseInt, isNaN, Array, String,
    localStorage: storage({ hos_notify_mutes: JSON.stringify({ everything: null, servers: {}, rooms: { 'https://example.test|global': 0 }, people: { 'dm:k1': 0 } }), hos_notify_names: JSON.stringify({ 'dm:k1': 'Ben' }) }),
    location: { origin: 'https://example.test', host: 'example.test' },
    document: { getElementById: (id) => (id === 'notif-muted-list' ? list : els[id] || null), createElement: el },
    window: { i18n: { t: (k, v) => k + (v ? JSON.stringify(v) : ''), hint: () => {} }, addEventListener: () => {} },
  };
  ctx.window.window = ctx.window;
  vm.createContext(ctx);
  for (const name of ['queueNotifChange', 'savePushPref', 'syncNotifPrefsToServer', 'notifT', 'notifLoad', 'notifMutes', 'notifActive', 'notifUntil', 'notifPersonName', 'notifRow', 'notifSaveMutes', 'renderMutedList']) {
    vm.runInContext(slice(src, 'function ' + name + '(', '\n}\n'), ctx, { filename: 'settings-app.js#' + name });
  }
  vm.runInContext('var notifFile = null;', ctx);
  ctx.savePushPref(els['pref-push-quiet-friends']);
  assert.deepStrictEqual(JSON.parse(ctx.localStorage.getItem('hos_notify_pending')), { quiet_friends: true }, 'the exception is queued alone');
  ctx.renderMutedList();
  const words = made.map((e) => e.textContent).join(' | ');
  assert.match(words, /notifications\.muted_person\{"name":"Ben"\}/, 'the conversation by the name the chat kept');
  assert.match(words, /notifications\.muted_room/, 'the room');
  const unmute = made.filter((e) => e.tag === 'button' && e.textContent === 'notifications.unmute');
  assert.strictEqual(unmute.length, 2);
  unmute[1].listeners.click();
  const m = JSON.parse(ctx.localStorage.getItem('hos_notify_mutes'));
  assert.deepStrictEqual(plain(m.people), {}, 'Unmute clears it');
  assert.deepStrictEqual(Object.keys(m.rooms), ['https://example.test|global'], 'and only it');
});

// Rung 2, part 2 (2026-10-31): a click on the browser's own notice brings the tab forward AND
// opens its conversation, through the list's own path (chat-notify.js `openEntry`). Red first by
// running it against the part-1 `onclick`, which only focused the tab ("opens the DM").
test('8. a click on the browser notice focuses the tab and opens its conversation', () => {
  const page = chatPage({});
  const { ctx } = page;
  const made = [];
  function Notification(title, opts) { this.title = title; this.opts = opts; this.closed = false; made.push(this); }
  Notification.prototype.close = function () { this.closed = true; };
  Notification.permission = 'granted';
  ctx.Notification = Notification;
  let focused = 0;
  ctx.focus = () => { focused++; };
  const opened = [];
  ctx.openDmConversation = (key, name) => opened.push(['dm', key, name]);
  ctx.switchChannel = (room) => opened.push(['room', room]);
  ctx.HosChatNotify.prefsData(PREFS);
  ctx.notifyNewMessage('Ben', 'meet at noon', true, { conversation: 'dm:k1' });
  assert.strictEqual(made.length, 1, 'a notice was shown');
  made[0].onclick();
  assert.strictEqual(focused, 1, 'the tab comes forward');
  assert.strictEqual(made[0].closed, true);
  assert.deepStrictEqual(plain(opened), [['dm', 'k1', 'Ben']], 'opens the DM');
  ctx.notifyNewMessage('Cy', 'hi @Ann', false, { room: 'news' });
  assert.strictEqual(made.length, 2);
  made[1].onclick();
  assert.deepStrictEqual(plain(opened[1]), ['room', 'news'], 'opens the room');
});

test('9. the chat button counts unread rooms and direct messages, as the desktop does', () => {
  const told = [];
  const { ctx } = chatPage({}, (c) => {
    // What the shell's chat button listens for (shell.js, 'hos-chat-counts').
    c.CustomEvent = function (type, init) { this.type = type; this.detail = init.detail; };
    c.dispatchEvent = (e) => told.push(e);
  });
  // chat-ui.js keeps the unread rooms (markUnread); it is not loaded here.
  ctx.unreadChannelCounts = {};
  const N = ctx.HosChatNotify;
  const last = () => plain(told[told.length - 1]);
  N.refreshCounts();
  assert.deepStrictEqual(last(), { type: 'hos-chat-counts', detail: { unseen: 0, groups: [0, 0], chats: 0, notices: false } }, 'nothing unread');
  // chat-dms.js keeps its list as a top-level let, which the page's other scripts read by name.
  vm.runInContext('let dmConversations = [{ partner_key: "k1", unread_count: 0 }];', ctx);
  N.refreshCounts();
  assert.strictEqual(last().detail.chats, 0, 'a DM read: none');
  vm.runInContext('dmConversations[0].unread_count = 2;', ctx);
  N.refreshCounts();
  assert.strictEqual(last().detail.chats, 1, 'an unread DM: one conversation, however many lines');
  ctx.unreadChannelCounts.news = 3;
  N.refreshCounts();
  assert.strictEqual(last().detail.chats, 2, 'a room and a DM: two conversations');
  vm.runInContext('dmConversations[0].unread_count = 0;', ctx);
  delete ctx.unreadChannelCounts.news;
  N.refreshCounts();
  assert.strictEqual(last().detail.chats, 0, 'all read again');
});

/** A small stand-in page: elements with children, classes, attributes and clicks, enough for the
 *  Notices' row and list (chat-notify.js mountRow, openNotices, renderNotices). */
function stubDom() {
  const all = [];
  function el(tag) {
    const e = { tagName: String(tag).toUpperCase(), id: '', type: '', className: '', title: '', children: [], parentNode: null, attrs: {}, classes: new Set(), listeners: {}, text: '', html: '' };
    e.classList = {
      add: (c) => e.classes.add(c),
      remove: (c) => e.classes.delete(c),
      contains: (c) => e.classes.has(c),
      toggle: (c, on) => { if (on === undefined) on = !e.classes.has(c); if (on) e.classes.add(c); else e.classes.delete(c); return on; },
    };
    e.setAttribute = (k, v) => { e.attrs[k] = String(v); };
    e.addEventListener = (type, fn) => { (e.listeners[type] = e.listeners[type] || []).push(fn); };
    e.click = () => (e.listeners.click || []).forEach((fn) => fn({ stopPropagation() {} }));
    e.appendChild = (c) => e.insertBefore(c, null);
    e.insertBefore = (c, ref) => {
      if (c.parentNode) c.parentNode.children.splice(c.parentNode.children.indexOf(c), 1);
      const i = ref ? e.children.indexOf(ref) : -1;
      if (i < 0) e.children.push(c); else e.children.splice(i, 0, c);
      c.parentNode = e;
      return c;
    };
    const sib = (d) => () => { const p = e.parentNode; return p ? p.children[p.children.indexOf(e) + d] || null : null; };
    Object.defineProperty(e, 'nextSibling', { get: sib(1) });
    Object.defineProperty(e, 'previousSibling', { get: sib(-1) });
    Object.defineProperty(e, 'textContent', { get: () => e.text + e.children.map((c) => c.textContent).join(' '), set: (v) => { e.text = String(v); e.children = []; } });
    Object.defineProperty(e, 'innerHTML', { get: () => e.html, set: (v) => { e.html = String(v); e.children = []; } });
    all.push(e);
    return e;
  }
  const body = el('body');
  const attached = (e) => { for (let n = e; n; n = n.parentNode) if (n === body) return true; return false; };
  return { el, body, byId: (id) => all.find((e) => e.id === id && attached(e)) || null };
}

test('10. the Notices: a row under the scratch pad, the list where a conversation would be', () => {
  // Red first, 2026-12-18, each by breaking chat-notify.js and running this test:
  //  - mountRow inserting before the scratch row (`after`, not `after.nextSibling`): fails at
  //    'the row stands just under the scratch pad's';
  //  - openNotices without markSeen(): fails at 'shown: none waits';
  //  - wireOpeners left out of wire(): fails at 'opening a room closes the Notices'.
  const dom = stubDom();
  let chatArea, scratch;
  const opened = [];
  const { ctx } = chatPage({}, (c) => {
    c.document.getElementById = dom.byId;
    c.document.createElement = dom.el;
    c.document.body = dom.body;
    // The chat's list as chat-ui.js builds it (the scratch pad's row first) and the chat area.
    const unified = dom.el('div');
    dom.body.appendChild(unified);
    scratch = dom.el('button');
    scratch.id = 'unified-scratch-row';
    unified.appendChild(scratch);
    unified.appendChild(dom.el('div'));
    chatArea = dom.el('div');
    chatArea.id = 'chat-area';
    dom.body.appendChild(chatArea);
    const messages = dom.el('div');
    messages.id = 'messages';
    chatArea.appendChild(messages);
    // The page's openers, which the Notices wrap so leaving them closes the list.
    vm.runInContext('function switchChannel(id) { opened.push(["room", id]); } function openDmConversation(k, n) { opened.push(["dm", k, n]); }', Object.assign(c, { opened }));
  });
  const N = ctx.HosChatNotify;
  N.prefsData(PREFS);
  assert.strictEqual(N.decide(dm('k1', 'hi'), AWAY).list, true);
  const row = dom.byId('unified-notices-row');
  assert.ok(row, 'the row is in the list');
  assert.strictEqual(row.previousSibling, scratch, "the row stands just under the scratch pad's");
  assert.match(row.innerHTML, /notice-count">1</, 'its count: one not opened');
  row.click();
  assert.ok(N.noticesOpen() && chatArea.classes.has('notices-open'), 'the list shows in the chat area');
  const view = dom.byId('notices-view');
  assert.ok(view && view.parentNode === chatArea, 'where a conversation would be');
  assert.strictEqual(N.unseen(), 0, 'shown: none waits');
  assert.ok(row.classes.has('active'), 'its row lit');
  assert.ok(!/notice-count/.test(row.innerHTML), 'no count once seen');
  assert.match(view.textContent, /notifications\.channel/, 'its name');
  const entries = view.children.filter((c) => c.className === 'notice-entry');
  assert.strictEqual(entries.length, 1, 'the one entry');
  ctx.switchChannel('news');
  assert.ok(!N.noticesOpen() && !chatArea.classes.has('notices-open'), 'opening a room closes the Notices');
  assert.deepStrictEqual(plain(opened), [['room', 'news']]);
  row.click();
  entries[0].click();
  assert.ok(!N.noticesOpen(), 'an entry closes the list');
  assert.deepStrictEqual(plain(opened[1]), ['dm', 'k1', 'Ben'], 'and opens its conversation');
});

test('11. a word from the page around the chat box that comes once the box is closed marks nothing seen', () => {
  // The box's page hears that its box is open, or that the bell was pressed, by a message, which comes a
  // moment later: closed again by then, nobody sees the Notices. Red first, 2026-12-24, for each word, with
  // markSeen as it was: 'hos-chat-box-shown, late' and 'hos-open-notices, late' (0 !== 1).
  for (const word of ['hos-chat-box-shown', 'hos-open-notices']) {
    const dom = stubDom();
    const box = { hidden: false };
    const heard = [];
    const { ctx } = chatPage({}, (c) => {
      c.document.getElementById = dom.byId;
      c.document.createElement = dom.el;
      c.document.body = dom.body;
      const area = dom.el('div');
      area.id = 'chat-area';
      dom.body.appendChild(area);
      c.location.origin = 'https://example.test';
      c.parent = { postMessage() {} };
      c.frameElement = { closest: (sel) => (sel === '#hos-chat-box' ? box : null) };
      c.addEventListener = (type, fn) => { if (type === 'message') heard.push(fn); };
    });
    const say = (type) => heard.forEach((fn) => fn({ origin: 'https://example.test', source: ctx.parent, data: { type } }));
    const N = ctx.HosChatNotify;
    N.prefsData(PREFS);
    say('hos-open-notices');
    assert.ok(N.noticesOpen(), 'the bell opens them');
    box.hidden = true;
    N.decide(dm('k1', 'hi'), AWAY);
    assert.strictEqual(N.unseen(), 1, 'closed, it waits');
    say(word);
    assert.strictEqual(N.unseen(), 1, word + ', late');
    box.hidden = false;
    say('hos-chat-box-shown');
    assert.strictEqual(N.unseen(), 0, 'open again, it is seen');
  }
});

test('12. what comes from people and what comes from the game are counted apart and stand under a heading each', () => {
  // Seen red 2026-12-25 with groupOf answering 0 for every kind: "game_event: where its row says".
  const dom = stubDom();
  const told = [];
  const { ctx } = chatPage({}, (c) => {
    c.document.getElementById = dom.byId;
    c.document.createElement = dom.el;
    c.document.body = dom.body;
    const area = dom.el('div');
    area.id = 'chat-area';
    dom.body.appendChild(area);
    c.CustomEvent = function (type, init) { this.type = type; this.detail = init.detail; };
    c.dispatchEvent = (e) => told.push(plain(e));
  });
  const N = ctx.HosChatNotify, R = ctx.HosNotifyRules;
  assert.deepStrictEqual(plain(R.groups()).map((g) => g.id), ['people', 'game'], 'the file\'s two, people first');
  for (const k of notificationsFile.kinds) assert.strictEqual(R.groupOf(k.id), k.group === 'game' ? 1 : 0, k.id + ': where its row says');
  assert.strictEqual(R.groupOf('a kind of tomorrow'), 0, 'one the file does not have is counted with people');
  N.prefsData(PREFS);
  assert.strictEqual(N.decide(dm('k1', 'hi'), AWAY).list, true);
  assert.strictEqual(N.decide(Object.assign(dm('', 'the drill is over'), { kind: 'game_event', event: notificationsFile.game_events.find((e) => e.on).id, conversation: 'home', sender: '' }), AWAY).list, true);
  const last = told.filter((e) => e.type === 'hos-chat-counts').pop().detail;
  assert.deepStrictEqual([last.unseen, last.groups], [2, [1, 1]], 'one from people, one from the game');
  N.openNotices();
  const view = dom.byId('notices-view');
  assert.deepStrictEqual(view.children.map((c) => c.className).filter((c) => /^notice-(group|entry)$/.test(c)), ['notice-group', 'notice-entry', 'notice-group', 'notice-entry'], 'each under its heading');
  assert.deepStrictEqual(view.children.filter((c) => c.className === 'notice-group').map((c) => c.textContent), ['notifications.group_people', 'notifications.group_game']);
  assert.deepStrictEqual(told.filter((e) => e.type === 'hos-chat-counts').pop().detail.groups, [0, 0], 'seen, both are at none');
});
