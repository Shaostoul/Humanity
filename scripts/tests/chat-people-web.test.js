// Finding and adding people on the website (2026-11-30, web/chat/chat-people.js and the /add page,
// web/pages/add.html + add-app.js), run under Node:
//
//   node --test scripts/tests/chat-people-web.test.js      (in `just rig-tests`)
//
// What it proves:
//  1. The People list's search keeps the names that hold what is typed, in any case, and a key's
//     start of eight hex characters; the list is here, friends, everyone else, each person once,
//     me never; an open group's members or conversation's other person come first. The same
//     answers as the desktop app's chat/people.rs (people/tests.rs).
//  2. A group's invitation round trips (marker and ticket) and anything else is no invitation.
//  3. The card's Add sends the contact request ONLY when tapped: drawing the card and opening it
//     from a code send nothing; Add's tap calls sendContactRequest once for that person, and the
//     button then says Request sent. Follow back and Unfollow call setFollowLocal (the card's old
//     Follow sent a {type:"follow"} frame the relay no longer reads, so it did nothing).
//  5. Scan (2026-12-08, the village pilot's C6 (b)): what the camera reads goes where a pasted code
//     goes (`pastedCode`, then `openCode`: the same card), a code that is not someone's add link
//     keeps the camera reading with the router's words, someone's device-link code (a whole
//     account) is never opened, and a browser without a code reader says so instead of scanning.
//  4. The /add page: a found code shows the person's name and links /chat#add=<code> (or, for a
//     browser with no identity yet, the welcome step with the code waiting for the chat); a key the
//     server answers that is not the code's own is refused; 404 says nobody here has the code.
//
// HOS_WEB_DIR points it at another copy of web/ (used to see each test red).
//
// Seen red 2026-11-30 (a copy of web/ through HOS_WEB_DIR, one thing broken each time):
//  - matches() without lowering the case: the search for "an" (actual ["Dan"], expected
//    ["Ana", "Dan"]);
//  - wireCard calling sendContactRequest when bound instead of on the tap: "nothing is sent before
//    Add is tapped" (actual 1, expected 0);
//  - lookUp() not holding the key to the code: "a key that is not the code's own is refused"
//    (it resolved instead of throwing).
// Seen red 2026-12-08 the same way: scanCode() handing the camera's text to requestViewProfile
// without `pastedCode`/`openCode` failed "the scanned code opened Ben's card, as a pasted one
// does"; scanCode() calling the camera with no reader in the browser failed "a browser without a
// code reader says so".

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const P = require(path.join(WEB, 'chat', 'chat-people.js'));
const A = require(path.join(WEB, 'pages', 'add-app.js'));
const links = require(path.join(WEB, 'shared', 'add-link.js'));
const b3 = require(path.join(WEB, 'shared', 'blake3.js'));
const en = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));

const key = (n) => n.toString(16).padStart(2, '0').repeat(32);
const idOf = (k) => links.idOfKey(k, b3.hash);
const people = [['Me', 1, true], ['Ana', 2, true], ['Ben', 3, false], ['Cora', 4, true], ['Dan', 5, false]];
/** The village as chat-members.js gives it: the list with an id a row, and a whole key only for the people this page
 *  has come across (me, Ben and Cora, whom I follow, and Ana, who wrote here; not Dan). */
const village = () => ({
  listed: people.map(([name, n, online]) => ({ id: idOf(key(n)), name, public_key: n === 5 ? '' : key(n), online })),
  friends: [key(3), key(4)],
  me: key(1),
  here: { kind: 'online' },
  personOf: (k) => { const p = people.find(([, n]) => key(n) === k); return p && p[1] !== 5 ? { name: p[0], online: p[2] } : null; },
  idOf,
});
/** The same as the server answers a search: the rows whose name holds it. */
const searched = (v, q) => ({ ...v, listed: v.listed.filter((r) => r.name.toLowerCase().includes(q.trim().toLowerCase())) });
const names = (rows) => rows.map((r) => r.name);

test('the search keeps the names that hold it; here, friends, everyone else; me never', () => {
  const v = village();
  assert.deepStrictEqual(names(P.rows(v, '')), ['Ana', 'Cora', 'Ben', 'Dan']);
  assert.deepStrictEqual(P.rows(v, '').map((r) => r.section), ['here', 'here', 'friends', 'others']);
  assert.deepStrictEqual(names(P.rows(searched(v, 'an'), 'an')), ['Ana', 'Dan']);
  assert.deepStrictEqual(names(P.rows(searched(v, '  cora '), '  cora ')), ['Cora']);
  // My friends are searched here, whatever the server has answered so far: by name, or by the start of a key.
  const none = { ...v, listed: [] };
  assert.deepStrictEqual(names(P.rows(none, 'CORA')), ['Cora'], 'CORA finds Cora');
  assert.deepStrictEqual(names(P.rows(none, key(4).slice(0, 8))), ['Cora'], 'a key\'s start');
  assert.deepStrictEqual(P.rows(none, '0404'), [], 'four hex characters are no key\'s start');
  assert.ok(!P.rows(v, '').some((r) => r.name === 'Me'), 'me never');
  // Dan is in the list by his id alone: his key is asked for when his row is tapped.
  const dan = P.rows(v, '').find((r) => r.name === 'Dan');
  assert.deepStrictEqual([dan.id, dan.key], [idOf(key(5)), '']);
});

test('each person once, and the open group or conversation first', () => {
  const v = village();
  v.friends.push(key(2));
  assert.strictEqual(P.rows(v, '').filter((r) => r.key === key(2)).length, 1, 'Ana is listed once');
  v.here = { kind: 'group', keys: [key(1), key(5), key(6)] };
  const here = P.rows(v, '').filter((r) => r.section === 'here');
  assert.deepStrictEqual(here.map((r) => r.key).sort(), [key(5), key(6)], 'the group\'s members, me left out');
  assert.strictEqual(P.rows(v, '').filter((r) => r.name === 'Dan' || r.key === key(5)).length, 1, 'Dan of the group is the Dan of the list');
  assert.ok(here.every((r) => r.name), 'a member with no known name is listed by their key\'s start');
  v.here = { kind: 'dm', key: key(3) };
  assert.strictEqual(P.rows(v, '')[0].name, 'Ben');
});

test('a group\'s invitation round trips, and anything else is no invitation', () => {
  const ticket = Buffer.from(JSON.stringify({ v: 1, g: 'g1', n: 'Garden', i: 'inv1', s: Buffer.alloc(32, 7).toString('base64') })).toString('base64url');
  const text = P.inviteText(ticket);
  assert.strictEqual(text, '[[hum:group-invite:v1]]' + ticket, 'the same marker as the desktop app');
  assert.deepStrictEqual(P.parseInvite(text), { ticket, groupId: 'g1', groupName: 'Garden' });
  assert.strictEqual(P.parseInvite('hello'), null);
  assert.strictEqual(P.parseInvite('[[hum:group-invite:v1]]not a ticket!'), null);
  assert.strictEqual(P.parseInvite('[[hum:group-invite:v1]]' + Buffer.from('{"g":"x"}').toString('base64url')), null, 'a ticket without its invite and secret');
});

/** A small stand-in page: elements by id, each recording its listeners; the card's HTML read for
 *  its button's attributes. Enough for chat-people.js's card half. */
function page(globals) {
  const byId = {};
  const element = (id) => {
    const e = { id, hidden: false, disabled: false, textContent: '', attrs: {}, listeners: {}, children: [] };
    e.addEventListener = (type, fn) => { (e.listeners[type] = e.listeners[type] || []).push(fn); };
    e.getAttribute = (k) => (k in e.attrs ? e.attrs[k] : null);
    e.setAttribute = (k, val) => { e.attrs[k] = String(val); };
    e.appendChild = (c) => { e.children.push(c); return c; };
    e.querySelector = () => null;
    e.remove = () => {};
    e.classList = { add() {}, remove() {}, toggle() {} };
    return e;
  };
  const document = {
    readyState: 'complete',
    body: element('body'),
    getElementById: (id) => byId[id] || null,
    createElement: (tag) => element(tag),
    addEventListener() {},
  };
  /** Put the card's HTML "in the page": its button and note become elements with their attributes. */
  const mount = (html) => {
    const btn = html.match(/<button id="profile-follow-btn"([^>]*)>/);
    if (btn) {
      const e = element('profile-follow-btn');
      for (const m of btn[1].matchAll(/([a-z-]+)="([^"]*)"/g)) e.attrs[m[1]] = m[2];
      e.disabled = /\sdisabled(\s|$)/.test(btn[1]);
      byId['profile-follow-btn'] = e;
    }
    byId['profile-add-note'] = element('profile-add-note');
  };
  const context = {
    document,
    location: { hash: '', origin: 'https://village.example', host: 'village.example', pathname: '/chat', search: '' },
    history: { replaceState() {} },
    addEventListener() {},
    setTimeout() {},
    i18n: { t: (k, v) => k.split('.').reduce((o, x) => (o ? o[x] : undefined), en) || k },
    ...globals,
  };
  context.globalThis = context;
  vm.createContext(context);
  vm.runInContext(fs.readFileSync(path.join(WEB, 'chat', 'chat-people.js'), 'utf8'), context);
  return { context, byId, mount };
}

test('the card\'s Add sends the contact request only when tapped', async () => {
  const sent = [];
  const follows = [];
  const viewed = [];
  const { context, byId, mount } = page({
    sendContactRequest: async (k) => { sent.push(k); return true; },
    setFollowLocal: async (k, on) => { follows.push([k, on]); },
    requestViewProfile: (name, k) => viewed.push(k),
    isFollowing: () => false,
    HosAddLink: links,
    HosBlake3: b3,
    hosMembers: { known: () => [{ id: idOf(key(3)), name: 'Ben', public_key: key(3), online: true }] },
  });
  // Opening the card from Ben's code sends nothing (he is known here by his key's code).
  vm.runInContext('myKey = ""; myFollowers = new Set();', context);
  await context.hosPeople.openCode(links.codeOfKey(key(3), b3.hash));
  assert.deepStrictEqual(sent, [], 'opening a code sends nothing');

  mount(context.hosPeople.followHtml(key(3), 'Ben'));
  context.hosPeople.wireCard(key(3), 'Ben');
  const btn = byId['profile-follow-btn'];
  assert.strictEqual(btn.attrs['data-standing'], 'stranger', 'a stranger is offered Add');
  assert.strictEqual(sent.length, 0, 'nothing is sent before Add is tapped');
  for (const fn of btn.listeners.click) await fn({});
  assert.deepStrictEqual(sent, [key(3)], 'Add\'s tap sends one request, to Ben');
  assert.ok(btn.disabled && btn.textContent === en.chat.card.request_sent_button, 'the button then says Request sent');

  // Someone who follows me: Follow back, the sealed follow notice.
  context.myFollowers = new Set([key(5)]);
  vm.runInContext('myFollowers = globalThis.myFollowers;', context);
  mount(context.hosPeople.followHtml(key(5), 'Dan'));
  context.hosPeople.wireCard(key(5), 'Dan');
  assert.strictEqual(byId['profile-follow-btn'].attrs['data-standing'], 'follows_you');
  for (const fn of byId['profile-follow-btn'].listeners.click) await fn({});
  assert.deepStrictEqual(follows, [[key(5), true]], 'Follow back sends the follow notice');
  assert.deepStrictEqual(sent, [key(3)], 'and no request');

  // Somebody blocked is neither added nor followed back before Unblock (the desktop's draw_follow).
  context.isBlockedKey = (k) => k === key(5);
  mount(context.hosPeople.followHtml(key(5), 'Dan'));
  assert.ok(byId['profile-follow-btn'].disabled, 'no Follow back for somebody blocked');
  mount(context.hosPeople.followHtml(key(4), 'Eve'));
  assert.ok(!byId['profile-follow-btn'].disabled);
});

test('a scanned code opens as a pasted code does; a browser without a reader says so', async () => {
  const viewed = [];
  const notices = [];
  let scanned = null;
  const { context } = page({
    requestViewProfile: (name, k) => viewed.push(k),
    addNotice: (text) => notices.push(text),
    scanQrWithCamera: (onResult, opts) => { scanned = { onResult, opts }; },
    HosAddLink: links,
    HosBlake3: b3,
    hosMembers: { known: () => [{ id: idOf(key(3)), name: 'Ben', public_key: key(3), online: true }] },
  });
  vm.runInContext('myKey = ""; myFollowers = new Set();', context);

  context.hosPeople.scanCode();
  assert.deepStrictEqual(notices, [en.scan.web_unsupported], 'a browser without a code reader says so');
  assert.strictEqual(scanned, null, 'and opens no camera');

  context.BarcodeDetector = function BarcodeDetector() {};
  context.navigator = { mediaDevices: {} };
  context.hosPeople.scanCode();
  assert.ok(scanned, 'a browser with a code reader opens the camera');
  assert.deepStrictEqual([scanned.opts.how, scanned.opts.denied], ['scan.how_add', 'scan.web_denied'], 'with the words for adding someone');
  const ben = links.link('https://village.example', key(3), b3.hash);
  assert.strictEqual(scanned.opts.check(ben), null, 'Ben\'s My code is taken');
  assert.strictEqual(scanned.opts.check('https://shop.example/menu'), 'links.refused', 'a stranger\'s code keeps the camera reading');
  assert.strictEqual(scanned.opts.check('https://village.example/chat/index.html#devicelink=eyJuYW1lIjoiQSJ9'), 'scan.wrong_device_link', 'a whole account is never opened');
  scanned.onResult(ben);
  await new Promise((r) => setImmediate(r));
  assert.deepStrictEqual(viewed, [key(3)], 'the scanned code opened Ben\'s card, as a pasted one does');
});

test('the /add page: a found code, a key that is not its own, and nobody here', async () => {
  const T = (k, v) => (k.split('.').reduce((o, x) => (o ? o[x] : undefined), en) || k).replace(/\{\{(\w+)\}\}/g, (_, n) => (v && v[n] !== undefined ? v[n] : ''));
  const ana = key(2);
  const code = links.codeOfKey(ana, b3.hash);
  const answer = (k) => ({ ok: true, status: 200, json: async () => ({ current_pubkey_b64: Buffer.from(k, 'hex').toString('base64') }) });
  const member = { ok: true, status: 200, json: async () => ({ name: 'Ana' }) };
  const fetchFor = (k) => async (url) => (url.startsWith('/api/v2/did/') ? answer(k) : member);

  const found = await A.lookUp(code, links, b3.hash, fetchFor(ana));
  assert.deepStrictEqual(found, { key: ana, name: 'Ana' });
  const v = A.view(T, code, found, '', 'village.example', true);
  assert.strictEqual(v.name, 'Ana');
  assert.strictEqual(v.chatHref, '/chat#add=' + code, 'Add opens the website chat at her code');
  assert.strictEqual(v.pending, '', 'nothing waits for a browser that has an identity');
  // A browser with no identity yet: the welcome step first, the code waiting for the chat.
  const fresh = A.view(T, code, found, '', 'village.example', false);
  assert.strictEqual(fresh.chatHref, '/start?welcome=1&return=/chat', 'a visitor with no key chooses a name first');
  assert.strictEqual(fresh.pending, code, 'and the code waits in this browser for the chat');
  assert.ok(v.what.includes('Ana') && v.what.includes('village.example'));

  await assert.rejects(A.lookUp(code, links, b3.hash, fetchFor(key(3))), /failed/, 'a key that is not the code\'s own is refused');
  await assert.rejects(A.lookUp(code, links, b3.hash, async () => ({ ok: false, status: 404 })), /not_here/);
  const none = A.view(T, code, null, 'not_here', 'village.example');
  assert.strictEqual(none.chatHref, '', 'no Add when nobody has the code');
  assert.strictEqual(none.what, en.add_page.not_here);
});
