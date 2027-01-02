// After an erase, only the person's Enter signs up again (BUG-135, the operator's option 2,
// 2026-10-04). The web half; the relay half is tested in src/relay/features.rs and the native
// half in src/gui/connections.rs and src/net/ws_client.rs.
//
// Run:  node --test scripts/tests/erase-sign-up-again.test.js
//
// What it guards: the relay now remembers, for a limited time, that a key erased its account,
// and signs nothing up for it again unless the identify says `sign_up_again`. So that field
// must come from the person pressing Enter under the erase note, on that one socket, and never
// from a reload's auto-connect or an automatic reconnect, or the erased account would come back
// by itself exactly as before.
//
// The page scripts run as they do in the browser, in one shared global scope (node:vm), with
// the DOM replaced by a stub: elements remember what is written to them, anything else is a
// value that accepts everything (the pattern of voice-rejoin.test.js).

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const WEB = path.join(__dirname, "..", "..", "web");

function anything() {
  const fn = function () {};
  return new Proxy(fn, {
    get(_t, prop) {
      if (prop === Symbol.toPrimitive) return () => "";
      if (prop === Symbol.iterator) return function* () {};
      if (prop === "then") return undefined;
      if (prop === "firstChild") return null; // empty, so what empties an element (i18n.fill) ends
      if (prop === "length") return 0;
      return anything();
    },
    set: () => true,
    has: () => true,
    apply: () => anything(),
    construct: () => anything(),
  });
}

// An element that keeps what is written to it (value, textContent, style), so the page's
// own reads see the test's writes.
function element() {
  const target = { value: "", textContent: "", style: {}, dataset: {}, disabled: false };
  return new Proxy(target, {
    get: (t, p) => (p in t ? t[p] : anything()),
    set: (t, p, v) => { t[p] = v; return true; },
  });
}

function fakeDocument() {
  const els = new Map();
  return new Proxy({}, {
    get(_t, prop) {
      if (prop === "getElementById") {
        return (id) => {
          if (!els.has(id)) els.set(id, element());
          return els.get(id);
        };
      }
      return anything();
    },
  });
}

function fakeStorage() {
  const m = new Map();
  return {
    getItem: (k) => (m.has(k) ? m.get(k) : null),
    setItem: (k, v) => m.set(k, String(v)),
    removeItem: (k) => m.delete(k),
    clear: () => m.clear(),
  };
}

// A socket that records what it was sent; the page assigns its onopen.
function fakeSocket() {
  return { readyState: 0, sent: [], send(s) { this.sent.push(JSON.parse(s)); }, close() { this.readyState = 3; } };
}

// What the chat page loads before app.js, from its own script tags (2027-01-02: by heart until then, and the day app.js asked for a
// new file, that said "HosAge is not defined" whether or not the page had the file, which it had not). Not the words' list of the
// page, which is made when it is asked for, and not the two that draw the site's own menu and settings on a real page.
const NOT_HERE = ["shared/words/en/chat.js", "shared/shell.js", "shared/settings.js"];
function beforeApp() {
  const page = fs.readFileSync(path.join(WEB, "chat", "index.html"), "utf8");
  const all = [...page.matchAll(/<script[^>]*\ssrc="\/([^"?]+)/g)].map((m) => m[1]);
  assert.ok(all.includes("chat/app.js"), "the chat page loads app.js");
  return all.slice(0, all.indexOf("chat/app.js")).filter((rel) => !NOT_HERE.includes(rel));
}

function loadChat(storage) {
  // What crypto.js and pq.js give the page before app.js runs: an identity, ready.
  const ready = {
    getOrCreateIdentity: async () => ({ publicKeyHex: "ab12cd34", canSign: true }),
    attachPqIdentity: async () => true,
    // My key card (key cards, 2026-10-22): what the identify carries in place of a bare Kyber key.
    myKeyCard: null,
  };
  const timers = [];
  const ctx = {
    __timers: timers,
    console: { log() {}, warn() {}, error() {}, info() {}, debug() {} },
    document: fakeDocument(),
    navigator: anything(),
    location: { hash: "", host: "localhost", protocol: "https:", pathname: "/chat", search: "", reload() {} },
    localStorage: storage || fakeStorage(),
    sessionStorage: fakeStorage(),
    fetch: () => Promise.reject(new Error("no network in tests")),
    // Timers are kept, not run, so a test can run the one it means (the load-time
    // auto-connect, scheduleReconnect's redial) exactly when it chooses.
    setTimeout: (fn) => { timers.push(fn); return timers.length; },
    clearTimeout: () => {},
    setInterval: () => 0,
    clearInterval: () => {},
    WebSocket: Object.assign(function () { return fakeSocket(); }, { OPEN: 1, CONNECTING: 0, CLOSED: 3 }),
    addEventListener: () => {},
    removeEventListener: () => {},
    matchMedia: () => anything(),
    requestAnimationFrame: () => 0,
    Notification: anything(),
    crypto: new Proxy(anything(), { get: (t, p) => (p === "getRandomValues" ? (a) => globalThis.crypto.getRandomValues(a) : t[p]) }), // safe-markup.js draws its handler tokens from it
    hosNotice: () => {},
    TextEncoder,
    TextDecoder,
    URLSearchParams,
    URL,
    ...ready,
  };
  ctx.window = ctx;
  ctx.self = ctx;
  vm.createContext(ctx);
  const run = (rel) => vm.runInContext(fs.readFileSync(path.join(WEB, rel), "utf8"), ctx, { filename: rel });
  // The words as one list, which the page has as its own short one (scripts/page-words.js).
  run("shared/i18n-en.js");
  for (const rel of beforeApp()) run(rel);
  Object.assign(ctx, ready); // crypto.js and pq.js made the real ones meanwhile
  run("chat/app.js");
  run("chat/chat-my-name.js"); // who I am here, and what a command does
  for (const name of ["updateStats", "renderServerList", "addSystemMessage", "hosIcon", "shortKey", "esc"]) {
    if (typeof ctx[name] !== "function") ctx[name] = () => "";
  }
  run("chat/chat-privacy.js");
  return ctx;
}

const ERASED_FLAG = "humanity_account_erased";

// Press the login screen's Enter (or run connect() the way a reload or a restore does when
// `how` is undefined), open the socket, and return the identify it sent.
async function connectAndIdentify(ctx, how, name = "Ada") {
  ctx.document.getElementById("name-input").value = name;
  await vm.runInContext("connect", ctx)(how);
  const sock = vm.runInContext("ws", ctx);
  sock.onopen();
  sock.readyState = 1;
  const identify = sock.sent.find((m) => m.type === "identify");
  assert.ok(identify, "the socket sent an identify");
  return identify;
}

// Seen red 2026-10-04 with the `sign_up_again` lines taken out of openSocket's onopen:
// "the Enter under the erase note did not say sign_up_again".
test("Enter under the erase note says sign_up_again on that socket only", async () => {
  const storage = fakeStorage();
  storage.setItem(ERASED_FLAG, "erased");
  const ctx = loadChat(storage);
  const identify = await connectAndIdentify(ctx, "enter");
  assert.strictEqual(identify.sign_up_again, true, "the Enter under the erase note did not say sign_up_again");
  assert.strictEqual(storage.getItem(ERASED_FLAG), null, "the choice is made: the note's flag is cleared");

  // The network drops; the page reconnects by itself. That identify must not say it.
  const first = vm.runInContext("ws", ctx);
  first.close();
  vm.runInContext("ws = null; openSocket();", ctx);
  const again = vm.runInContext("ws", ctx);
  assert.notStrictEqual(again, first, "a new socket");
  again.onopen();
  const reconnect = again.sent.find((m) => m.type === "identify");
  assert.ok(reconnect, "the reconnect identified");
  assert.ok(!("sign_up_again" in reconnect), "an automatic reconnect said sign_up_again");
});

// Seen red 2026-10-04 with signUpAgainChoice ignoring `how` (any connect under the note):
// "a connect that was not the person's Enter said sign_up_again".
test("a connect that is not the person's Enter never says it, note or not", async () => {
  const storage = fakeStorage();
  storage.setItem(ERASED_FLAG, "erased");
  const ctx = loadChat(storage);
  const identify = await connectAndIdentify(ctx, undefined);
  assert.ok(!("sign_up_again" in identify), "a connect that was not the person's Enter said sign_up_again");

  // And Enter with no erase note says nothing either.
  const fresh = loadChat(fakeStorage());
  const plain = await connectAndIdentify(fresh, "enter");
  assert.ok(!("sign_up_again" in plain), "Enter with no erase here said sign_up_again");
});

// The relay's answer to a key it remembers erasing (`earlier`: true) puts the note back, and
// the next Enter is the person's choice to come back.
//
// Seen red 2026-10-04 with the `sign_up_again` lines taken out of openSocket's onopen:
// "Expected values to be strictly equal" (undefined, not true).
test("an earlier erase told by the server brings the note back, and Enter then signs up again", async () => {
  const storage = fakeStorage();
  const ctx = loadChat(storage);
  await connectAndIdentify(ctx, "enter");
  await vm.runInContext("handleMessage", ctx)({ type: "account_erased", to: "ab12cd34", partial: false, earlier: true });
  assert.strictEqual(storage.getItem(ERASED_FLAG), "erased", "the note's flag is set");
  assert.strictEqual(storage.getItem("humanity_name"), null, "the saved name is forgotten, so a reload does not connect");
  const identify = await connectAndIdentify(ctx, "enter");
  assert.strictEqual(identify.sign_up_again, true);
});

// AN ERASE RESETS THE MAILBOX READ POSITION (BUG-259's review, 2026-11-06; the desktop's
// account_erased_resets_the_mailbox_read_position). The erase empties this identity's mailbox
// here, the marker holding its last number included, so a sign-up again the same day numbers its
// first envelopes from the day's base, below where this browser had read to. The receipt resets
// the store's read position and saves it; resetReadPosition itself sets it to 0 and saves.
//
// Seen red 2026-11-06 with the resetReadPosition line taken out of app.js's account_erased case:
// "the receipt resets the mailbox read position" (it was never called).
test("account_erased resets the mailbox read position", async () => {
  const ctx = loadChat(fakeStorage());
  await connectAndIdentify(ctx, "enter");
  const calls = [];
  vm.runInContext("hosDmStore", ctx).resetReadPosition = () => { calls.push("reset"); return Promise.resolve(); };
  await vm.runInContext("handleMessage", ctx)({ type: "account_erased", to: "ab12cd34", partial: false });
  assert.deepStrictEqual(calls, ["reset"], "the receipt resets the mailbox read position");

  // The store's own reset: the read position to 0, then saved.
  const store = { console: { warn() {}, log() {} }, crypto: anything(), TextEncoder, TextDecoder, setTimeout, clearTimeout };
  store.window = store;
  vm.createContext(store);
  vm.runInContext(fs.readFileSync(path.join(WEB, "chat", "chat-dm-store.js"), "utf8"), store, { filename: "chat/chat-dm-store.js" });
  const s = vm.runInContext("hosDmStore", store);
  let saved = 0;
  Object.assign(s, { _db: {}, _key: {}, scope: "ab12cd34@localhost", highWater: 21772632070, _persistMeta: async () => { saved++; } });
  await s.resetReadPosition();
  assert.strictEqual(s.highWater, 0, "read from the beginning");
  assert.strictEqual(saved, 1, "and saved");
});

// The sentence before the erase: the real number of days, the same words as native
// (src/relay/storage/erased_accounts.rs `erase_memory_sentence`, whose test pins this text).
// It names the backups (review finding 2: "after that nothing of it is left" was not true of
// them), and says nothing at all when the server's number is unknown (finding 6: a promise
// about a server that may not keep it is worse than none).
//
// Seen red 2026-10-04 on c0c04fc39 (the old sentence): "Expected values to be strictly
// equal" ('... after that nothing of it is left.' against the new words).
test("the erase sentence names the server's days in the native words, and the backups", () => {
  const ctx = loadChat();
  const say = vm.runInContext("eraseMemorySentence", ctx);
  assert.strictEqual(
    say(30),
    "After the erase this server remembers for up to 30 days that this account was erased, as a one-way fingerprint that is not your name or your data, so your other devices do not sign you up again by themselves; then the entry is deleted here, and a copy of it in this server's backups lasts until that backup is deleted."
  );
  assert.match(say(1), /for up to 1 day that/);
  assert.strictEqual(say(null), "", "a sentence was promised with no number from the server");
  assert.strictEqual(say(0), "");
});

// Review finding 17: drive the page's own automatic paths, not openSocket() by hand. The
// redial scheduleReconnect sets after a drop, and the auto-connect a reload makes when a name
// is saved, never say sign_up_again, even right after the person's Enter said it, or with the
// erase note's flag still set.
//
// Seen red 2026-10-04 with scheduleReconnect's redial changed to openSocket({ signUpAgain:
// true }): "the redial after a drop said sign_up_again".
test("the automatic redial and the reload's auto-connect never say sign_up_again", async () => {
  const storage = fakeStorage();
  storage.setItem(ERASED_FLAG, "erased");
  const ctx = loadChat(storage);
  const identify = await connectAndIdentify(ctx, "enter");
  assert.strictEqual(identify.sign_up_again, true);

  // The network drops: the page's own onclose schedules the redial; run it.
  const first = vm.runInContext("ws", ctx);
  first.readyState = 3;
  const before = ctx.__timers.length;
  first.onclose();
  assert.ok(ctx.__timers.length > before, "a drop scheduled no redial");
  ctx.__timers[ctx.__timers.length - 1]();
  const redial = vm.runInContext("ws", ctx);
  assert.notStrictEqual(redial, first, "the redial opened a new socket");
  redial.onopen();
  const again = redial.sent.find((m) => m.type === "identify");
  assert.ok(again, "the redial identified");
  assert.ok(!("sign_up_again" in again), "the redial after a drop said sign_up_again");

  // A reload with a saved name connects by itself (app.js, at load): never the choice.
  const reloaded = fakeStorage();
  reloaded.setItem("humanity_name", "Ada");
  reloaded.setItem(ERASED_FLAG, "erased");
  const page = loadChat(reloaded);
  assert.ok(page.__timers.length > 0, "a saved name scheduled no auto-connect");
  await page.__timers[0]();
  const sock = vm.runInContext("ws", page);
  assert.ok(sock, "the auto-connect opened a socket");
  sock.onopen();
  const auto = sock.sent.find((m) => m.type === "identify");
  assert.ok(auto, "the auto-connect identified");
  assert.ok(!("sign_up_again" in auto), "a reload's auto-connect said sign_up_again");
});

// Review finding 17: the number of days is read from the server's real answer. The field
// name is the one the relay serializes (src/relay/api.rs ServerInfoResponse), so a rename on
// either side fails here instead of silently falling back.
//
// Seen red 2026-10-04 with eraseMemoryDays reading `info.erase_days`: "Expected values to be
// strictly equal" (null, not 12).
test("the erase dialog reads the days from /api/server-info's real field", async () => {
  const api = fs.readFileSync(path.join(__dirname, "..", "..", "src", "relay", "api.rs"), "utf8");
  const struct = api.slice(api.indexOf("pub struct ServerInfoResponse"));
  assert.match(struct.slice(0, struct.indexOf("\n}")), /pub erased_accounts_ttl_days: i64,/, "the relay no longer sends erased_accounts_ttl_days");
  const ctx = loadChat();
  let asked = null;
  ctx.fetch = async (url) => { asked = url; return { ok: true, json: async () => ({ name: "x", erased_accounts_ttl_days: 12 }) }; };
  const days = await vm.runInContext("eraseMemoryDays", ctx)();
  assert.strictEqual(asked, "/api/server-info");
  assert.strictEqual(days, 12);
  ctx.fetch = async () => ({ ok: true, json: async () => ({ name: "an older relay" }) });
  assert.strictEqual(await vm.runInContext("eraseMemoryDays", ctx)(), null, "a relay without the field gave a number");
});

// The Tasks board signs in on its own socket. Review finding 10: it did not know
// `account_erased`, so it kept retrying (5 s doubling to a minute) and told the person to
// "check the connection". It is a refusal: the page says why and waits for the next click.
//
// Seen red 2026-10-04 on c0c04fc39: "the Tasks page did not take account_erased as a
// refusal".
test("the Tasks page takes account_erased as a refusal and stops retrying", async () => {
  const timers = [];
  const sockets = [];
  const ctx = {
    console: { log() {}, warn() {}, error() {}, info() {}, debug() {} },
    document: fakeDocument(),
    navigator: anything(),
    location: { hash: "", host: "localhost", protocol: "https:", pathname: "/tasks", search: "" },
    localStorage: fakeStorage(),
    fetch: () => Promise.reject(new Error("no network in tests")),
    setTimeout: (fn) => { timers.push(fn); return timers.length; },
    clearTimeout: () => {},
    WebSocket: Object.assign(function () {
      const handlers = {};
      const s = {
        readyState: 1, sent: [],
        addEventListener(t, fn) { (handlers[t] = handlers[t] || []).push(fn); },
        send(m) { this.sent.push(JSON.parse(m)); },
        close() { this.readyState = 3; (handlers.close || []).forEach((f) => f()); },
        fire(t, ev) { (handlers[t] || []).forEach((f) => f(ev)); },
      };
      sockets.push(s);
      return s;
    }, { OPEN: 1, CONNECTING: 0, CLOSED: 3 }),
    TextEncoder,
    btoa: (s) => Buffer.from(s, "binary").toString("base64"),
    crypto: { getRandomValues: (a) => globalThis.crypto.getRandomValues(a) }, // safe-markup.js's handler tokens
  };
  ctx.window = ctx;
  vm.createContext(ctx);
  // The page's words, as tasks.html loads them before the page (2026-10-23): the checks below
  // then read the English a person sees, not a key name.
  for (const rel of ["shared/safe-markup.js", "shared/i18n-en.js", "shared/i18n.js"]) {
    vm.runInContext(fs.readFileSync(path.join(WEB, rel), "utf8"), ctx, { filename: rel });
  }
  vm.runInContext(fs.readFileSync(path.join(WEB, "pages", "tasks-app.js"), "utf8"), ctx, { filename: "tasks-app.js" });
  vm.runInContext("loadTaskIdentity = async () => ({ dilithiumPublicHex: 'ab12cd34' })", ctx);
  assert.strictEqual(await vm.runInContext("ensureTaskWs", ctx)(), true);
  const sock = sockets[sockets.length - 1];
  sock.fire("open");
  assert.ok(sock.sent.find((m) => m.type === "identify"), "the page identified");
  const before = timers.length;
  sock.fire("message", { data: JSON.stringify({ type: "account_erased", to: "ab12cd34", partial: false, earlier: true }) });
  assert.match(vm.runInContext("taskWsRefusal", ctx), /erased/, "the Tasks page did not take account_erased as a refusal");
  assert.strictEqual(sock.readyState, 3, "the refused socket was left open");
  assert.strictEqual(timers.length, before, "the page scheduled another sign-in after the refusal");
  assert.match(vm.runInContext("taskSignInHelp()", ctx), /erased/, "the person is not told why");
});

// ── A name held, a passing fault, and the backoff (2026-11-29, the fifth and sixth reviews) ──
// name_held keeps the saved name (name_taken forgets it) and redials nothing by itself; retry_later
// is not a refusal; and the backoff starts again only once the server signs the socket in, never on
// a socket that merely opened (a server failing every sign-in was redialled about every second).
// Seen red 2026-11-29 with `reconnectDelay = 1000` back in ws.onopen: "a socket that only opened
// does not reset the backoff" failed (left 1000).
test("name_held keeps the saved name, retry_later is no refusal, and the backoff resets only once signed in", async () => {
  const storage = fakeStorage();
  storage.setItem("humanity_name", "Mia");
  const ctx = loadChat(storage);
  await connectAndIdentify(ctx, undefined, "Mia");
  vm.runInContext("reconnectDelay = 8000", ctx);
  const sock = vm.runInContext("ws", ctx);
  sock.onopen();
  assert.strictEqual(vm.runInContext("reconnectDelay", ctx), 8000, "a socket that only opened does not reset the backoff");
  await vm.runInContext("handleMessage", ctx)({ type: "retry_later", message: "The server could not check your name just now." });
  assert.strictEqual(storage.getItem("humanity_name"), "Mia", "a passing fault keeps the name");
  assert.ok(vm.runInContext("ws", ctx), "and is no refusal: the socket is left for the server to close");
  // What other scripts give the page before a peer list is taken (the sign-in's own steps).
  for (const name of ["requestPersistentStorage", "loadReactionsForChannel", "requestNotifications"]) if (typeof ctx[name] !== "function") ctx[name] = () => {};
  await vm.runInContext("handleMessage", ctx)({ type: "peer_list", peers: [] });
  assert.strictEqual(vm.runInContext("reconnectDelay", ctx), 1000, "signed in: the backoff starts again");
  const timers = ctx.__timers.length;
  await vm.runInContext("handleMessage", ctx)({ type: "name_held", message: "An admin of this server released the name 'Mia' from this identity." });
  assert.strictEqual(storage.getItem("humanity_name"), "Mia", "name_held keeps the saved name");
  assert.strictEqual(vm.runInContext("ws", ctx), null, "the socket is closed");
  assert.strictEqual(ctx.__timers.length, timers, "and nothing redials by itself");
  assert.match(ctx.document.getElementById("login-error").textContent, /released the name 'Mia'/, "the server's words on the sign-in screen");
});

