// The open room read again when the relay says this socket fell behind (BUG-466 (1), 2026-12-08),
// in the web chat client. The desktop app's twin is src/gui/pages/chat/room_history.rs, tested by
// src/engine/room_history_tests.rs.
//
// Run: node --test scripts/tests/room-resync-web.test.js   (in `just rig-tests`)
//
// The page's scripts run as they do in the browser, in one shared global scope (node:vm), in
// web/chat/index.html's order: the words (i18n-en.js, i18n.js), the pieces app.js calls, app.js
// itself, chat-messages.js and chat-room-history.js. The document is a stand-in that records each
// drawn row in order (as block-web.test.js records them) and finds a row by its sender and time;
// fetch answers the room's reads only when the test says, so a live line can arrive while a read is
// on its way. HOS_WEB_DIR points it at another copy of web/ (used to see each test red).
//
// What it proves:
//  1. On `resync` the open room is read again (its newest 100 lines, its reactions, its pins); a
//     live line that arrives meanwhile waits; the line the socket skipped is drawn once, in its
//     place before the live line, and no line shown is drawn twice. A direct message open reads
//     nothing.
//  2. What the read brings is the server's: an edit skipped on the way is taken (never on the line
//     being edited here), the reactions are exactly the server's (one taken back while behind is
//     gone), the pins are its list, and a line of mine whose echo was skipped is marked sent.
//  3. A gap longer than one read is said, in the app's own voice, where the lines are missing.
//  4. A new socket after a lost connection reads the open room again; the first socket does not
//     (its room is loaded when it opens).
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
const ANN = "b2".repeat(32);
const BEN = "c3".repeat(32);
const CY = "d4".repeat(32);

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

// An element that keeps what is written to it and absorbs the rest. Its `.edit-area` is there only
// while the test says the row is being edited (`editing`), as chat-messages.js startEditMode adds one.
function fakeElement(tag) {
  const own = { tag, children: [], style: {}, dataset: {}, className: "", textContent: "", value: "", disabled: false, editing: false };
  own.appendChild = (c) => { own.children.push(c); return c; };
  own.querySelector = (sel) => (sel === ".edit-area" ? (own.editing ? fakeElement("div") : null) : anything());
  return new Proxy(own, {
    get(t, prop) {
      if (prop === "then") return undefined;
      if (prop in t) return t[prop];
      return anything();
    },
    set(t, prop, v) { t[prop] = v; return true; },
  });
}

// The document: one kept element per id, and a row found by its sender and time among those drawn.
function fakeDocument(state) {
  const byId = new Map();
  const kept = (k) => { if (!byId.has(k)) byId.set(k, fakeElement(k)); return byId.get(k); };
  const rowSel = /^\.message\[data-from="([^"]*)"\]\[data-timestamp="([^"]*)"\]$/;
  return new Proxy({}, {
    get(_t, prop) {
      if (prop === "createElement") return fakeElement;
      if (prop === "getElementById") return (id) => kept(id);
      if (prop === "querySelector") {
        return (sel) => {
          const m = rowSel.exec(String(sel));
          if (m) return state.drawn.find((el) => el.dataset && el.dataset.from === m[1] && String(el.dataset.timestamp) === m[2]) || null;
          return String(sel).startsWith(".reactions[") ? kept(sel) : null;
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

function fakeSocket() {
  return { readyState: 1, sent: [], send(s) { this.sent.push(JSON.parse(s)); }, close() {} };
}

async function settle() {
  for (let i = 0; i < 50; i++) await new Promise((r) => setImmediate(r));
}

// The chat page, signed in as ME with #global open. The room's reads (`/api/messages`,
// `/api/reactions`, `/api/pins`) wait in `reads` until the test answers them.
function loadChat() {
  const state = { drawn: [] };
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
    WebSocket: Object.assign(function () { return fakeSocket(); }, { OPEN: 1, CONNECTING: 0, CLOSED: 3 }),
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
  ctx.document = fakeDocument(state);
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
  run("chat/chat-dms.js"); // activeDmPartner, which says whether a direct message is open
  // Not in a copy of web/ from before this change (a red run).
  if (fs.existsSync(path.join(WEB, "chat", "chat-room-history.js"))) run("chat/chat-room-history.js");
  // Page pieces from scripts this test does not load (icons.js, chat-ui.js).
  for (const name of ["hosIcon", "updateStats", "roleBadge"]) if (typeof ctx[name] !== "function") ctx[name] = () => "";
  // Record each row drawn into the message list, in order.
  ctx.appendMessage = (el) => { state.drawn.push(el); };
  const sock = fakeSocket();
  vm.runInContext("(s, me) => { ws = s; myKey = me; myName = 'Me_1'; activeChannel = 'global'; identityConfirmed = true; }", ctx)(sock, ME);
  const handle = async (msg) => { await vm.runInContext("handleMessage", ctx)(msg); await settle(); };
  const js = (src) => vm.runInContext(src, ctx);
  // Answer the room reads waiting, by what they read: `messages`, `reactions`, `pins` (an answer
  // left out is an empty list).
  const answer = async (body) => {
    for (const r of reads.splice(0)) {
      const what = /^\/api\/(\w+)/.exec(r.url)[1];
      r.resolve({ ok: true, status: 200, json: async () => ({ [what]: body[what] || [] }) });
    }
    await settle();
  };
  return { ctx, state, reads, sock, handle, js, answer };
}

const line = (from, name, ts, content) => ({ type: "chat", from, from_name: name, content, timestamp: ts, channel: "global" });
// What the list shows, in order: each row's sender's time, or "[gap]" for the app's line where
// lines are missing.
const order = (page) => page.state.drawn.map((el) => (String(el.className).includes("app-line") ? "[gap]" : Number(el.dataset.timestamp)));

// 1. THE OPEN ROOM IS READ AGAIN ON A RESYNC, AND A SKIPPED LINE SHOWS ONCE, IN ITS PLACE. Ann's line
// at 3,000 never reached this socket; the relay says so. A live line comes while the read is on its
// way: it waits, and the skipped line is drawn before it.
test("BUG-466: a resync reads the open room again; the skipped line shows once, before the live line that waited", async () => {
  const page = loadChat();
  await page.handle(line(ANN, "Ann", 1000, "Seeds are in."));
  await page.handle(line(BEN, "Ben", 2000, "Tomatoes too."));
  await page.handle({ type: "resync" });
  const asked = page.reads.map((r) => r.url.replace(/\?.*/, "")).sort();
  assert.deepEqual(asked, ["/api/messages", "/api/pins", "/api/reactions"], "the open room is read again: its lines, reactions and pins");
  assert.ok(page.reads.find((r) => r.url.startsWith("/api/messages")).url.includes("limit=100"), "its newest 100 lines, the read it got when it opened");
  await page.handle(line(CY, "Cy", 4000, "Water at noon."));
  assert.deepEqual(order(page), [1000, 2000], "a live line waits while the read is on its way");
  await page.answer({
    messages: [line(ANN, "Ann", 1000, "Seeds are in."), line(BEN, "Ben", 2000, "Tomatoes too."), line(ANN, "Ann", 3000, "And the beans."), line(CY, "Cy", 4000, "Water at noon.")],
  });
  assert.deepEqual(order(page), [1000, 2000, 3000, 4000], "the skipped line shows once, in its place, and no line shown is drawn twice");

  // A direct message open: its history lives in this browser, and the server is asked nothing.
  page.js(`(k) => { activeDmPartner = k; }`)(ANN);
  await page.handle({ type: "resync" });
  assert.equal(page.reads.length, 0, "nothing is read for a direct message");
});

// 2. WHAT THE READ BRINGS IS THE SERVER'S: edits, reactions and pins, and my line's sent mark.
test("BUG-466: the read takes an edit skipped on the way (never the line being edited), the server's reactions and pins, and marks my line sent", async () => {
  const page = loadChat();
  await page.handle(line(ANN, "Ann", 1000, "Seeds are in."));
  await page.handle(line(BEN, "Ben", 2000, "Tomatoes too."));
  await page.handle(line(ME, "Me_1", 2500, "Mine, as sent."));
  await page.handle(line(ME, "Me_1", 2600, "Mine, waiting."));
  // Cy reacted to Ann's line and took it back while this socket was behind; Ben's reaction stays.
  await page.handle({ type: "reaction", target_from: ANN, target_timestamp: 1000, emoji: "x", from: CY });
  await page.handle({ type: "reaction", target_from: ANN, target_timestamp: 1000, emoji: "+", from: BEN });
  // I am editing my line at 2,500 here; my line at 2,600 went out and its echo was skipped.
  page.js("(r) => { r.editing = true; }")(page.state.drawn.find((el) => Number(el.dataset.timestamp) === 2500));
  page.js("pendingLines.set('2600', 'Mine, waiting.')");
  await page.handle({ type: "resync" });
  const pins = [{ from_key: BEN, from_name: "Ben", content: "Tomatoes, and peppers.", original_timestamp: 2000, pinned_by: "Ann", pinned_at: 9 }];
  await page.answer({
    messages: [line(ANN, "Ann", 1000, "Seeds are in."), line(BEN, "Ben", 2000, "Tomatoes, and peppers."), line(ME, "Me_1", 2500, "Mine, edited on my phone."), line(ME, "Me_1", 2600, "Mine, waiting.")],
    reactions: [{ target_from: ANN, target_timestamp: 1000, emoji: "+", reactor_key: BEN, reactor_name: "Ben" }],
    pins,
  });
  // The words each row was drawn from, as chat-messages.js keeps them for its thread view.
  const words = (ts) => page.js("(r) => threadParentWords.get(r)")(page.state.drawn.find((el) => Number(el.dataset.timestamp) === ts));
  assert.equal(words(2000), "Tomatoes, and peppers.", "an edit skipped on the way is taken");
  assert.equal(words(2500), "Mine, as sent.", "the line I am editing keeps its words");
  assert.deepEqual(order(page), [1000, 2000, 2500, 2600], "and nothing is drawn twice");
  const reactions = page.js(`(k) => Object.fromEntries(Object.entries(messageReactions[k] || {}).map(([e, s]) => [e, [...s]]))`)(ANN + ":1000");
  assert.deepEqual(reactions, { "+": [BEN] }, "the reactions are the server's: one taken back while behind is gone, one still there stays");
  assert.deepEqual(JSON.parse(JSON.stringify(page.js("currentPins"))), pins, "the pins are the server's list");
  assert.equal(page.js("pendingLines.has('2600')"), false, "my line whose echo was skipped is marked sent");
});

// 3. A GAP LONGER THAN ONE READ IS SAID, NEVER SILENT. A hundred and twenty lines came while this
// socket was behind; one read brings the newest hundred, and the server cannot be asked for those
// before them. The app's own line stands where lines are missing; a read that is not full, or whose
// oldest line was shown, marks nothing.
test("BUG-466: a gap longer than one read is marked in the app's own voice where the lines are missing", async () => {
  const page = loadChat();
  await page.handle(line(ANN, "Ann", 1000, "Before the gap."));
  await page.handle({ type: "resync" });
  const hundred = Array.from({ length: 100 }, (_, i) => line(BEN, "Ben", 10000 + i, "line " + i));
  await page.answer({ messages: hundred });
  const now = order(page);
  assert.deepEqual(now.slice(0, 3), [1000, "[gap]", 10000], "the gap is marked where lines are missing");
  assert.equal(now.length, 102);
  const gap = page.state.drawn[1];
  const text = gap.children.map((c) => c.textContent).join("");
  assert.ok(text.includes("100"), "it says how many one read brings: " + text);

  // Not full: the whole room, no gap.
  const small = loadChat();
  await small.handle(line(ANN, "Ann", 1000, "Before."));
  await small.handle({ type: "resync" });
  await small.answer({ messages: hundred.slice(1) });
  assert.ok(!order(small).includes("[gap]"), "a read that is not full is the whole room");
});

// 4. A NEW SOCKET AFTER A LOST CONNECTION READS THE OPEN ROOM AGAIN. The website never did (the
// desktop always has): lines said while the connection was gone showed only once the room was
// opened again.
test("BUG-466: a new socket after a lost connection reads the open room again; the first does not", async () => {
  const page = loadChat();
  await page.handle({ type: "peer_list", peers: [] });
  assert.equal(page.reads.length, 0, "the first socket: its room is loaded when it opens");
  page.js("(s) => { ws = s; }")(fakeSocket());
  await page.handle({ type: "peer_list", peers: [] });
  assert.ok(page.reads.some((r) => r.url.startsWith("/api/messages")), "a new socket reads the open room again");
  await page.answer({ messages: [line(ANN, "Ann", 5000, "Said while you were away.")] });
  assert.deepEqual(order(page), [5000], "and draws what was said meanwhile");
});

// 5. A LIVE ROOM LINE IS NEVER DRAWN INTO A DIRECT MESSAGE OR GROUP OPEN OVER THE ROOM. Opening a
// DM keeps `activeChannel` (it is the room to go back to), so the `chat` and `federated_chat` cases
// must not take "the line's room is activeChannel" to mean "the room is on screen". Going back to
// the room reads it again (closeDmView -> switchChannel), so a line skipped here is not lost.
// Found by the BUG-466 (1) agent reading app.js, 2026-12-08.
test("a live room line is not drawn into a direct message open over the room", async () => {
  const page = loadChat();
  await page.handle(line(ANN, "Ann", 1000, "Seeds are in."));
  page.js(`(k) => { activeDmPartner = k; }`)(BEN);
  await page.handle(line(CY, "Cy", 2000, "Water at noon."));
  await page.handle({ type: "federated_chat", server_id: "s9", server_name: "Riverside", from: "e5".repeat(32), from_name: "Dee", content: "Hello from Riverside.", timestamp: 3000, channel: "global" });
  assert.deepEqual(order(page), [1000], "nothing from the room is drawn while the direct message is open");
});

// Red first, 2026-12-08, each with HOS_WEB_DIR at a copy of web/ holding HEAD's app.js,
// chat-messages.js and pages, and no chat-room-history.js (the website before this change):
//  - 1 failed at "the open room is read again: its lines, reactions and pins" (nothing was read).
//  - 2 failed at "an edit skipped on the way is taken" (still "Tomatoes too.").
//  - 3 failed at "the gap is marked where lines are missing" (no read, so no line at all).
//  - 4 failed at "a new socket reads the open room again".
// And against deliberate breaks of the new code (a copy of web/ as changed, then broken): the
// `roomHoldLive` line taken out of app.js's `chat` case failed 1 at "a live line waits while the read
// is on its way"; takeRoomReactions only adding (its complete-answer branch skipped) failed 2 at "the
// reactions are the server's".
