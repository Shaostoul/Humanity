// Trading between players on the website (pages/colony.html, trading.js): the page signs in as the person, shows their
// trades in progress at the top and their finished ones in the history, starts a trade with a person,
// and reaches friends with their pass (2026-10-10 as the Trade page's test; the Market's from
// 2026-11-27, when the Trade page joined the Market, docs/design/page-audit-2026-11-24.md; Play's
// Market's since 2026-12-20, when the game's trading left Life's Market, docs/design/two-realities.md).
//
// Run: node --test scripts/tests/trading-web.test.js   (in `just rig-tests`)
//
// Before 2026-10-10, web/pages/trade-app.js sent `identify` with an old key (or a made-up
// `viewer_...` one) and never answered the relay's `identify_challenge`, so its socket was never
// signed in: the relay dropped every trade message, closed the socket after 30 seconds, and the
// page reconnected every 3 seconds for ever. And since step B (docs/design/blocking-and-safe-mode.md
// 10c, 10c-ii) a trade request reaches someone only with the friendship pass they gave the sender,
// which the page never sent.
//
// (The Market's own socket had the same flaw until it joined the trades on one socket through
// /shared/relay-session.js, BUG-411.)
//
// The page's scripts run as they do in the browser, in one shared global scope (node:vm), in
// colony.html's order: the words (i18n-en.js, i18n.js), the real /chat/pq.js (its
// `import(` of the vendored noble bundle pointed at the same bundle, which node:vm cannot import
// by itself), /shared/pq-relay-auth.js, /shared/relay-session.js, /shared/reach.js,
// /chat/chat-dm-store.js (over a stand-in IndexedDB), /shared/market-session.js and
// /pages/trading.js (marketConnect called as DOMContentLoaded would), with the DOM, the
// WebSocket, fetch and the timers replaced by stand-ins the test drives. The
// identity is REAL: derived from a seed Chat's own crypto.js saved in this browser, and the
// signatures are real ML-DSA-65, checked here the way the relay checks them. The friendship pass
// is put in the store by Chat's own code (crypto.js getDmStoreKey and chat-dm-store.js, in a
// second scope sharing the same localStorage and IndexedDB), so the page reading it proves the
// page derives the same store key from the same seed. HOS_WEB_DIR points the test at another copy
// of web/ (used to see each test red).
//
// What it proves:
//  1. colony.html loads what the page needs, in order, and starts with Trade with someone
//     hidden; Life's Market (market.html) loads none of the trades' code.
//  2. The page answers the challenge with a Dilithium3 signature over exactly
//     "hum/identify/v2\n{audience}\n{nonce}\n{public_key}" that verifies under the key it
//     identified with, which is the key derived from Chat's seed. Nothing else is sent before
//     `peer_list`, Trade with someone stays hidden until then, and no made-up or old key is ever
//     sent; then the trades are asked for on the one socket.
//  3. A refusal (a failed check, an erased account) closes the socket, stops the retry loop and
//     says why, with Try again; a plain drop retries with a delay that doubles to a minute.
//  4. With no identity in this browser the page opens no socket and says to open Chat first.
//  5. A trade request to a friend carries the pass Chat keeps (`friend_cert`), whose signature
//     names this server, the friend and the signed-in key; a request to anyone else carries
//     none; a name is looked up to its key; the page never writes Chat's store.
//  6. A refusal (`reach_refused`, kind "trade") shows the chat's sentence, REACH_REFUSED_TRADE.
//  7. An order book sell order is signed the way the relay checks it.
//  8. The band shows the trades in progress, a finished one drops into the history, and a request
//     to you is answered from its card.
//  9. An offer on a listing asks its seller to trade, with a note naming the listing in one short
//     line, and the trade opens in the trade box when the server sends it back.
//
// 10. The list says where it stands (BUG-599, GitHub #54): "Loading" until the list comes, "No
//     trades in progress" once an empty one has, and it stays so when the socket's state changes
//     after (the server's settings answer right after sign-in put Loading back for good); a list
//     that does not come in time says so, with Try again; signed out, it says it needs signing in.
//
// Red first, 2026-10-10 and 2026-11-27: see the end of this file for each deliberate break and
// what it tripped.

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, "..", "..", "web");
const reach = require(path.join(WEB, "shared", "reach.js"));
const fp = require(path.join(WEB, "shared", "friend-pass.js"));

const hex = (u8) => Buffer.from(u8).toString("hex");
const SERVER = "did:hum:4dQe1bVHyiHm1Vh8rWbx2F";
// The address the page opened (pq.js `pqAudience`, stubbed here): what every pass names since v3
// (2026-11-21), never the did:hum the server claims.
const AUD = "chat.example";
const HOST = "localhost";
const OLD_KEY = "ed25519-key-from-before-the-cutover";

// ── The vendored noble bundle and the people ────────────────────────────

let NOBLE = null;
async function noble() {
  if (NOBLE) return NOBLE;
  const src = fs.readFileSync(path.join(WEB, "shared", "vendor", "noble-pq.bundle.js"));
  NOBLE = await import("data:text/javascript;base64," + Buffer.from(src).toString("base64"));
  return NOBLE;
}

// A person from a 32-byte seed, derived the way the relay derives the identity
// (pq_crypto.rs: BLAKE3 derive_key "hum/dilithium3/v1", then ML-DSA-65 keygen).
async function person(fill) {
  const n = await noble();
  const seed = new Uint8Array(32).fill(fill);
  const dilSeed = n.blake3.create({ context: new TextEncoder().encode("hum/dilithium3/v1"), dkLen: 32 }).update(seed).digest();
  const kp = n.ml_dsa65.keygen(dilSeed);
  return { seed, pub: kp.publicKey, sk: kp.secretKey, key: hex(kp.publicKey) };
}

// What the relay does with an identify_response (broadcast.rs verify_dilithium_b64): the key from
// hex, the signature from standard base64, ML-DSA-65 over the preimage bytes.
async function relayAccepts(publicKeyHex, preimage, sigB64) {
  const n = await noble();
  try {
    return n.ml_dsa65.verify(Buffer.from(sigB64, "base64"), new TextEncoder().encode(preimage), Buffer.from(publicKeyHex, "hex"));
  } catch {
    return false;
  }
}

// ── Stand-ins ────────────────────────────────────────────────────────────

function fakeStorage() {
  const m = new Map();
  return {
    getItem: (k) => (m.has(k) ? m.get(k) : null),
    setItem: (k, v) => m.set(k, String(v)),
    removeItem: (k) => m.delete(k),
    clear: () => m.clear(),
  };
}

// Just enough IndexedDB for chat-dm-store.js, shared by Chat's scope and the page's; it counts writes.
function fakeIndexedDB() {
  const stores = { msgs: new Map(), meta: new Map() };
  const writes = [];
  const req = (result) => {
    const r = { result: undefined, onsuccess: null, onerror: null };
    setImmediate(() => { r.result = result; if (r.onsuccess) r.onsuccess(); });
    return r;
  };
  const objectStore = (name) => ({
    get: (k) => req(stores[name].get(k)),
    put: (v) => { writes.push(name); stores[name].set(v.k ?? v.scope, v); return req(undefined); },
    delete: (k) => { writes.push(name); stores[name].delete(k); return req(undefined); },
    index: () => ({ getAll: (scope) => req([...stores[name].values()].filter((v) => v.scope === scope)) }),
  });
  const db = { objectStoreNames: { contains: () => true }, transaction: (name) => ({ objectStore: () => objectStore(name) }) };
  return { open: () => req(db), writes };
}

// Whatever a script reaches for that this test does not care about.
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

// The page's elements, created on first use. Elements market.html hides with an inline
// `display:none` start hidden, read from the page itself.
function fakeDocument(htmlText) {
  const hidden = new Set();
  for (const m of htmlText.matchAll(/<[a-z]+\b[^>]*\bid="?([\w-]+)"?[^>]*>/gi)) {
    if (/display:\s*none/.test(m[0])) hidden.add(m[1]);
  }
  const make = (id) => {
    const el = {
      id,
      style: { display: hidden.has(id) ? "none" : "" },
      innerHTML: "",
      value: "",
      className: "",
      disabled: false,
      children: [],
      listeners: {},
      attrs: {},
      dataset: {},
      _text: "",
      get textContent() { return this._text + this.children.map((c) => c.textContent).join(""); },
      set textContent(v) { this._text = String(v); this.children = []; },
      appendChild(c) { this.children.push(c); return c; },
      addEventListener(t, f) { (this.listeners[t] = this.listeners[t] || []).push(f); },
      setAttribute(k, v) { this.attrs[k] = String(v); },
      after() {},
      click() { for (const f of this.listeners.click || []) f({}); },
      focus() {},
      classList: { add() {}, remove() {}, toggle() {} },
    };
    return el;
  };
  const els = new Map();
  return {
    els,
    getElementById(id) {
      if (!els.has(id)) els.set(id, make(id));
      return els.get(id);
    },
    createElement: (tag) => make("<" + tag + ">"),
    createTextNode: (t) => ({ textContent: String(t) }),
    documentElement: { setAttribute() {} },
    querySelectorAll: () => [],
    addEventListener() {},
  };
}

function fakeWebSocketClass(sockets) {
  class FakeWS {
    constructor(url) {
      this.url = url;
      this.readyState = 0;
      this.sent = [];
      this.listeners = {};
      sockets.push(this);
    }
    addEventListener(type, fn) { (this.listeners[type] = this.listeners[type] || []).push(fn); }
    fire(type, ev) { for (const fn of this.listeners[type] || []) fn(ev || {}); }
    send(s) {
      if (this.readyState !== 1) throw new Error("send on a socket that is not open");
      this.sent.push(JSON.parse(s));
    }
    close() {
      if (this.readyState === 3) return;
      this.readyState = 3;
      this.fire("close");
    }
    // Test controls.
    open() { this.readyState = 1; this.fire("open"); }
    receive(obj) { this.fire("message", { data: JSON.stringify(obj) }); }
  }
  FakeWS.CONNECTING = 0;
  FakeWS.OPEN = 1;
  FakeWS.CLOSING = 2;
  FakeWS.CLOSED = 3;
  return FakeWS;
}

async function until(cond, what, ms = 8000) {
  const t0 = Date.now();
  while (!cond()) {
    if (Date.now() - t0 > ms) throw new Error("timed out waiting for " + what);
    await new Promise((r) => setTimeout(r, 2));
  }
}
async function settle() {
  for (let i = 0; i < 30; i++) await new Promise((r) => setImmediate(r));
}

// ── Chat, in this browser: saves the seed and keeps a pass ──────────────

// Chat's own code (key-store.js store + crypto.js getDmStoreKey, chat-dm-store.js) writes the seed
// backup and, when given, the passes into the shared localStorage and IndexedDB.
async function chatKeeps({ storage, idb, me, passes }) {
  const ctx = {
    console: { log() {}, warn() {}, error() {}, info() {}, debug() {} },
    document: anything(),
    navigator: anything(),
    location: { hash: "", host: HOST, protocol: "https:", pathname: "/chat", search: "", reload() {} },
    localStorage: storage,
    sessionStorage: fakeStorage(),
    indexedDB: idb,
    fetch: () => Promise.reject(new Error("no network in tests")),
    setTimeout: () => 0,
    clearTimeout: () => {},
    setInterval: () => 0,
    clearInterval: () => {},
    addEventListener: () => {},
    removeEventListener: () => {},
    matchMedia: () => anything(),
    crypto: globalThis.crypto,
    btoa: globalThis.btoa,
    atob: globalThis.atob,
    TextEncoder,
    TextDecoder,
    URLSearchParams,
    URL,
  };
  ctx.window = ctx;
  ctx.self = ctx;
  vm.createContext(ctx);
  const run = (rel) => vm.runInContext(fs.readFileSync(path.join(WEB, rel), "utf8"), ctx, { filename: rel });
  run("shared/friend-pass.js");
  run("shared/strict-json.js");
  run("shared/key-store.js");
  run("chat/crypto.js");
  run("chat/chat-dm-store.js");
  vm.runInContext("(s) => { HosKey.store(s); mySeed32 = s; }", ctx)(me.seed);
  if (passes) {
    const store = vm.runInContext("hosDmStore", ctx);
    assert.ok(await store.init(me.key, HOST), "Chat's store loads");
    const before = idb.writes.length;
    for (const [peer, pass] of Object.entries(passes)) store.storeCertFrom(peer, pass);
    // Each pass is one encrypted write of the meta box; wait for all of them to land, so none
    // arrives after the page has started (it would read as the page writing).
    await until(() => idb.writes.length >= before + Object.keys(passes).length, "Chat's writes");
  }
}

// The pass `issuer` gives `grantee` at the server address AUD, really signed: what Chat receives and keeps.
async function realPass(issuer, grantee) {
  const n = await noble();
  const serial = "00112233445566778899aabbccddeeff";
  const may = "invite,message,trade,voice_message";
  const sig = n.ml_dsa65.sign(new TextEncoder().encode(fp.friendPassPreimage(AUD, issuer.key, grantee.key, serial, may)), issuer.sk);
  return fp.friendPassJson(AUD, serial, may, Buffer.from(sig).toString("base64"));
}

// Every element under `el` (the page builds its cards with createElement).
function descendants(el, out = []) {
  for (const c of el.children || []) {
    out.push(c);
    descendants(c, out);
  }
  return out;
}

// The button under `el` whose words are `words`.
function buttonSaying(el, words) {
  return descendants(el).find((c) => c.id === "<button>" && c._text === words);
}

// ── The Market page ─────────────────────────────────────────────────────

async function loadMarketPage({ storage, idb, members }) {
  const n = await noble();
  const html = fs.readFileSync(path.join(WEB, "pages", "colony.html"), "utf8");
  const document = fakeDocument(html);
  const sockets = [];
  const timers = new Map();
  let timerId = 0;
  const fetches = [];
  const notices = [];
  const ctx = {
    console: { log() {}, warn() {}, error() {}, info() {}, debug() {} },
    document,
    location: { protocol: "https:", host: HOST, pathname: "/colony" },
    localStorage: storage,
    indexedDB: idb,
    WebSocket: fakeWebSocketClass(sockets),
    setTimeout: (fn, ms) => { timers.set(++timerId, { fn, ms }); return timerId; },
    clearTimeout: (id) => { timers.delete(id); },
    fetch: async (url, opts) => {
      fetches.push({ url: String(url), opts: opts || {} });
      if (String(url).startsWith("/api/members?")) {
        return { ok: true, status: 200, json: async () => ({ members: members || [], total: (members || []).length }) };
      }
      return { ok: true, status: 200, json: async () => ({ id: 1, status: "open" }) };
    },
    hosNotice: (m) => { notices.push(String(m)); },
    prompt: () => null,
    holdConfirm: async () => true,
    crypto: globalThis.crypto,
    btoa: globalThis.btoa,
    atob: globalThis.atob,
    TextEncoder,
    TextDecoder,
    URLSearchParams,
    URL,
    __testImport: async (spec) => {
      if (spec !== "/shared/vendor/noble-pq.bundle.js") throw new Error("no module " + spec);
      return n;
    },
  };
  ctx.window = ctx;
  ctx.self = ctx;
  vm.createContext(ctx);
  const run = (rel, rewrite) => {
    let src = fs.readFileSync(path.join(WEB, rel), "utf8");
    if (rewrite) src = rewrite(src);
    vm.runInContext(src, ctx, { filename: rel });
  };
  // colony.html's own scripts, in its order (test 1 holds the page to it).
  run("shared/i18n-en.js");
  run("shared/i18n.js");
  run("chat/pq.js", (s) => s.replace(/\bimport\(/g, "__testImport("));
  run("shared/key-store.js");
  run("shared/pq-relay-auth.js");
  run("shared/relay-session.js");
  run("shared/reach.js");
  run("shared/names.js");
  run("chat/chat-dm-store.js");
  run("shared/market-session.js");
  run("shared/amount.js");
  run("pages/trading.js");
  // What DOMContentLoaded does for the socket.
  vm.runInContext("marketConnect()", ctx);
  const el = (id) => document.getElementById(id);
  const page = {
    ctx,
    sockets,
    timers,
    fetches,
    notices,
    el,
    get ws() { return sockets[sockets.length - 1]; },
    status: () => el("mt-status").textContent,
    newTradeShown: () => el("mt-start-btn").style.display !== "none",
    call: (name, ...args) => vm.runInContext(name, ctx)(...args),
    // Every timer due now, as if the time passed.
    async runTimers() {
      const due = [...timers.entries()];
      timers.clear();
      for (const [, t] of due) await t.fn();
      await settle();
    },
  };
  return page;
}

// A page signed in: identity derived, socket opened, challenge answered, peer_list received.
async function signedInPage(opts) {
  const page = await loadMarketPage(opts);
  await until(() => page.sockets.length === 1, "the socket");
  page.ws.open();
  page.ws.receive({ type: "identify_challenge", nonce: "ab".repeat(32), server_did: SERVER });
  await until(() => page.ws.sent.some((m) => m.type === "identify_response"), "the identify_response");
  page.ws.receive({ type: "peer_list", peers: [] });
  await settle();
  return page;
}

// Every string anywhere in the frames a page sent.
function stringsIn(v, out = []) {
  if (typeof v === "string") out.push(v);
  else if (v && typeof v === "object") for (const x of Object.values(v)) stringsIn(x, out);
  return out;
}

// ── Tests ────────────────────────────────────────────────────────────────

test("colony.html loads what the page needs, in order, with Trade with someone hidden", () => {
  const html = fs.readFileSync(path.join(WEB, "pages", "colony.html"), "utf8");
  const scriptsOf = (h) => [...h.matchAll(/<script[^>]*\bsrc="?([^"\s>]+)/g)].map((m) => m[1].replace(/\?.*$/, ""));
  const srcs = scriptsOf(html);
  const need = ["/chat/pq.js", "/shared/pq-relay-auth.js", "/shared/relay-session.js", "/shared/reach.js", "/chat/chat-dm-store.js", "/shared/market-session.js", "/pages/trading.js"];
  assert.ok(srcs.includes("/shared/amount.js") && srcs.indexOf("/shared/amount.js") < srcs.indexOf("/pages/trading.js"), "amounts before the trades that show them");
  const at = need.map((s) => srcs.indexOf(s));
  assert.ok(at.every((i) => i >= 0), "colony.html loads " + need.join(", ") + "; it loads " + srcs.join(", "));
  assert.deepEqual([...at].sort((a, b) => a - b), at, "in that order, the page last");
  assert.ok(!srcs.includes("/chat/crypto.js"), "not Chat's crypto.js: the page reads the store with its own copy of the key");
  const btn = html.match(/<button[^>]*id="mt-start-btn"[^>]*>/);
  assert.ok(btn && /display:\s*none/.test(btn[0]), "Trade with someone starts hidden");
  assert.ok(/id="trading-trades"/.test(html) && html.indexOf('id="trading-trades"') < html.indexOf('id="trading-orders"'),
    "the trades sit above the sell orders, where the person sees them first");
  // Life's Market keeps the real listings and none of the game's trading (two realities).
  const life = fs.readFileSync(path.join(WEB, "pages", "market.html"), "utf8");
  const lifeSrcs = scriptsOf(life);
  assert.ok(lifeSrcs.includes("/shared/market-session.js") && lifeSrcs.includes("/pages/market-app.js"), "Life's Market signs in on the same shared socket");
  assert.ok(!lifeSrcs.includes("/pages/trading.js") && !/id="trading-trades"|id="trading-orders"|id="trade-detail-modal"/.test(life),
    "and holds no trades, sell orders or trade box");
  assert.ok(/href="\/colony#trading"/.test(life), "it says where game items are traded");
});

test("the page answers the challenge with a real signature over the exact words, and sends nothing else before peer_list", async () => {
  const me = await person(9);
  const storage = fakeStorage();
  const idb = fakeIndexedDB();
  await chatKeeps({ storage, idb, me });
  storage.setItem("humanity_key", OLD_KEY); // what the page used to send
  const page = await loadMarketPage({ storage, idb });
  await until(() => page.sockets.length === 1, "the socket");
  const ws = page.ws;
  assert.equal(ws.url, "wss://" + HOST + "/ws");
  assert.equal(ws.sent.length, 0, "nothing before the socket opens");
  assert.ok(!page.newTradeShown(), "New trade hidden while signing in");

  ws.open();
  assert.equal(ws.sent.length, 1);
  assert.equal(ws.sent[0].type, "identify");
  assert.equal(ws.sent[0].public_key, me.key, "identify carries the Dilithium3 key derived from Chat's seed");
  assert.equal(ws.sent[0].display_name, null, "no made-up name");

  const nonce = "5f".repeat(32);
  ws.receive({ type: "identify_challenge", nonce, server_did: SERVER });
  await until(() => ws.sent.length === 2, "the identify_response");
  const resp = ws.sent[1];
  assert.equal(resp.type, "identify_response");
  assert.equal(resp.audience, HOST, "the sign-in names the address the page opened");
  assert.ok(await relayAccepts(me.key, "hum/identify/v2\n" + HOST + "\n" + nonce + "\n" + me.key, resp.sig_b64),
    "the relay's check passes: ML-DSA-65 over \"hum/identify/v2\\n{audience}\\n{nonce}\\n{public_key}\" under the identified key");
  assert.ok(!(await relayAccepts(me.key, "hum/identify/v2\n" + HOST + "\n" + "00".repeat(32) + "\n" + me.key, resp.sig_b64)),
    "and fails for another nonce, so the check means something");
  assert.ok(!(await relayAccepts(me.key, "hum/identify/v2\nother.example\n" + nonce + "\n" + me.key, resp.sig_b64)),
    "and for another server (2026-11-21: a server cannot pass another's challenge through)");

  // Before peer_list: no button, and every action sends nothing.
  assert.ok(!page.newTradeShown(), "New trade still hidden before peer_list");
  page.call("openTradeRequestModal");
  assert.notEqual(page.el("trade-request-modal").style.display, "flex", "the form does not open");
  page.el("trade-target-input").value = "c3".repeat(40);
  await page.call("sendTradeRequest");
  page.call("respondToTrade", "trade_1", true);
  await page.call("cancelTrade", "trade_1");
  await page.call("createSellOrder");
  await settle();
  assert.deepEqual(ws.sent.map((m) => m.type), ["identify", "identify_response"], "nothing else is sent before peer_list");
  assert.equal(page.fetches.length, 0, "nor fetched");

  ws.receive({ type: "peer_list", peers: [] });
  await settle();
  assert.ok(page.newTradeShown(), "Trade with someone shows once signed in");
  assert.deepEqual(ws.sent.map((m) => m.type), ["identify", "identify_response", "trade_list_request", "server_settings_request"],
    "then the trade list is asked for, on the one socket (the listings are Life's Market's)");

  const all = stringsIn(ws.sent);
  assert.ok(!all.some((s) => s.startsWith("viewer_")), "no made-up viewer_ key");
  assert.ok(!all.includes(OLD_KEY), "never the old key");
});

test("a refusal closes the socket, stops the retry loop and says why; a plain drop backs off to a minute", async () => {
  const me = await person(9);
  const storage = fakeStorage();
  const idb = fakeIndexedDB();
  await chatKeeps({ storage, idb, me });

  // The relay's check fails: the page stops.
  const page = await loadMarketPage({ storage, idb });
  await until(() => page.sockets.length === 1, "the socket");
  page.ws.open();
  page.ws.receive({ type: "identify_challenge", nonce: "ab".repeat(32), server_did: SERVER });
  await until(() => page.ws.sent.length === 2, "the identify_response");
  page.ws.receive({ type: "system", message: "Identify challenge verification failed. Reconnect and re-identify." });
  await settle();
  assert.equal(page.ws.readyState, 3, "the page closes the refused socket");
  assert.match(page.status(), /did not accept this page's sign-in: Identify challenge verification failed/, "and says why");
  assert.match(page.status(), /Try again/, "with Try again");
  assert.ok(!page.newTradeShown());
  for (let i = 0; i < 4; i++) await page.runTimers();
  assert.equal(page.sockets.length, 1, "no retry after a refusal");

  // Try again starts over.
  const retry = page.el("mt-status").children.find((c) => ((c.listeners && c.listeners.click) || []).length > 0);
  assert.ok(retry, "the Try again button");
  retry.click();
  await until(() => page.sockets.length === 2, "the socket Try again opens");

  // An erased account is a refusal too.
  page.ws.open();
  page.ws.receive({ type: "account_erased" });
  await settle();
  assert.match(page.status(), /your account on this server was erased/);
  for (let i = 0; i < 4; i++) await page.runTimers();
  assert.equal(page.sockets.length, 2, "no retry after an erased account either");

  // A plain drop retries, each wait twice the last, up to a minute.
  const page2 = await loadMarketPage({ storage, idb });
  await until(() => page2.sockets.length === 1, "the socket");
  const waits = [];
  for (let i = 0; i < 6; i++) {
    page2.ws.close();
    await settle();
    assert.match(page2.status(), /Lost the connection to the server/);
    const pending = [...page2.timers.values()];
    assert.equal(pending.length, 1, "one retry waiting");
    waits.push(pending[0].ms);
    await page2.runTimers();
    await until(() => page2.sockets.length === i + 2, "the retry's socket");
  }
  assert.deepEqual(waits, [5000, 10000, 20000, 40000, 60000, 60000]);
});

test("with no identity in this browser, no socket opens, no key is made up, and the page says to open Chat", async () => {
  const storage = fakeStorage();
  storage.setItem("humanity_key", OLD_KEY);
  const page = await loadMarketPage({ storage, idb: fakeIndexedDB() });
  await until(() => /Open Chat in this browser first/.test(page.status()), "the help line");
  for (let i = 0; i < 4; i++) await page.runTimers();
  assert.equal(page.sockets.length, 0, "no socket, so nothing sent under any key");
  assert.ok(!page.newTradeShown());
  assert.match(page.status(), /Try again/);
  // The list itself says it waits for signing in, not "Signing in to the server..." for ever (GitHub #54).
  assert.equal(page.el("mt-list").textContent, "Your trades show here once this page is signed in to the server.");
});

test("a trade request to a friend carries the pass Chat keeps, to anyone else none, and a refusal says the chat's sentence", async () => {
  const me = await person(9);
  const ann = await person(1);
  const ben = await person(2);
  const storage = fakeStorage();
  const idb = fakeIndexedDB();
  const annPass = await realPass(ann, me);
  await chatKeeps({ storage, idb, me, passes: { [ann.key]: annPass } });
  const writesBefore = idb.writes.length;
  assert.ok(writesBefore > 0, "Chat wrote its store");

  const members = [
    { name: "Ann", public_key: ann.key, role: "" },
    { name: "Annie", public_key: "e5".repeat(40), role: "" },
    { name: "Ben", public_key: ben.key, role: "" },
  ];
  const page = await signedInPage({ storage, idb, members });
  const ws = page.ws;
  const send = async (target, note) => {
    page.call("openTradeRequestModal");
    assert.equal(page.el("trade-request-modal").style.display, "flex", "the form opens once signed in");
    page.el("trade-target-input").value = target;
    page.el("trade-message-input").value = note || "";
    const before = ws.sent.length;
    await page.call("sendTradeRequest");
    await settle();
    return ws.sent.slice(before);
  };

  // To Ann, by key (as pasted, in capitals): her pass rides along.
  let out = await send(ann.key.toUpperCase(), "20 wheat seeds for a hand axe?");
  assert.equal(out.length, 1);
  assert.deepEqual(out[0], { type: "trade_request", target_key: ann.key, message: "20 wheat seeds for a hand axe?", friend_cert: annPass },
    "the request carries the pass Ann gave me, as Chat keeps it");
  const pass = fp.friendPassParse(out[0].friend_cert);
  const n = await noble();
  assert.ok(n.ml_dsa65.verify(Buffer.from(pass.sig, "base64"),
    new TextEncoder().encode(fp.friendPassPreimage(pass.aud, ann.key, me.key, pass.serial, pass.may)), ann.pub),
  "and the pass checks out the way the relay checks it: the address it names, Ann as issuer, the signed-in key as grantee");
  assert.equal(pass.aud, AUD, "the address Ann's page opened");
  assert.equal(page.el("trade-request-modal").style.display, "none", "the form closes");

  // To Ann, by name: looked up to the same key, pass and all.
  out = await send("ann");
  assert.equal(out.length, 1);
  assert.equal(out[0].target_key, ann.key, "the name is looked up to her key (one exact match, not Annie)");
  assert.equal(out[0].friend_cert, annPass);

  // To Ben: no pass held, none sent.
  out = await send(ben.key);
  assert.equal(out.length, 1);
  assert.equal(out[0].target_key, ben.key);
  assert.ok(!("friend_cert" in out[0]), "no pass for someone who gave none");

  // A name nobody has: nothing sent, the form says so.
  out = await send("Nobody_here");
  assert.equal(out.length, 0, "a name with no match sends nothing");
  assert.match(page.el("trade-request-msg").textContent, /No one named "Nobody_here" is listed/);

  // Ben's Trades audience refuses: the chat's own sentence.
  ws.receive({ type: "reach_refused", kind: "trade", to: ben.key });
  await settle();
  assert.equal(page.status(), reach.REACH_REFUSED_TRADE, "the refusal is said in the chat's words");

  // The page never wrote Chat's store, and could not: the store is open read-only, so even a
  // write asked for through it goes nowhere.
  assert.equal(idb.writes.length, writesBefore, "the page only reads Chat's store");
  const store = vm.runInContext("hosDmStore", page.ctx);
  assert.equal(store.readOnly, true, "the page opened the store read-only");
  store.storeCertFrom(ben.key, annPass);
  await store.insert({ from: ben.key, to: me.key, ts: 1, text: "x", sig: "c2ln" });
  await settle();
  await new Promise((r) => setTimeout(r, 100)); // time for an encrypted write, were one under way
  assert.equal(idb.writes.length, writesBefore, "a write through the page's read-only store is refused");
});

test("an order book sell order is signed the way the relay checks it", async () => {
  const me = await person(9);
  const storage = fakeStorage();
  const idb = fakeIndexedDB();
  await chatKeeps({ storage, idb, me });
  const page = await signedInPage({ storage, idb });
  page.el("ob-create-item").value = "wood";
  page.el("ob-create-qty").value = "5";
  page.el("ob-create-price").value = "2.5";
  page.el("ob-create-currency").value = "credits";
  await page.call("createSellOrder");
  await settle();
  const post = page.fetches.find((f) => f.url === "/api/trade/orders");
  assert.ok(post, "the order is posted");
  const body = JSON.parse(post.opts.body);
  assert.equal(body.public_key, me.key);
  const n = await noble();
  // api_market.rs trade_order_purpose: the item, its id, the quantity, the price and the currency
  // (2026-11-21: every field the order carries), signed as a request for this server (hum/request/v2,
  // the audience, that purpose, the time); the signature is hex.
  const words = "hum/request/v2\n" + HOST + "\ntrade_order\nwood\n\n5\n2.5\ncredits\n" + body.timestamp;
  assert.ok(n.ml_dsa65.verify(Buffer.from(body.signature, "hex"), new TextEncoder().encode(words), me.pub),
    "a Dilithium3 signature over the relay's words");
});

// Red first, 2026-10-10. Each break made in a fresh copy of web/ (HOS_WEB_DIR), each seen to fail
// in the test named, at the assertion quoted, then the real tree passing all six:
//  - tradeIdentifyPreimage signing "hum/identify/v1\n" + key + "\n" + nonce (nonce and key
//    swapped): "the page answers the challenge..." failed at "the relay's check passes".
//  - tradeSignedIn() without `tradeWsBound` (signed in as soon as the socket opens): the same test
//    failed at "the form does not open" (before peer_list).
//  - the close handler without `if (tradeWsRefusal) return;`: "a refusal closes the socket..."
//    failed at "and says why" (the retry's "Lost the connection" line replaced the reason).
//  - ensureTradeWs falling back to a made-up 'viewer_' key when there is no identity: "with no
//    identity in this browser..." failed at "the help line" (a socket opened instead).
//  - sendTradeRequest without `if (pass) frame.friend_cert = pass;`: "a trade request to a
//    friend..." failed at "the request carries the pass Ann gave me, as Chat keeps it".
//  - pq-relay-auth.js getPqDmStoreKey with the info "hum/dm-store-web/v2" (a derivation drifted
//    from Chat's crypto.js): the same test, at the same assertion (the store would not open).
//  - handleTradeMessage without its reach_refused branch: the same test, at "the refusal is said
//    in the chat's words".
//  - trade-app.js opening the store without `{ readOnly: true }`: the same test, at "the page
//    opened the store read-only".
//  - chat-dm-store.js _persistMeta without its readOnly guard: the same test failed, on the
//    page's key being decrypt-only ("The requested operation is not valid for the provided key"),
//    the second guard. With both taken away (the key also allowed to encrypt), at "a write
//    through the page's read-only store is refused".

// ── The merged Market (2026-11-27): the band, the history, an offer on a listing ──────────────

// A trade record as the relay sends it (TradeDataPayload).
function tradeRecord(id, from, to, status, extra) {
  return Object.assign({
    id, initiator_key: from, recipient_key: to, status,
    initiator_items: [], recipient_items: [], initiator_confirmed: false, recipient_confirmed: false,
    created_at: 1, message: "",
  }, extra || {});
}

test("the band shows the trades in progress, a finished one drops into the history, and a request to you is answered from its card", async () => {
  const me = await person(9);
  const ann = await person(1);
  const storage = fakeStorage();
  const idb = fakeIndexedDB();
  await chatKeeps({ storage, idb, me });
  const page = await signedInPage({ storage, idb });
  const ws = page.ws;
  const asked = tradeRecord("t-asked", ann.key, me.key, "pending", { message: "Your axe for my seeds?" });
  const making = tradeRecord("t-making", me.key, ann.key, "active", { initiator_items: [{ item_type: "goods", name: "Wheat", quantity: 20, description: "" }] });
  const done = tradeRecord("t-done", me.key, ann.key, "completed");
  ws.receive({ type: "system", message: "__trade_list__:" + JSON.stringify({ trades: [asked, making, done] }) });
  await settle();

  const cards = page.el("mt-list").children;
  assert.equal(cards.length, 2, "the two trades in progress are cards in the band; the finished one is not");
  const words = cards.map((c) => c.textContent);
  assert.ok(words[0].includes("Asks to trade with you") && words[0].includes("\"Your axe for my seeds?\""), "the request to me, in words from my side, with its note");
  assert.ok(words[1].includes("Making offers") && words[1].includes("You give 1, you get 0"), "the trade under way, with what each side offers");
  assert.equal(page.el("mt-count").textContent, "2", "the count beside the heading");
  assert.equal(page.el("mt-history-summary").textContent, "Your trade history (1)", "the finished trade is counted in the history");
  const hist = page.el("mt-history-list").children;
  assert.equal(hist.length, 1);
  assert.ok(hist[0].textContent.includes("Done"), "and listed there");

  // Accept, right on the request's card.
  const accept = buttonSaying(cards[0], "Accept");
  assert.ok(accept, "a request to me has Accept on its card");
  assert.ok(!buttonSaying(cards[1], "Accept"), "a trade I am already in does not");
  const before = ws.sent.length;
  accept.click();
  assert.deepEqual(ws.sent.slice(before), [{ type: "trade_response", trade_id: "t-asked", accepted: true }]);

  // Open shows the trade box with both offers.
  buttonSaying(cards[1], "Open").click();
  assert.equal(page.el("trade-detail-modal").style.display, "", "the trade box opens");
  const box = page.el("trade-detail-content").textContent;
  assert.ok(box.includes("Your offer") && box.includes("Wheat x20") && box.includes("Their offer"), "with what each side offers");
  // Offers are made and confirmed in the game, where the backpack is (2026-12-23): here there is nothing to type a
  // line into and no Confirm, and it says where to go.
  assert.ok(/in the game/.test(box) && buttonSaying(page.el("trade-detail-content"), "Cancel trade"), "it says where, and can be cancelled");
  assert.ok(!buttonSaying(page.el("trade-detail-content"), "Confirm trade") && !buttonSaying(page.el("trade-detail-content"), "Add"), "nothing to confirm or add here");
});

test("the list says where it stands: an empty one stays empty when the socket's state changes after it, and a late one offers Try again (GitHub #54)", async () => {
  const me = await person(9);
  const storage = fakeStorage();
  const idb = fakeIndexedDB();
  await chatKeeps({ storage, idb, me });
  const list = (page) => page.el("mt-list").textContent;

  // Someone with no trades: Loading, then None, and None stays when the server's settings answer.
  const page = await signedInPage({ storage, idb });
  assert.equal(list(page), "Loading your trades...", "asked for, not come yet");
  page.ws.receive({ type: "system", message: "__trade_list__:" + JSON.stringify({ type: "trade_list", trades: [] }) });
  await settle();
  assert.match(list(page), /^No trades in progress/, "an empty list says so");
  page.ws.receive({ type: "server_settings_state", settings: { name: "Example" } });
  await settle();
  assert.match(list(page), /^No trades in progress/, "and keeps saying so when the socket's state changes after it (it said Loading for good)");

  // A list that does not come: after the wait it says so, with Try again, which asks again.
  const late = await signedInPage({ storage, idb });
  const asks = () => late.ws.sent.filter((m) => m.type === "trade_list_request").length;
  assert.equal(asks(), 1);
  const wait = [...late.timers.values()].find((x) => x.ms === 10000);
  assert.ok(wait, "the page waits a set time for the list");
  await wait.fn();
  await settle();
  assert.match(list(late), /^Your trades did not arrive from the server\./, "late, it says so");
  const again = buttonSaying(late.el("mt-list"), "Try again");
  assert.ok(again, "with Try again");
  again.click();
  await settle();
  assert.equal(asks(), 2, "which asks the server again");
  assert.equal(list(late), "Loading your trades...", "and says it is on its way");
  late.ws.receive({ type: "system", message: "__trade_list__:" + JSON.stringify({ type: "trade_list", trades: [] }) });
  await settle();
  assert.match(list(late), /^No trades in progress/, "then shows the list");
});

test("a request from Trade with someone opens the trade in the trade box when it arrives", async () => {
  const me = await person(9);
  const ann = await person(1);
  const storage = fakeStorage();
  const idb = fakeIndexedDB();
  const annPass = await realPass(ann, me);
  await chatKeeps({ storage, idb, me, passes: { [ann.key]: annPass } });
  const page = await signedInPage({ storage, idb });
  const ws = page.ws;

  const before = ws.sent.length;
  assert.equal(await page.call("mtRequest", ann.key, "Wood for wheat?"), true, "sent on the signed-in socket");
  await settle();
  assert.deepEqual(ws.sent.slice(before), [{ type: "trade_request", target_key: ann.key, message: "Wood for wheat?", friend_cert: annPass }],
    "a trade request to her, with the pass she gave me");

  // The relay sends the trade back: it opens by itself.
  ws.receive({ type: "system", message: "__trade_data__:" + JSON.stringify({ trade: tradeRecord("t-ask", me.key, ann.key, "pending", { message: "Wood for wheat?" }) }) });
  await settle();
  assert.equal(page.el("trade-detail-modal").style.display, "", "the new trade opens in the trade box");
  assert.match(page.el("trade-detail-content").textContent, /Waiting for them to accept/);
  assert.equal(page.el("mt-list").children.length, 1, "and is in the band");
});

// Red first, 2026-11-27 (the merged Market). Each break made in the tree, seen to fail at the
// assertion quoted, then put back (each in a copy of web/, HOS_WEB_DIR):
//  - renderTradeBand listing every trade in the band (no mtInProgress filter): "the band shows the
//    trades in progress..." failed at "the two trades in progress are cards in the band".
//  - tradeCard without its Accept and Decline for a request to me: the same test, at "a request to
//    me has Accept on its card".
//  - handleTradeMessage without the open-when-it-arrives branch: "an offer on a listing..." failed
//    at "the new trade opens in the trade box" (since 2026-12-20, when the offer on a listing left
//    with the listings, "a request from Trade with someone..." holds that branch).
//  - market-app.js as it was before the merge (its own unsigned socket, BUG-411): all seven socket
//    tests failed, the first at its wait for a signed sign-in ("timed out waiting for the
//    identify_response": the old page never answered the challenge).

// ── What buying from a sell order really does (2026-11-28) ────────────────────────────────────

// BUYING FROM A SELL ORDER SAYS WHAT HAPPENED: the relay only records the sale (storage/trading.rs
// `fill_trade_order`: the order's count goes down and a history row is written; no items and no
// money move), so the page says the sale is recorded, that nothing changed hands, and how to get
// the items, never "Bought.".
//
// Seen red 2026-11-28 against the page before the change (HEAD's market-trades.js and its words in a
// copy of web/, HOS_WEB_DIR): it failed at "the words say the sale is only recorded", the page
// having said "Bought.".
test("buying from a sell order says the sale is only recorded and nothing changed hands", async () => {
  const me = await person(9);
  const storage = fakeStorage();
  const idb = fakeIndexedDB();
  await chatKeeps({ storage, idb, me });
  const page = await signedInPage({ storage, idb });
  await page.call("fillOrder", 7, 3);
  await settle();
  assert.ok(page.fetches.some((f) => f.url === "/api/trade/orders/7/fill"), "the fill is sent");
  const said = page.notices[0] || "";
  const words = page.call("(k, v) => i18n.t(k, v)", "market.orders.sale_recorded", { n: 3 });
  assert.equal(said, words, "the words say the sale is only recorded");
  assert.match(said, /Nothing has changed hands/, "it says nothing moved");
  assert.match(said, /bought 3 /, "it names how many");
});

// WHAT WAS BOUGHT IS COUNTED UNDER "How many", NOT "Left" (BUG-658): the history's table borrowed the
// open orders' heading, where the count is what is still for sale. Seen red 2026-12-22 on the page as
// it was: [Date, Item, Left, ...].
test("BUG-658: the history of sell orders counts what was bought, not what is left", async () => {
  const me = await person(11);
  const storage = fakeStorage();
  const idb = fakeIndexedDB();
  await chatKeeps({ storage, idb, me });
  const page = await signedInPage({ storage, idb });
  page.call("renderOrderHistory", [{ timestamp: 1, item_type: "Flour", quantity: 3, price_per_unit: 2, total_price: 6, buyer_key: "a" }]);
  const texts = (el) => (el.children && el.children.length ? el.children.flatMap(texts) : [el.textContent]);
  const heads = texts(page.el("ob-history-container")).slice(0, 6);
  assert.deepEqual(heads.slice(0, 3), ["Date", "Item", "How many"], "the headings over the first three columns");
});

// CANCELLING A SELL ORDER SENDS ITS SIGNATURE IN THE BODY, NEVER THE ADDRESS (BUG-518, 2026-12-11): a
// Dilithium3 key and signature make an address of about 10 KB, which the live site's nginx refused
// with 414 before the relay saw it, so cancelling never worked there.
//
// Seen red 2026-12-11 against HEAD's market-trades.js (the key and signature in the query string):
// it failed at "the address carries no key or signature".
test("cancelling a sell order carries its signature in the body, not the address", async () => {
  const me = await person(10);
  const storage = fakeStorage();
  const idb = fakeIndexedDB();
  await chatKeeps({ storage, idb, me });
  const page = await signedInPage({ storage, idb });
  await page.call("cancelOrder", 7);
  await settle();
  const sent = page.fetches.find((f) => f.url.startsWith("/api/trade/orders/7"));
  assert.ok(sent, "the cancel is sent");
  assert.equal(sent.url, "/api/trade/orders/7", "the address carries no key or signature");
  assert.equal(sent.opts.method, "DELETE", "a DELETE");
  const body = JSON.parse(sent.opts.body || "{}");
  assert.ok(body.key && body.sig && body.timestamp, "the key, signature and time ride in the body");
});
