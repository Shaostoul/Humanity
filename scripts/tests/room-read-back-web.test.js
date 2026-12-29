// Reading a room back to its first post in the web chat (BUG-552, 2026-12-18; the operator: "In the
// announcements channel it appears to be pruned. Can we keep the whole update list there? From the
// earliest we have to now?"). Nothing was pruned on the server: a read could only go forward from a
// row id, so the chat never showed more than a room's newest 100 lines and the visitor's read view
// never more than a channel's newest 100 posts. The desktop app's twin is
// src/gui/pages/chat/room_history.rs (READING BACK), tested by read_back_tests.rs beside it.
//
// Run: node --test scripts/tests/room-read-back-web.test.js   (in `just rig-tests`)
//
// The chat's scripts run as they do in the browser, in one shared global scope (node:vm), in
// web/chat/index.html's order, as scripts/tests/room-resync-web.test.js runs them. The document is
// a stand-in whose message list keeps its rows in order and measures itself (a row is 50 pixels
// tall, a date 20, the top of the list 30 while it shows, the list 400), so where a row is on the
// screen can be read before and after a page goes in above it. fetch answers the room's reads only
// when the test says. The visitor's read view (web/chat/read.js) runs against the same kind of
// list. HOS_WEB_DIR points it at another copy of web/ (used to see each test red).
//
// What it proves:
//  1. Opened, the room reads nothing more; scrolled to its top, it reads the page before
//     (`before`, a hundred at most), says so at the top while it comes, draws it above, and the
//     line the reader was looking at stays where it was; each line once, in order, one date line
//     per day; at the first post the top says this is the start, and nothing more is read.
//  2. A read back that fails is said, with Try again, which asks again.
//  3. A page that comes after another room was opened draws nothing; a server that does not say
//     what is older is never read back, nor read again past a page that does not say; a list too
//     short to scroll reads the page before at once.
//  4. The visitor's view, newest first since 2026-12-25: Show older messages reads the page before and
//     puts it below, nothing shown moves, and at the start the button gives way to words saying so
//     (in a real browser: chat-read-order-web.test.js).
//
// Red first: see the list at the end of this file.

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const { MEMBER_SCRIPTS } = require("./members-web.js");

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, "..", "..", "web");
const ME = "a1".repeat(32);
const BOT = "bot_announcer";
const BOT2 = "bot_releases";
const ROW_H = 50;
const DATE_H = 20;
const TOP_H = 30;
const LIST_H = 400;

// Anything the test does not look at: every property, call and construction answers with more of it.
function anything() {
  const fn = function () {};
  return new Proxy(fn, {
    get(_t, prop) {
      if (prop === Symbol.toPrimitive) return () => "";
      if (prop === Symbol.iterator) return function* () {};
      if (prop === "then") return undefined;
      if (prop === "length") return 0;
      return anything();
    },
    set: () => true,
    has: () => true,
    apply: () => anything(),
    construct: () => anything(),
  });
}

// An element that keeps its children in order (with their parent, siblings and removal), its id,
// class, words, data and listeners, and absorbs everything else.
function fakeElement(tag) {
  const own = {
    tag, children: [], style: {}, dataset: {}, className: "", textContent: "", id: "", hidden: false, disabled: false, type: "",
    parentNode: null, listeners: {},
  };
  const self = new Proxy(own, {
    get(t, prop) {
      if (prop === "then") return undefined;
      if (prop in t) return t[prop];
      if (prop === "firstElementChild" || prop === "firstChild") return t.children[0] || null;
      if (prop === "lastElementChild") return t.children[t.children.length - 1] || null;
      if (prop === "nextElementSibling") {
        const p = t.parentNode;
        if (!p) return null;
        const i = p.children.indexOf(self);
        return p.children[i + 1] || null;
      }
      if (prop === "classList") {
        return {
          contains: (c) => String(t.className).split(/\s+/).includes(c),
          add: (c) => { if (!String(t.className).split(/\s+/).includes(c)) t.className = (t.className + " " + c).trim(); },
          remove: (c) => { t.className = String(t.className).split(/\s+/).filter((x) => x !== c).join(" "); },
          toggle: () => {},
        };
      }
      return anything();
    },
    set(t, prop, v) {
      if (prop === "textContent") t.children = [];
      t[prop] = v;
      return true;
    },
  });
  own.appendChild = (c) => { detach(c); own.children.push(c); c.parentNode = self; return c; };
  own.append = (...cs) => { for (const c of cs) own.appendChild(c); };
  own.insertBefore = (c, ref) => {
    detach(c);
    const i = ref ? own.children.indexOf(ref) : -1;
    if (i < 0) own.children.push(c); else own.children.splice(i, 0, c);
    c.parentNode = self;
    return c;
  };
  own.remove = () => detach(self);
  own.addEventListener = (type, fn) => { (own.listeners[type] = own.listeners[type] || []).push(fn); };
  own.removeEventListener = () => {};
  own.setAttribute = (k, v) => { own["attr:" + k] = v; };
  own.getAttribute = (k) => own["attr:" + k] || null;
  own.querySelector = () => null;
  own.querySelectorAll = () => [];
  own.fire = (type) => { for (const fn of own.listeners[type] || []) fn({ type, preventDefault() {}, stopPropagation() {} }); };
  return self;
}

function detach(c) {
  const p = c && c.parentNode;
  if (!p) return;
  const i = p.children.indexOf(c);
  if (i >= 0) p.children.splice(i, 1);
  c.parentNode = null;
}

// How tall a child of the list is.
function heightOf(el) {
  if (el.hidden) return 0;
  if (el.id === "history-top") return TOP_H;
  if (String(el.className).split(/\s+/).includes("date-separator")) return DATE_H;
  return ROW_H;
}

// The message list: its rows in order, its height measured from them, its scroll kept in range.
function fakeList() {
  const list = fakeElement("div");
  let top = 0;
  const height = () => list.children.reduce((h, c) => h + heightOf(c), 0);
  Object.defineProperty(list, "scrollHeight", { get: () => Math.max(height(), LIST_H) });
  Object.defineProperty(list, "clientHeight", { get: () => LIST_H });
  Object.defineProperty(list, "scrollTop", {
    get: () => top,
    set: (v) => { top = Math.max(0, Math.min(Number(v) || 0, Math.max(height(), LIST_H) - LIST_H)); },
  });
  return list;
}

// Where child `el` of `list` is on the screen: the heights above it, less the scroll.
function screenY(list, el) {
  let y = 0;
  for (const c of list.children) {
    if (c === el) return y - list.scrollTop;
    y += heightOf(c);
  }
  return null;
}

// Every element under `root` (itself included), depth first.
function walk(root, out = []) {
  out.push(root);
  for (const c of root.children || []) walk(c, out);
  return out;
}

function fakeDocument(list) {
  const byId = new Map([["messages", list]]);
  const kept = (k) => { if (!byId.has(k)) byId.set(k, fakeElement(k)); return byId.get(k); };
  const rowSel = /^\.message\[data-from="([^"]*)"\]\[data-timestamp="([^"]*)"\]$/;
  return new Proxy({}, {
    get(_t, prop) {
      if (prop === "createElement") return fakeElement;
      if (prop === "createDocumentFragment") return () => fakeElement("#fragment");
      if (prop === "getElementById") {
        return (id) => walk(list).find((el) => el.id === id) || (id === "history-top" ? null : kept(id));
      }
      if (prop === "querySelector") {
        return (sel) => {
          const m = rowSel.exec(String(sel));
          if (m) return walk(list).find((el) => el.dataset && el.dataset.from === m[1] && String(el.dataset.timestamp) === m[2]) || null;
          return null;
        };
      }
      if (prop === "querySelectorAll") return () => [];
      if (prop === "hidden") return false;
      return anything();
    },
    set: () => true,
  });
}

function fakeStorage() {
  const m = new Map();
  return { getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, v) => m.set(k, String(v)), removeItem: (k) => m.delete(k), clear: () => m.clear() };
}

async function settle() {
  for (let i = 0; i < 50; i++) await new Promise((r) => setImmediate(r));
}

// The chat page, signed in as ME (unsigned reads: this test loads no signing) with #announcements
// open. The room's reads wait in `reads` until the test answers them.
function loadChat() {
  const list = fakeList();
  const reads = [];
  const ctx = {
    console: { log() {}, warn() {}, error() {}, info() {}, debug() {} },
    navigator: new Proxy({}, { get: () => anything(), has: () => true }),
    location: { hash: "", host: "localhost", protocol: "https:", pathname: "/chat", search: "", reload() {} },
    localStorage: fakeStorage(),
    sessionStorage: fakeStorage(),
    fetch: (url) => {
      const u = String(url);
      if (/^\/api\/(messages|reactions|pins)\b/.test(u)) return new Promise((resolve) => reads.push({ url: u, resolve }));
      return Promise.resolve({ ok: true, status: 200, json: async () => [] });
    },
    setTimeout: () => 0,
    clearTimeout: () => {},
    setInterval: () => 0,
    clearInterval: () => {},
    WebSocket: Object.assign(function () { return { readyState: 1, send() {}, close() {} }; }, { OPEN: 1, CONNECTING: 0, CLOSED: 3 }),
    addEventListener: () => {},
    removeEventListener: () => {},
    matchMedia: () => anything(),
    requestAnimationFrame: () => 0,
    Notification: anything(),
    Audio: function () { return anything(); },
    innerWidth: 1280,
    innerHeight: 800,
    crypto: globalThis.crypto,
    btoa: globalThis.btoa,
    atob: globalThis.atob,
    TextEncoder,
    TextDecoder,
    URLSearchParams,
    URL,
  };
  ctx.document = fakeDocument(list);
  ctx.window = ctx;
  ctx.self = ctx;
  vm.createContext(ctx);
  const run = (rel) => vm.runInContext(fs.readFileSync(path.join(WEB, rel), "utf8"), ctx, { filename: rel });
  run("shared/safe-markup.js");
  run("shared/i18n-en.js");
  run("shared/i18n.js");
  run("shared/events.js");
  run("shared/roles.js");
  run("shared/block.js");
  run("chat/view/timestampPill.js");
  run("chat/view/messageRow.js");
  run("shared/chat-access.js");
  run("shared/chat-commands.js"); // what a typed command is (2026-12-21), as web/chat/index.html loads it before app.js
  run("shared/message-links.js"); // what in a message is a link (2026-12-22), before app.js the same way
  run("shared/names.js"); // the name rules (2026-12-22), the same way
  run("shared/key-store.js");
  for (const rel of MEMBER_SCRIPTS) run(rel); // who is on the server (2026-12-24), before app.js the same way
  run("shared/keys-once.js");
  run("chat/app.js");
  run("chat/chat-my-name.js"); // who I am here, and what a command does
  run("chat/chat-messages.js");
  run("chat/chat-dms.js");
  run("chat/chat-room-history.js");
  for (const name of ["hosIcon", "updateStats", "roleBadge"]) if (typeof ctx[name] !== "function") ctx[name] = () => "";
  vm.runInContext("(me) => { myKey = me; myName = 'Me_1'; activeChannel = 'announcements'; identityConfirmed = true; }", ctx)(ME);
  const js = (src) => vm.runInContext(src, ctx);
  // Answer the first waiting read of `what` (whose address holds `holding`, when given) with `body`,
  // or with a failure when `ok` is false.
  const answer = async (what, body, ok = true, holding = "") => {
    const i = reads.findIndex((r) => r.url.startsWith("/api/" + what) && r.url.includes(holding));
    assert.ok(i >= 0, "a read of " + what + " is waiting: " + reads.map((r) => r.url).join(", "));
    const [r] = reads.splice(i, 1);
    r.resolve({ ok, status: ok ? 200 : 503, json: async () => body });
    await settle();
  };
  // Open the room as switching to it does (loadHistory), with its newest page.
  const open = async (newest) => {
    const done = js("loadHistory()");
    await settle();
    await answer("messages", newest);
    await done;
    await settle();
  };
  const scrollTo = async (y) => { list.scrollTop = y; list.fire("scroll"); await settle(); };
  return { ctx, list, reads, js, answer, open, scrollTo };
}

// Post `i`: one an hour, from a fixed day, so a few posts share each date; two posters, taking
// turns two posts at a time, so the stripes (which change with the poster) can be checked.
const post = (i) => ({ type: "chat", from: i % 4 < 2 ? BOT : BOT2, from_name: i % 4 < 2 ? "Announcer" : "Releases", channel: "announcements", content: "Release notes " + i, timestamp: Date.UTC(2026, 2, 16, 0) + i * 3600000, message_id: i });
const posts = (from, to) => Array.from({ length: to - from + 1 }, (_, k) => post(from + k));
const rowOf = (page, i) => page.list.children.find((el) => el.dataset && Number(el.dataset.timestamp) === post(i).timestamp);
const order = (page) => page.list.children.filter((el) => el.dataset && el.dataset.timestamp).map((el) => (Number(el.dataset.timestamp) - post(0).timestamp) / 3600000);
const topOf = (page) => page.list.children.find((el) => el.id === "history-top") || null;
const topWords = (page) => { const t = topOf(page); return t ? [t.textContent].concat(t.children.map((c) => c.textContent)).join("") : ""; };
const reads = (page, what) => page.reads.filter((r) => r.url.startsWith("/api/" + what));
const words = (page, key, vars) => page.js("(k, v) => i18n.t(k, v)")(key, vars);
// Where the stripes break the rule (the same poster shares a stripe with the line before, another
// poster does not): the times of the lines that break it.
const stripeBreaks = (page) => {
  const lines = page.list.children.filter((el) => String(el.className).split(/\s+/).includes("message"));
  const a = (el) => String(el.className).split(/\s+/).includes("msg-stripe-a");
  return lines.filter((el, k) => k > 0 && (el.dataset.from === lines[k - 1].dataset.from) !== (a(el) === a(lines[k - 1]))).map((el) => el.dataset.timestamp);
};

// 1. SCROLLED TO THE TOP, THE ROOM IS READ BACK TO ITS FIRST POST, AND THE READER'S PLACE IS KEPT.
test("BUG-552: scrolled to its top, the room reads the page before, draws it above keeping the place, and says when the start is reached", async () => {
  const page = loadChat();
  await page.open({ messages: posts(51, 100), cursor: 100, older: 51 });
  assert.deepEqual(order(page), posts(51, 100).map((_, k) => 51 + k), "the newest page is drawn");
  assert.equal(page.list.scrollTop, page.list.scrollHeight - LIST_H, "and the list is at its newest line");
  assert.ok(topOf(page) && topOf(page).hidden, "the top of the list is there, saying nothing while more can be read");
  assert.equal(page.reads.length, 0, "opened, the room reads nothing more");

  await page.scrollTo(0);
  assert.equal(reads(page, "messages").length, 1, "at the top, the page before is read");
  const url = reads(page, "messages")[0].url;
  assert.ok(url.includes("before=51") && url.includes("limit=100") && url.includes("channel=announcements"), "the page before row 51, a hundred at most: " + url);
  assert.ok(!topOf(page).hidden && topWords(page) === words(page, "chat.older_loading"), "the top says it is on its way: " + topWords(page));
  const was = screenY(page.list, rowOf(page, 51));

  await page.answer("messages", { messages: posts(1, 50), cursor: 50, older: 0 });
  assert.equal(screenY(page.list, rowOf(page, 51)), was, "post 51 stays where the reader saw it");
  assert.deepEqual(order(page), Array.from({ length: 100 }, (_, k) => k + 1), "every post once, in order");
  const dates = page.list.children.filter((el) => el.className === "date-separator").map((el) => el.textContent);
  assert.deepEqual(dates, [...new Set(dates)], "one date line per day, the day the pages meet included");
  assert.equal(topWords(page), words(page, "chat.older_start", { channel: "announcements" }), "the top says this is the start");
  assert.equal(page.list.children[0], topOf(page), "first in the list");
  // The next live line takes its stripe from the newest line, not from the page read back.
  await page.js("handleMessage")(post(101));
  await settle();
  assert.equal(order(page).at(-1), 101, "a live line goes in at the bottom");
  assert.deepEqual(stripeBreaks(page), [], "the stripes change with the poster all the way down, across both seams");

  await page.scrollTo(0);
  assert.equal(reads(page, "messages").length, 0, "at the start, nothing more is read");
});

// 2. A READ BACK THAT FAILS IS SAID, AND TRY AGAIN ASKS AGAIN.
test("BUG-552: a read back that fails is said with Try again, which asks again; nothing is asked by itself meanwhile", async () => {
  const page = loadChat();
  await page.open({ messages: posts(51, 100), cursor: 100, older: 51 });
  await page.scrollTo(0);
  await page.answer("messages", null, false);
  const top = topOf(page);
  assert.ok(topWords(page).startsWith(words(page, "chat.older_failed")), "the top says the older messages could not be read: " + topWords(page));
  const again = top.children.find((c) => c.tag === "button");
  assert.ok(again && again.textContent === words(page, "chat.older_retry"), "with Try again");
  assert.equal(again["attr:data-i18n-tip"], "chat.older_retry_hint", "Try again carries its plain-language hint");
  await page.scrollTo(10);
  await page.scrollTo(0);
  assert.equal(reads(page, "messages").length, 0, "nothing is asked by itself after a failure");
  again.fire("click");
  await settle();
  assert.equal(reads(page, "messages").length, 1, "Try again asks again");
  assert.ok(reads(page, "messages")[0].url.includes("before=51"), "for the same page");
});

// 3. A ROOM LEFT, AN OLD SERVER, A SHORT LIST.
test("BUG-552: a page for a room left draws nothing; a server that says nothing of older pages is never read back; a short list reads back at once", async () => {
  const page = loadChat();
  await page.open({ messages: posts(51, 100), cursor: 100, older: 51 });
  await page.scrollTo(0);
  page.js("switchChannel('global')");
  await settle();
  // switchChannel reads #global's newest page; the old room's page comes after it was opened.
  await page.answer("messages", { messages: posts(1, 50), cursor: 50, older: 0 }, true, "before=51");
  assert.ok(!order(page).some((i) => i <= 50), "the room left: nothing of its page is drawn");
  assert.equal(page.js("roomReach && roomReach.channel"), null, "and its reading back is gone");

  const old = loadChat();
  await old.open({ messages: posts(51, 100), cursor: 100 });
  await old.scrollTo(0);
  assert.equal(old.reads.length, 0, "a server that says nothing of older pages is never read back");
  assert.ok(!topOf(old) || topOf(old).hidden, "and nothing is said at the top");

  // A server that answers `before` without saying what is older is read no further, never the same
  // page again and again.
  const quiet = loadChat();
  await quiet.open({ messages: posts(51, 100), cursor: 100, older: 51 });
  await quiet.scrollTo(0);
  await quiet.answer("messages", { messages: posts(1, 50), cursor: 50 });
  await quiet.scrollTo(0);
  assert.equal(reads(quiet, "messages").length, 0, "an answer to before that says nothing of older pages is read no further");

  const short = loadChat();
  await short.open({ messages: posts(98, 100), cursor: 100, older: 98 });
  assert.equal(reads(short, "messages").length, 1, "a list too short to scroll reads the page before at once");
});

// 4. THE VISITOR'S READ VIEW: SHOW OLDER MESSAGES.
function loadReadView(answers) {
  const list = fakeList();
  const els = new Map([["read-list", list]]);
  const el = (id) => { if (!els.has(id)) { const e = fakeElement(id); e.id = id; els.set(id, e); } return els.get(id); };
  el("read-older").hidden = true;
  const asked = [];
  let scrolled = 0;
  const ctx = {
    console: { log() {}, warn() {}, error() {} },
    location: { hash: "#announcements", pathname: "/chat/read", search: "" },
    history: { state: null, replaceState() {} },
    TextEncoder,
    sessionStorage: fakeStorage(),
    fetch: async (url) => {
      const u = String(url);
      asked.push(u);
      const body = answers(u);
      return { ok: body !== null, status: body === null ? 503 : 200, json: async () => body };
    },
    addEventListener: () => {},
    scrollBy: (_x, y) => { scrolled += y; list.scrollTop = list.scrollTop + y; },
  };
  ctx.window = ctx;
  ctx.document = { readyState: "complete", getElementById: (id) => el(id), createElement: fakeElement, addEventListener() {} };
  // A row's place on the screen, for keeping the first post where it was.
  const rect = (row) => ({ top: screenY(list, row) });
  const origCreate = ctx.document.createElement;
  ctx.document.createElement = (tag) => { const e = origCreate(tag); e.getBoundingClientRect = () => rect(e); return e; };
  vm.createContext(ctx);
  const run = (rel) => vm.runInContext(fs.readFileSync(path.join(WEB, rel), "utf8"), ctx, { filename: rel });
  run("shared/i18n-en.js");
  run("shared/i18n.js");
  run("shared/chat-access.js");
  run("shared/chat-links.js");
  run("shared/message-links.js"); // as web/chat/read.html loads it before read.js
  run("shared/room-headings.js");
  run("shared/theme-values.js"); // each name in a colour of its own (2026-12-25)
  run("shared/person-color.js");
  run("chat/read.js");
  return { ctx, list, el, asked, scrolled: () => scrolled };
}

test("BUG-552: the visitor's view reads older posts with Show older messages, below the ones shown, until the start", async () => {
  const view = loadReadView((u) => {
    if (u.startsWith("/api/channels")) return { channels: [{ id: "announcements", name: "announcements" }] };
    if (u.includes("before=51")) return { messages: posts(1, 50), cursor: 50, older: 0 };
    if (u.startsWith("/api/messages")) return { messages: posts(51, 100), cursor: 100, older: 51 };
    return null;
  });
  await settle();
  const box = view.el("read-older");
  const btn = view.el("read-older-btn");
  const t = (k, v) => vm.runInContext("(k, v) => window.i18n.t(k, v)", view.ctx)(k, v);
  assert.equal(view.list.children.length, 50, "the newest fifty posts");
  assert.ok(!box.hidden && !btn.hidden && btn.textContent === t("chat.older_show"), "Show older messages, under the list");
  assert.deepEqual([0, 49].map((i) => view.list.children[i].children[2].textContent), ["Release notes 100", "Release notes 51"], "the newest on top");
  view.list.scrollTop = 0;
  const first = view.list.children[0];
  const was = screenY(view.list, first);
  btn.fire("click");
  await settle();
  assert.ok(view.asked.some((u) => u.includes("before=51") && u.includes("limit=100")), "the page before row 51: " + view.asked.join(", "));
  assert.equal(view.list.children.length, 100, "every post, once");
  assert.deepEqual([0, 49, 50, 99].map((i) => view.list.children[i].children[2].textContent), ["Release notes 100", "Release notes 51", "Release notes 50", "Release notes 1"], "the older ones below, the first post at the very end");
  assert.equal(screenY(view.list, first), was, "what was shown stays where it was on the screen");
  assert.equal(view.scrolled(), 0, "and the page is not scrolled");
  assert.ok(btn.hidden, "at the start, no button");
  assert.equal(view.el("read-older-words").textContent, t("chat.older_start", { channel: "announcements" }), "but words saying so");
});

// BUG-580: a linked server's earlier posts are copied to this server when the link comes up, long
// after they were said, so Refresh can bring a post older than ones already shown. Seen red
// 2026-12-20 against read.js appending what Refresh brings: "the copy takes its place by its time"
// (the copy came after post 100).
test("BUG-580: what Refresh brings goes in by its time, so a linked server's earlier post copied here lands where it was said", async () => {
  const copy = { ...post(60), type: "federated_chat", content: "Copied from the linked server", timestamp: post(60).timestamp + 1800000, message_id: 101 };
  const view = loadReadView((u) => {
    if (u.startsWith("/api/channels")) return { channels: [{ id: "announcements", name: "announcements" }] };
    if (u.includes("after=100")) return { messages: [copy, { ...post(101), message_id: 102 }], cursor: 102 };
    if (u.startsWith("/api/messages")) return { messages: posts(51, 100), cursor: 100, older: 51 };
    return null;
  });
  await settle();
  assert.equal(view.list.children.length, 50, "the newest fifty posts");
  view.el("read-refresh").fire("click");
  await settle();
  assert.ok(view.asked.some((u) => u.includes("after=100")), "Refresh reads what came after: " + view.asked.join(", "));
  const words = view.list.children.map((li) => li.children[2].textContent);
  assert.equal(words.length, 52, "both posts, once");
  assert.equal(words[41], "Copied from the linked server", "the copy takes its place by its time: " + words.slice(39, 44).join(" | "));
  assert.equal(words[42], "Release notes 60");
  assert.equal(words[0], "Release notes 101", "a new post on top");
});

// 5. OPENING A ROOM (BUG-590, 2026-12-20; the operator: "the website seems to be having problems
// displaying chat message history. I've also been having weird issues switching between chats in
// that it doesn't always load the channel I'm trying to load").

// A post in #global: its own times, an hour apart from a day of their own.
const gpost = (i) => ({ type: "chat", from: BOT2, from_name: "Releases", channel: "global", content: "Global line " + i, timestamp: Date.UTC(2026, 5, 1, 0) + i * 3600000, message_id: 1000 + i });
const drawnTimes = (page) => page.list.children.filter((el) => el.dataset && el.dataset.timestamp).map((el) => Number(el.dataset.timestamp));

// A room's whole history fits one read: its top says this is the start, in words. Before the page's
// words had loaded (BUG-586's order: shell.js added them after the chat's own scripts), asking for
// them threw inside loadHistory before a line was drawn, and the room stayed empty.
test("BUG-590: a room whose whole history fits one read is drawn even before the page's words have loaded", async () => {
  const page = loadChat();
  const loaded = page.js("window.i18n");
  page.js("window.i18n = undefined");
  await page.open({ messages: posts(1, 30), cursor: 30, older: 0 });
  page.js("(w) => { window.i18n = w; }")(loaded);
  assert.equal(order(page).length, 30, "every post of the room is drawn");
});

// Each room's reads take a signature and a trip to the server. One opened and left before its
// answer came drew that answer into the room opened since, below its own lines, and its pins
// replaced the open room's.
test("BUG-590: an answer for a room left behind draws nothing in the room opened since, nor sets its pins", async () => {
  const page = loadChat();
  page.js("switchChannel('announcements')");
  await settle();
  page.js("switchChannel('global')");
  await settle();
  const globalPin = { from_key: BOT2, from_name: "Releases", content: "Global pin", original_timestamp: gpost(1).timestamp, pinned_by: ME, pinned_at: 1 };
  const annPin = { from_key: BOT, from_name: "Announcer", content: "Announcements pin", original_timestamp: post(1).timestamp, pinned_by: ME, pinned_at: 1 };
  await page.answer("messages", { messages: [gpost(1), gpost(2), gpost(3)], cursor: 1003, older: 0 }, true, "channel=global");
  await page.answer("pins", { pins: [globalPin] }, true, "channel=global");
  // #announcements' answers come late, after #global's.
  await page.answer("messages", { messages: posts(1, 30), cursor: 30, older: 0 }, true, "channel=announcements");
  await page.answer("pins", { pins: [annPin] }, true, "channel=announcements");
  const want = [gpost(1), gpost(2), gpost(3)].map((m) => m.timestamp);
  assert.deepStrictEqual(drawnTimes(page), want, "the open room shows its own lines only");
  assert.deepStrictEqual(page.js("currentPins.map((p) => p.content)"), ["Global pin"], "and its own pins");
});

// A room's history holds linked servers' copies since BUG-580 (`federated_chat` rows, which carry
// `from_key` and `server_id`, no `from`). The history drew each as a local line with no sender (its
// row's key "undefined"), so copies from different people ran together under one name, without the
// server they came from, and the same copy coming live was drawn a second time.
test("BUG-590: a linked server's copy in a room's history is drawn as its live copy is, under its server, once", async () => {
  const page = loadChat();
  // What each line is drawn with (this stand-in document keeps no row's markup): who, whose key,
  // and whether it is drawn as a linked server's copy.
  // (esc escapes through the document, which this stand-in does not have: the same by string.)
  page.js(`esc = (t) => String(t == null ? '' : t).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')`);
  page.js("window.__drawn = []; { const draw = addChatMessage; addChatMessage = function (...a) { __drawn.push({ author: a[0], key: a[3], ts: a[2], federated: !!a[8] }); return draw.apply(this, a); }; }");
  const copy = { type: "federated_chat", server_id: "https://public.guide", server_name: "public.guide", from_name: "Guide Person", from_key: "ab".repeat(32), content: "Copied from the linked server", timestamp: post(31).timestamp, channel: "announcements", message_id: 31 };
  await page.open({ messages: [...posts(1, 30), copy], cursor: 31, older: 0 });
  const rows = () => page.list.children.filter((el) => el.dataset && Number(el.dataset.timestamp) === copy.timestamp);
  assert.equal(rows().length, 1, "the copy is drawn");
  assert.equal(rows()[0].dataset.from, "fed:https://public.guide", "under its server, as the live copy is");
  const drawn = page.js("__drawn").filter((d) => d.ts === copy.timestamp);
  assert.equal(drawn.length, 1);
  assert.ok(drawn[0].federated, "drawn as a linked server's copy");
  assert.ok(drawn[0].author.includes("public.guide") && drawn[0].author.includes("Guide Person"), "its server named beside the poster: " + drawn[0].author);
  await page.js("(m) => handleMessage(m)")(copy);
  await settle();
  assert.equal(rows().length, 1, "the same copy coming live is not drawn again");
});

// A read the server refuses was drawn as an empty room without a word: the website read every
// answer as JSON, and the relay's "too many requests" refusal (429, ip_limit.rs: a signed read is a
// POST, so it shared the allowance of writes) is a sentence, so the read threw and was dropped.
test("BUG-590: a refused read of a room is said at its top, and read again by itself after the server's wait", async () => {
  const page = loadChat();
  const timers = [];
  page.ctx.setTimeout = (fn, ms) => { timers.push({ fn, ms }); return timers.length; };
  const done = page.js("loadHistory()");
  await settle();
  const i = page.reads.findIndex((r) => r.url.startsWith("/api/messages"));
  const [busy] = page.reads.splice(i, 1);
  busy.resolve({ ok: false, status: 429, headers: { get: (h) => (String(h).toLowerCase() === "retry-after" ? "3" : null) }, json: async () => { throw new SyntaxError("Unexpected token 'T'"); } });
  await done;
  await settle();
  assert.equal(order(page).length, 0, "nothing to draw yet");
  assert.equal(topWords(page), words(page, "chat.room_read_busy", { seconds: 3 }), "the top says the server asked to wait, and for how long");
  assert.ok(!topOf(page).hidden, "and shows");
  const wait = timers.find((t) => t.ms === 3000);
  assert.ok(wait, "the room is read again once the wait is over: " + JSON.stringify(timers.map((t) => t.ms)));
  wait.fn();
  await settle();
  await page.answer("messages", { messages: posts(1, 30), cursor: 30, older: 0 });
  assert.equal(order(page).length, 30, "read again, the room is drawn");
  assert.equal(topWords(page), words(page, "chat.older_start", { channel: "announcements" }), "and its top says what it says for any room read whole");
  assert.equal(reads(page, "pins").length + reads(page, "reactions").length >= 1, true, "its pins and reactions are read again with it");

  // Any other failure: said, with the server's words when it gave any, and Try again.
  const other = loadChat();
  const done2 = other.js("loadHistory()");
  await settle();
  await other.answer("messages", { error: "This channel is for people with a name on this server." }, false);
  await done2;
  assert.equal(topWords(other), words(other, "chat.room_read_failed") + " This channel is for people with a name on this server. " + words(other, "chat.room_read_retry"), "the top says why, with Try again");
  const again = walk(topOf(other)).find((el) => el.tag === "button");
  again.fire("click");
  await settle();
  assert.equal(reads(other, "messages").length, 1, "Try again reads the room again");
});

// Red first, 2026-12-18, with HOS_WEB_DIR at a copy of web/ holding HEAD's chat scripts (the website
// before this change):
//  - 1 failed at "the top of the list is there, saying nothing while more can be read" (no top).
//  - 2 and 3 failed at "a read of messages is waiting" (scrolled to the top, nothing was read).
//  - 4 failed at "Show older messages, above the list" (no such control).
// And against deliberate breaks of the new code (a copy of web/ as changed, then broken):
//  - roomReadBack setting no scrollTop failed 1 at "post 51 stays where the reader saw it".
//  - the live stripe not put back failed 1 at "the stripes change with the poster all the way
//    down"; the page's stripes not lined up with the first line shown failed there too.
//  - the first date line left in failed 1 at "one date line per day, the day the pages meet included".
//  - appendMessage ignoring messagesTarget (rows drawn straight into the list, below the newest)
//    failed 1 at "post 51 stays where the reader saw it".
//  - `failed` never set failed 2 at "the top says the older messages could not be read".
//  - no check after the read that the room is still open failed 3 at "the room left: nothing of its
//    page is drawn".
//  - an answer with no `older` keeping the old cursor failed 3 at "an answer to before that says
//    nothing of older pages is read no further" (it was read again).
//  - loadHistory not calling roomFillScreen failed 3 at "a list too short to scroll reads the page
//    before at once".
