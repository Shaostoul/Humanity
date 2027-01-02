// Block in the web chat client (step C, 2026-10-09, docs/design/blocking-and-safe-mode.md 10d),
// mirroring the desktop app.
//
// Run: node --test scripts/tests/block-web.test.js   (in `just rig-tests`)
//
// The page scripts run as they do in the browser, in one shared global scope (node:vm), with the
// DOM replaced by a stub that keeps what is written to it, as in reach-web.test.js: the real
// friend-pass.js, reach.js, block.js, crypto.js, chat-dm-store.js (over a stand-in IndexedDB),
// app.js, chat-messages.js, chat-dms.js, chat-social.js, chat-groups-p2p.js, chat-ui.js,
// chat-voice-rooms.js, chat-voice-calls.js, chat-privacy.js and chat-p2p.js, in index.html's order.
// Only the Dilithium and Kyber primitives are stand-ins: "signing" returns the signed words and
// "checking" compares them; "sealing" base64s the plaintext and names the key it was sealed to, so a
// test can read exactly what would travel inside the ciphertext. The real primitives are covered by
// scripts/pq-kat.mjs and the relay's tests. HOS_WEB_DIR points the test at another copy of web/
// (used to see each test red).
//
// What it proves (10d's Proof list, the web items, and the rest of 10d's web surface):
//  0. The list itself (/shared/block.js): the example both apps must open, with the real
//     cryptography, and its rules, as src/net/block_list_tests.rs has them for the desktop.
//  1. Block withdraws every pass I gave them (one cert_revoke per serial) and unfollows them here,
//     gives the server the sealed list and nothing else, sends nothing to them, and shows the one line.
//  2. A blocked key's DM is not stored or notified, live, from the mailbox, or over a direct
//     channel; their follow notices and passes are dropped too.
//  3. A blocked key's contact request is dropped, never listed; Block on a listed request
//     (instead of Ignore) blocks them and takes it off the list.
//  4. A blocked key's channel post is not drawn or notified, one already drawn is hidden (and shown
//     again on Unblock); their typing, reactions, thread replies and group messages are not shown,
//     nor their words quoted in someone else's reply; the member list marks them.
//  5. A ring from a blocked key sends nothing back (not even the busy reject), opens nothing and
//     notifies nothing; their direct-connection offer is not answered, even as a contact.
//  6. A block made on one device of mine holds on the others (BUG-437): on one signed in now, with
//     its date and name, taking back what that one gave; and on one that signs in later, before it
//     reads any mail; and so does an Unblock. An old copy from a server undoes nothing. A device that
//     was off for both still takes back what it gave before; what is given after an Unblock counts; a
//     list that cannot be read is said, never taken for an empty one.
//  7. Unblock takes them off the list and tells the server, and does not follow them again or
//     give them a pass.
//  8. Settings > Safety > Blocked people lists each by the name they went by (or short key) with
//     the date and Unblock; /block <name> and /unblock <name>; Block beside Report in the message
//     and member list menu and in the DM header; a Block made while offline is sent on reconnect.
//  9. Web's old list of names is gone.
//
// Red first, 2026-10-09: each mutation made in a copy of web/, this test run against it with
// HOS_WEB_DIR, and seen failing with the assertion named:
//  1: blockLocally without `withdrawPassesTo(key)`: "every pass I gave them is withdrawn".
//  2: the blockScreenDm call taken out of app.js's dm_new: "not stored"; out of dm_batch: "from the
//     mailbox: not stored"; out of chat-p2p.js onDCMessage: "over a direct channel: not stored".
//  3: receiveContactRequest's isBlocked line taken out: "and the Requests list itself refuses them".
//  4: addChatMessage's isBlockedKey line taken out: "nor their group message"; blockScreenFrame's
//     `chat` case taken out: "or notified (a mention in it too)"; renderReactions counting every
//     reactor: "and their reaction no longer counted"; app.js's typing line and the frame's
//     `typing` case taken out: "nor their typing"; applyBlockToView not hiding drawn posts: "the
//     post already on screen is hidden".
//  5: handleVoiceCallMessage's blocked-ring line and blockScreenFrame's `voice_call` case taken
//     out: "no incoming-call screen"; mayAnswerDirectOffer's isBlockedKey line taken out: "the
//     direct-offer gate refuses them". (Step E, the same day, made that gate answer my own devices
//     only, so the isBlockedKey line went; with the gate answering contacts again, the same
//     assertion fails.)
//  8: the Blocked people rows without data-unblock: "each row has the date and Unblock".
//  9: a localStorage.getItem('humanity_blocks') put back in chat-profile.js: "no name-based block
//     list or its localStorage key remains in web/".

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const { showHandlers } = require("./handlers-web.js"); // a token shown as its handler text (BUG-331)

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, "..", "..", "web");
const ROOT = path.join(__dirname, "..", "..");
const block = require(path.join(WEB, "shared", "block.js"));
const reach = require(path.join(WEB, "shared", "reach.js"));
const fp = require(path.join(WEB, "shared", "friend-pass.js"));
const { chatPage } = require("../lib/chat-pq-page.js");
const { MEMBER_SCRIPTS, membersTold } = require("./members-web.js");

function anything() {
  const fn = function () {};
  return new Proxy(fn, {
    get(_t, prop) {
      if (prop === Symbol.toPrimitive) return () => "";
      if (prop === Symbol.iterator) return function* () {};
      if (prop === "then") return undefined;
      if (prop === "firstChild") return null; // nothing inside: i18n.fill empties an element first
      if (prop === "length") return 0;
      return anything();
    },
    set: () => true,
    has: () => true,
    apply: () => anything(),
    construct: () => anything(),
  });
}

// An element that keeps what is written to it (text, children, handlers, style) and absorbs the
// rest. Until its HTML is written, its innerHTML is its text escaped, as a browser's is (app.js
// esc() relies on that).
const escapeText = (s) => String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
function fakeElement(tag) {
  const own = { tag, children: [], style: {}, dataset: {}, className: "", textContent: "", value: "", disabled: false };
  own.appendChild = (c) => { own.children.push(c); return c; };
  return new Proxy(own, {
    get(t, prop) {
      if (prop === "then") return undefined;
      if (prop === "firstChild") return null; // nothing inside: i18n.fill empties an element first
      if (prop === "innerHTML") return "innerHTML" in t ? t.innerHTML : escapeText(t.textContent);
      if (prop in t) return t[prop];
      return anything();
    },
    set(t, prop, v) { t[prop] = v; return true; },
  });
}

// The document: one kept element per id, the drawn messages for `.message[data-from]`, one kept
// element per reactions row, and `hidden` as the test sets it.
function fakeDocument(state) {
  const byId = new Map();
  const bySelector = new Map();
  const kept = (map, k) => { if (!map.has(k)) map.set(k, fakeElement(k)); return map.get(k); };
  return new Proxy({}, {
    get(_t, prop) {
      if (prop === "createElement") return fakeElement;
      if (prop === "getElementById") return (id) => kept(byId, id);
      if (prop === "querySelector") return (sel) => (String(sel).startsWith(".reactions[") ? kept(bySelector, sel) : anything());
      if (prop === "querySelectorAll") return (sel) => (sel === ".message[data-from]" ? state.appended.filter((el) => el && el.dataset && el.dataset.from) : []);
      if (prop === "hidden") return state.hidden;
      return anything();
    },
    set: () => true,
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

// Just enough IndexedDB for chat-dm-store.js: requests answer on the next turn.
function fakeIndexedDB() {
  const stores = { msgs: new Map(), meta: new Map() };
  const req = (result) => {
    const r = { result: undefined, onsuccess: null, onerror: null };
    setImmediate(() => { r.result = result; if (r.onsuccess) r.onsuccess(); });
    return r;
  };
  const objectStore = (name) => ({
    get: (k) => req(stores[name].get(k)),
    put: (v) => { stores[name].set(v.k ?? v.scope, v); return req(undefined); },
    delete: (k) => { stores[name].delete(k); return req(undefined); },
    index: () => ({ getAll: (scope) => req([...stores[name].values()].filter((v) => v.scope === scope)) }),
  });
  const db = { objectStoreNames: { contains: () => true }, transaction: (name) => ({ objectStore: () => objectStore(name) }) };
  return { open: () => req(db) };
}

function fakeSocket() {
  return { readyState: 1, sent: [], send(s) { this.sent.push(JSON.parse(s)); }, close() {} };
}

// Just enough of a peer connection to be answered (as in p2p-direct-offers.test.js).
function FakePeerConnection() {
  this.setRemoteDescription = async () => {};
  this.setLocalDescription = async () => {};
  this.createAnswer = async () => ({ type: "answer", sdp: "v=0 test-answer" });
  this.createOffer = async () => ({ type: "offer", sdp: "v=0 test-offer" });
  this.createDataChannel = () => ({ readyState: "connecting", send() {} });
  this.addTrack = () => {};
  this.addIceCandidate = async () => {};
  this.close = () => {};
}

const ME = "a1".repeat(32);
const ANN = "b2".repeat(32);
const BEN = "c3".repeat(32);
const CY = "d4".repeat(32);
const STRANGER = "e5".repeat(32);
const SERVER = "did:hum:4dQe1bVHyiHm1Vh8rWbx2F";
// The address the page opened (pq.js `pqAudience`, stubbed here): what every pass names since v3
// (2026-11-21), never the did:hum the server claims.
const AUD = "chat.example";
const CTL_FOLLOW = "[[hum:follow]]";
const CTL_FRIEND_CERT = "[[hum:friend-cert]]";
const MY_KYBER = "my-kyber";
const kyberOf = (k) => "kyber-" + k.slice(0, 4);
const MAY = "give,invite,message,voice_message";

// The page's real asynchronous work is WebCrypto (the store hashes and encrypts every record) and
// the stand-in IndexedDB; the rest settles in microtasks. Counting the WebCrypto calls in flight lets
// settle() wait until the page is idle rather than for a fixed number of turns, which a loaded
// machine outruns (reach-web.test.js's fixed 12 turns fail there now and then).
let cryptoInFlight = 0;
const countedSubtle = new Proxy(globalThis.crypto.subtle, {
  get(t, prop) {
    const v = t[prop];
    if (typeof v !== "function") return v;
    return (...args) => {
      cryptoInFlight++;
      return Promise.resolve(v.apply(t, args)).finally(() => { cryptoInFlight--; });
    };
  },
});
const countedCrypto = {
  subtle: countedSubtle,
  getRandomValues: (a) => globalThis.crypto.getRandomValues(a),
  randomUUID: () => globalThis.crypto.randomUUID(),
};

// settle() ends by TIME, never by a count of turns (2026-11-15, as choice-web.test.js explains):
// a few thousand idle turns are a few tens of milliseconds, less than one WebCrypto call can take
// on a busy machine, and the old count returned with the call still in flight.
async function settle() {
  const until = Date.now() + 30000;
  let idle = 0;
  while (idle < 12) {
    if (Date.now() > until) throw new Error(`the page was still busy after 30 s (${cryptoInFlight} WebCrypto calls in flight)`);
    await new Promise((r) => setImmediate(r));
    idle = cryptoInFlight === 0 ? idle + 1 : 0;
  }
}

const LIST_KEY = globalThis.crypto.subtle.importKey("raw", new Uint8Array(32).fill(5), { name: "AES-GCM" }, false, ["encrypt", "decrypt"]);

// The server's part (src/relay/handlers/block_lists.rs): one sealed list, kept when it is put after
// the version held, and told to each of my devices then and as it signs in.
function listServer() {
  const server = { data: null, version: 0 };
  server.frame = () => ({ type: "block_list", data: server.data, version: server.version });
  /** `page` signs in, or what it has put is taken. Its puts leave its sent frames. Says how many. */
  server.take = async (page, told = [page]) => {
    let puts = 0;
    for (let at; puts < 9 && (at = page.sock.sent.findIndex((m) => m.type === "block_list_put")) >= 0;) {
      const [put] = page.sock.sent.splice(at, 1);
      puts++;
      if (put.after === server.version) { server.data = put.data; server.version++; }
      for (const p of told) await p.handle(server.frame());
    }
    return puts;
  };
  server.signIn = async (page) => { await page.handle(server.frame()); return server.take(page); };
  return server;
}

const b64 = (s) => Buffer.from(s, "utf8").toString("base64");
const unb64 = (s) => Buffer.from(s, "base64").toString("utf8");

async function loadChat() {
  const state = { appended: [], hidden: false };
  const notified = [];
  const swNotes = [];
  const chimes = [];
  // chat-ui.js registers the service worker at load and chains on the promise.
  const serviceWorker = { register: () => Promise.resolve({ scope: "/" }), ready: new Promise(() => {}), controller: null, addEventListener() {} };
  const ctx = {
    console: { log() {}, warn() {}, error() {}, info() {}, debug() {} },
    document: fakeDocument(state),
    navigator: new Proxy({}, { get: (_t, p) => (p === "serviceWorker" ? serviceWorker : anything()), has: () => true }),
    location: { hash: "", host: "localhost", protocol: "https:", pathname: "/chat", search: "", reload() {} },
    localStorage: fakeStorage(),
    sessionStorage: fakeStorage(),
    indexedDB: fakeIndexedDB(),
    // No network. The federated server list answers (empty): chat-ui.js renderServerList asks
    // again each time that fetch fails, which a fetch failing at once turns into an endless loop.
    fetch: (url) => (String(url).startsWith("/api/federation/servers")
      ? Promise.resolve({ ok: true, json: async () => [] })
      : Promise.reject(new Error("no network in tests"))),
    setTimeout: () => 0,
    clearTimeout: () => {},
    setInterval: () => 0,
    clearInterval: () => {},
    WebSocket: Object.assign(function () { return fakeSocket(); }, { OPEN: 1, CONNECTING: 0, CLOSED: 3 }),
    RTCPeerConnection: FakePeerConnection,
    RTCSessionDescription: function (d) { return d; },
    RTCIceCandidate: function (c) { return c; },
    Audio: function () { return anything(); },
    addEventListener: () => {},
    removeEventListener: () => {},
    matchMedia: () => anything(),
    requestAnimationFrame: () => 0,
    Notification: anything(),
    innerWidth: 1280,
    innerHeight: 800,
    crypto: countedCrypto,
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
  // In index.html's order.
  run("shared/i18n-en.js");
  run("shared/i18n.js");
  run("shared/safe-markup.js"); // as the pages load it in their <head> (hosArg, hosNum, hosOn; 2026-11-20)
  run("shared/i18n-en.js"); // the words, which app.js and the chat's scripts ask for as they load
  run("shared/i18n.js");
  run("shared/events.js");
  run("shared/roles.js"); // who counts as an admin, as web/chat/index.html loads it before app.js (BUG-332)
  run("shared/friend-pass.js");
  run("shared/reach.js");
  run("shared/blake3.js");
  run("shared/block.js");
  run("shared/key-card.js");
  run("shared/strict-json.js");
  run("shared/key-store.js");
  run("chat/crypto.js");
  run("chat/chat-dm-store.js");
  run("chat/chat-key-cards.js");
  run("chat/view/timestampPill.js");
  run("chat/view/messageRow.js");
  run("shared/chat-access.js"); // who can read and post (2026-11-02), as web/chat/index.html loads it before app.js
  run("shared/room-headings.js");
  run("shared/chat-commands.js"); // what a typed command is (2026-12-21), as web/chat/index.html loads it before app.js
  run("shared/message-links.js"); // what in a message is a link (2026-12-22), before app.js the same way
  run("shared/names.js"); // the name rules (2026-12-22), the same way
  for (const rel of MEMBER_SCRIPTS) run(rel); // who is on the server (2026-12-24), before app.js the same way
  run("shared/keys-once.js");
  run("chat/app.js");
  run("chat/chat-my-name.js"); // who I am here, and what a command does
  vm.runInContext(fs.readFileSync(path.join(__dirname, "key-pins-shim.js"), "utf8"), ctx, { filename: "key-pins-shim.js" }); // stand-in keys pinned as checked cards (key cards, 2026-10-22)
  run("chat/chat-messages.js");
  run("chat/chat-dms.js");
  run("chat/chat-social.js");
  run("chat/chat-groups-p2p.js");
  run("chat/chat-ui.js");
  run("chat/chat-voice-sound.js");
  run("chat/chat-voice-rooms.js");
  run("chat/chat-voice-calls.js");
  run("chat/chat-privacy.js");
  run("chat/chat-p2p.js");
  // Page pieces from scripts this test does not load (icons.js, hold-confirm.js).
  for (const name of ["hosIcon", "holdToConfirm", "holdConfirm", "updateStats"]) {
    if (typeof ctx[name] !== "function") ctx[name] = () => "";
  }
  // Record what is drawn into the message area, notified, chimed, and pushed to the system tray.
  ctx.appendMessage = (el) => { state.appended.push(el); };
  ctx.notifyNewMessage = (...args) => { notified.push(args); };
  ctx.playNotificationChime = () => { chimes.push(1); };
  ctx.sendSWNotification = (...args) => { swNotes.push(args); };
  // The stand-in primitives (see the top of this file).
  const key = await globalThis.crypto.subtle.generateKey({ name: "AES-GCM", length: 256 }, false, ["encrypt", "decrypt"]);
  ctx.getDmStoreKey = async () => key;
  // One recovery phrase for every device of a test, as they are all mine.
  ctx.identitySeed = async () => new Uint8Array(32);
  ctx.pqBlockListKey = async () => LIST_KEY;
  ctx.pqAudience = () => AUD;
  ctx.pqSignMessage = async (_secret, bytes) => new Uint8Array(bytes);
  ctx.pqVerifyMessage = async (_pk, bytes, sig) => Buffer.from(bytes).equals(Buffer.from(sig));
  ctx.pqDmSeal = async (pub, plaintext) => ({ ek_ct_b64: b64(pub), nonce_b64: "AAAA", ct_b64: b64(plaintext) });
  ctx.pqDmOpen = async (_secret, ek, _nonce, ct) => (unb64(ek) === MY_KYBER ? unb64(ct) : null);
  const sock = fakeSocket();
  vm.runInContext(`(s, me) => {
    ws = s; myKey = me; myName = 'Me_1'; activeChannel = 'global';
    myDilithiumPublicHex = me; myDilithiumSecret = new Uint8Array(4);
    myKyberPublicBase64 = '${MY_KYBER}'; myKyberSecret = new Uint8Array(4);
  }`, ctx)(sock, ME);
  const handle = async (msg) => { await vm.runInContext("handleMessage", ctx)(msg); await settle(); };
  // The relay's challenge names the server; the member list carries names and DM keys.
  await handle({ type: "identify_challenge", nonce: "ab", server_did: SERVER });
  const store = vm.runInContext("hosDmStore", ctx);
  assert.ok(await store.init(ME, "localhost"), "the store loads");
  store.setPassServer(SERVER);
  const users = [[ME, "Me_1"], [ANN, "Ann"], [BEN, "Ben"], [CY, "Cy"]].map(([k, name]) => ({ public_key: k, name, role: "", kyber_public: kyberOf(k), online: true }));
  await handle(membersTold(ctx, users));
  await settle();
  sock.sent.length = 0;
  state.appended.length = 0;
  const fn = (name) => vm.runInContext(name, ctx);
  const el = (id) => ctx.document.getElementById(id);
  return { ctx, sock, store, state, appended: state.appended, notified, swNotes, chimes, handle, fn, el };
}

// Everything readable in a recorded element and its children.
function textOf(e) {
  if (!e) return "";
  const own = [e.textContent, typeof e.innerHTML === "string" ? e.innerHTML : ""].filter((s) => typeof s === "string").join(" ");
  return [own, ...(e.children || []).map(textOf)].join(" ");
}
const shown = (appended) => appended.map(textOf).join("\n");

// What a sealed dm_put carries (the stand-in seal is base64 of the plaintext).
function opened(put) {
  const env = JSON.parse(put.content);
  return { sealedTo: unb64(env.ek_ct_b64), inner: JSON.parse(unb64(env.ct_b64)) };
}

// A DM from `from` to `to` (signed with the stand-in signer), sealed to my DM key: what my mailbox
// holds for a message to me, or for a self-copy of one I sent.
function envelope(from, to, text, ts = 1760000000000, extra = {}) {
  const sig = b64(`hum/dm/v2\n${from}\n${to}\n${ts}\n${text}`);
  const inner = JSON.stringify({ v: 2, from, to, ts, text, sig, ...extra });
  return JSON.stringify({ v: 2, ek_ct_b64: b64(MY_KYBER), nonce_b64: "AAAA", ct_b64: b64(inner) });
}
const dmEnvelope = (from, text, ts) => envelope(from, ME, text, ts);
// A pass `issuer` gave `grantee` on this server (the stand-in signature is the signed words).
function passFrom(issuer, grantee = ME, serial = "0123456789abcdef0123456789abcdef", may = MAY) {
  return fp.friendPassJson(AUD, serial, may, b64(fp.friendPassPreimage(AUD, issuer, grantee, serial, may)));
}
const chat = (from, from_name, content, timestamp) => ({ type: "chat", from, from_name, content, timestamp, channel: "global" });
const drawnFrom = (appended, key) => appended.filter((e) => e && e.dataset && e.dataset.from === key);

// THE DESKTOP'S LISTS OPEN HERE, AND THESE THERE, as src/net/block_list_tests.rs
// (`the_shared_example_opens`) holds the desktop to: with the page's own key code and the real
// cryptography. A list that did not open would let a blocked person back in.
test("the example list both apps must open", async () => {
  const example = JSON.parse(fs.readFileSync(path.join(__dirname, "fixtures", "block-list-v2.json"), "utf8"));
  const page = await chatPage(parseInt(example.seed_hex.slice(0, 2), 16));
  const key = await page.fn("pqBlockListKey")(Buffer.from(example.seed_hex, "hex"));
  const list = block.HosBlockList;
  const marks = await list.open(key, example.sealed);
  assert.equal(Object.keys(marks).length, example.people.length, "it opens");
  for (const p of example.people) {
    assert.equal(list.idOf(p.key), p.id, p.about);
    assert.equal(list.blockedAt(marks, p.key.toUpperCase()), p.blocked_at, p.about);
  }
  const blocked = example.people.filter((p) => p.blocked_at).sort((a, b) => b.blocked_at - a.blocked_at);
  assert.deepEqual(list.people(marks), blocked.map((p) => ({ id: p.id, name: p.name, ts: p.blocked_at })));
  assert.deepEqual(await list.open(key, await list.seal(key, list.owed(marks, {}))), marks, "and what this page seals opens the same");
  assert.equal(await list.open(await LIST_KEY, example.sealed), null, "under another recovery phrase it does not open");
  for (const junk of [7, "", "AAAA", "not base64!", undefined]) assert.equal(await list.open(key, junk), null);
  assert.deepEqual(await list.open(key, null), {}, "a server that holds none says so");
});

// The desktop's a_slow_clock_cannot_lose_a_change_and_a_tie_is_a_block and
// a_long_list_fits_and_settles, for the website's copy of the rules.
test("the rules of the list: the first date, a slow clock, a tie, the size", () => {
  const { set, join, owed, read, idOf, blockedAt, blockedSince, afterBlock } = block.HosBlockList;
  const [ann, ben] = [idOf(ANN), idOf(BEN)];
  const mine = {};
  assert.ok(set(mine, ann, true, "Ann \"the\n\\Red\"", 5000));
  assert.deepEqual(mine[ann], [5000, 0, "Ann theRed"]);
  assert.equal(set(mine, ann, true, "Ann", 6000), false, "blocked already: the first date stands");
  assert.equal(set(mine, ben, false, "", 1), false, "not blocked");
  assert.ok(set(mine, ann, false, "", 40));
  assert.deepEqual(mine[ann], [5000, 5001, ""], "dated after the block, whatever the clock says");
  assert.ok(join(mine, { [ann]: [5000, 9000, ""] }) && !blockedSince(mine, ANN, 5002), "a second Unblock, made later on a device that was off, voids nothing given since the first");
  assert.ok(blockedSince(mine, ANN, 60) && !blockedSince(mine, ANN, afterBlock(mine, ANN, 60)), "what is given now is dated after a block by a clock that runs ahead");
  assert.deepEqual([afterBlock(mine, ANN, 9000), afterBlock(mine, BEN, 60)], [9000, 60], "now, when nothing is in the way");
  mine[ann] = [5000, 5001, ""];
  assert.ok(join(mine, { [ann]: [5001, 0, "Ann"] }) && !join(mine, { [ann]: [5000, 5001, ""] }), "in a tie the block holds");
  assert.deepEqual(mine[ann], [5001, 5001, "Ann"]);
  assert.equal(blockedAt(mine, ANN), 5001);
  assert.equal(blockedAt(mine, ANN.slice(0, 8) + "00".repeat(28)), null, "a key that only starts the same is somebody else");
  set(mine, ben, true, "é".repeat(40), 1);
  assert.equal(mine[ben][2], "é".repeat(16), "a long name is cut between letters");

  assert.equal(owed(mine, {}).length, 1024 - Buffer.byteLength(mine[ben][2]) + mine[ben][2].length, "1,024 bytes, however few people");
  assert.equal(owed(mine, mine), null, "nothing is owed a server that holds as much");
  assert.equal(owed(mine, { ...mine, [ben]: [1, 0, "Benny"] }), null, "nor for a name alone");
  for (let n = 0; n < 900; n++) set(mine, n.toString(16).padStart(40, "0"), true, "W".repeat(40), 1766600000000 + n);
  const text = owed(mine, {});
  assert.equal(text.length, 65536, "a long list is padded to a power of two, and fits");
  assert.equal(Object.keys(read(text)).length, 600);
  assert.ok(read(text)[(899).toString(16).padStart(40, "0")] && !read(text)[ann], "the people changed last");
  assert.deepEqual(read(JSON.stringify({ x: [1, 0, ""], [ann]: [1, 0, ""], [ben]: ["soon", 0, ""], [idOf(CY)]: [1, true, ""] })), { [ann]: [1, 0, ""] }, "a mark that is none is skipped alone");
  for (const text of ["[]", "7", "null", "{"]) assert.equal(read(text), null, "no list: " + text);
});

// Somebody the desktop app met in a server's world: a mark by their key and one by the server's code for them, of one date and one
// name (src/net/block_list.rs `same`, whose test this follows).
// RED 2026-12-25 with each of: listed twice; Unblock lifts one mark; Unblock lifts everybody's of that name.
test("somebody known by a key and by a server's code is one person", () => {
  const { set, unblock, people, idOf, blockedAt } = block.HosBlockList;
  const code = "0c".repeat(16);
  const marks = {};
  for (const [key, name, at] of [[ANN, "Ann", 5000], [code, "Ann", 5000], [BEN, "Ann", 4000], [CY, "", 4000], [STRANGER, "", 4000]]) set(marks, idOf(key), true, name, at);
  assert.deepEqual(people(marks).map((p) => [p.name, p.ts]), [["Ann", 5000], ["Ann", 4000], ["", 4000], ["", 4000]]);
  assert.ok(unblock(marks, people(marks)[0].id, 6000));
  assert.deepEqual([ANN, code, BEN, CY].map((key) => blockedAt(marks, key)), [null, null, 4000, 4000]);
  assert.ok(unblock(marks, idOf(CY), 6000) && blockedAt(marks, STRANGER) === 4000, "two of whom no name is known are two");
  assert.equal(unblock(marks, idOf(CY), 7000), false, "not blocked");
});

test("Block withdraws the passes, unfollows, and tells only my own devices", async () => {
  const { ctx, sock, store, appended, handle, fn } = await loadChat();
  const S1 = "11".repeat(16);
  const S2 = "22".repeat(16);
  store.recordPassSent(ANN, S1, MAY);
  store.recordPassSent(ANN, S2, "call," + MAY);
  store.setFollowing(ANN, true);
  store.setFollower(ANN, true);
  vm.runInContext("(k) => { myFollowing.add(k); myFollowers.add(k); }", ctx)(ANN);
  const server = listServer();
  await server.signIn({ sock, handle });
  assert.deepEqual(sock.sent, [], "with nobody blocked, nothing to give");
  const before = Date.now();

  assert.equal(await fn("blockKey")(ANN), true);
  assert.ok(store.isBlocked(ANN), "on the list");
  const [entry] = store.blockedList();
  assert.deepEqual([entry.id, entry.name], [block.HosBlockList.idOf(ANN), "Ann"], "by key, with the name she went by");
  assert.ok(entry.ts >= before && entry.ts <= Date.now(), "with the date");

  const revoked = sock.sent.filter((m) => m.type === "cert_revoke").map((m) => m.serial).sort();
  assert.deepEqual(revoked, [S1, S2], "every pass I gave them is withdrawn");
  assert.equal(store.certSentTo(ANN), false);
  assert.equal(store.following.has(ANN), false, "unfollowed");
  assert.equal(vm.runInContext("(k) => myFollowing.has(k)", ctx)(ANN), false);

  assert.ok(!sock.sent.some((m) => m.to === ANN), "nothing is sent to them");
  const [put] = sock.sent.filter((m) => m.type === "block_list_put");
  assert.deepEqual([put.after, Object.keys(put).sort()], [0, ["after", "data", "type"]]);
  assert.equal(put.data.length, Math.ceil((12 + 1024 + 16) / 3) * 4, "sealed, its size saying nothing");
  assert.equal(sock.sent.length, 3, "two withdrawals and the list, nothing else");
  assert.ok(shown(appended).includes(block.BLOCKED_LINE), "the one line");
  assert.equal(block.BLOCKED_LINE, "Blocked. You will not see anything from them. They are not told.");

  await server.take({ sock, handle });
  assert.equal(server.version, 1, "the server keeps it");
  // Again: nothing more is sent. Myself, or something that is not a key: refused.
  sock.sent.length = 0;
  assert.equal(await fn("blockKey")(ANN), true);
  assert.equal(await fn("blockKey")(ME), false);
  assert.equal(await fn("blockKey")("Ann"), false);
  assert.equal(sock.sent.length, 0);
  assert.ok(shown(appended).includes("You can't block yourself."));
  // And no pass is ever minted for them again, even as a mutual follow.
  store.setFollowing(ANN, true);
  assert.deepEqual(store.friendsWithoutPass(), [], "the pass sweep skips them");
});

test("a blocked key's DM is not stored or notified", async () => {
  const { ctx, sock, store, appended, notified, handle, fn } = await loadChat();
  // "Anyone" may message me, so the only thing that stops Ben is the block.
  await handle({ type: "reach_settings", settings: { message: "anyone", call: "chosen", give: "friends" } });
  await fn("blockKey")(BEN);
  sock.sent.length = 0;
  appended.length = 0;

  store.setHighWater(40); // read to here, so 41 is the next number (BUG-466: one past it fetches again)
  await handle({ type: "dm_new", id: 41, content: dmEnvelope(BEN, "live words from Ben") });
  assert.deepEqual(store.conversation(BEN), [], "not stored");
  assert.equal(store.highWater, 41, "but taken from the mailbox, so it is not fetched again");
  await handle({ type: "dm_new", id: 42, content: dmEnvelope(BEN, CTL_FOLLOW, 5) });
  assert.equal(store.followers.has(BEN), false, "their follow notice is dropped");
  await handle({ type: "dm_new", id: 43, content: envelope(BEN, ME, CTL_FRIEND_CERT, 6, { cert: passFrom(BEN) }) });
  assert.equal(store.certFor(BEN), null, "and so is their pass");
  // The page's own mailbox page: it carries the ref of the page's own fetch (10o O1).
  await handle({ type: "dm_batch", ref: fn("sendDmFetch")(store.highWater), messages: [
    { id: 44, content: dmEnvelope(BEN, "mailbox words from Ben", 7) },
    { id: 45, content: dmEnvelope(CY, "hello from Cy", 8) },
  ], done: true });
  assert.deepEqual(store.conversation(BEN), [], "from the mailbox: not stored");
  assert.equal(store.conversation(CY).length, 1, "while Cy's is");
  await fn("onDCMessage")({ data: JSON.stringify({ type: "p2p_dm", env: dmEnvelope(BEN, "direct words from Ben", 9) }) }, BEN);
  await settle();
  assert.deepEqual(store.conversation(BEN), [], "over a direct channel: not stored");

  const everything = [shown(appended), JSON.stringify(notified)].join("\n");
  assert.ok(!/from Ben|is now following/.test(everything), "and nothing of it is shown or notified");
  assert.ok(notified.every((args) => !String(args[0]).includes("Ben")), "no notification names them");
  assert.deepEqual(sock.sent.filter((m) => m.to === BEN), [], "nothing goes back to them");
  assert.equal(ctx.peerData[BEN].display_name, "Ben");
});

// A household permit (ship homes 5b) only ever comes through the mailbox, where chat-social.js
// swallows it; one coming over a direct channel is dropped unread too, from a friend as from
// anyone (lane 1D's finding, 2026-10-12). Seen red 2026-10-12 with the chat-p2p.js line taken out:
// "over a direct channel: not stored" failed.
test("a household permit note over a direct channel is dropped unread", async () => {
  const { store, appended, notified, handle, fn } = await loadChat();
  await handle({ type: "reach_settings", settings: { message: "anyone", call: "chosen", give: "friends" } });
  const permit = fn("CTL_PERMIT") + JSON.stringify({ issuer: BEN, server: "did:hum:srv", plot: "p1", grantee: "did:hum:me", serial: "77".repeat(16), expiry: 1, sig: "x" });
  await fn("onDCMessage")({ data: JSON.stringify({ type: "p2p_dm", env: dmEnvelope(BEN, permit, 9) }) }, BEN);
  await settle();
  assert.deepEqual(store.conversation(BEN), [], "over a direct channel: not stored");
  assert.ok(!shown(appended).includes("hum:permit"), "and its text is never shown");
  assert.equal(notified.length, 0, "or notified");
  // The control: a plain DM the same way is stored.
  await fn("onDCMessage")({ data: JSON.stringify({ type: "p2p_dm", env: dmEnvelope(BEN, "direct words from Ben", 10) }) }, BEN);
  await settle();
  assert.equal(store.conversation(BEN).length, 1, "a plain DM over a direct channel is stored");
});

test("a blocked key's contact request is dropped", async () => {
  const { sock, store, notified, handle, fn } = await loadChat();
  await fn("blockKey")(BEN);
  await handle({ type: "dm_new", id: 51, content: dmEnvelope(BEN, reach.contactRequestText("Ben", passFrom(BEN))) });
  await handle({ type: "dm_new", id: 52, content: dmEnvelope(BEN, "a stranger's words under friends-only") });
  assert.deepEqual(store.contactRequestList(), [], "never listed, as a request or as a refused DM");
  assert.equal(notified.length, 0, "never notified");
  assert.equal(fn("receiveContactRequest")({ key: BEN, ts: 1 }), false, "and the Requests list itself refuses them");

  // Block instead of Ignore, on a request already listed.
  await handle({ type: "dm_new", id: 53, content: dmEnvelope(CY, reach.contactRequestText("Cy", passFrom(CY))) });
  assert.deepEqual(store.contactRequestList().map((r) => r.key), [CY]);
  assert.ok(fn("contactRequestsHtml")(store.contactRequestList()).includes(`data-req-block="${CY}"`), "the request offers Block");
  sock.sent.length = 0;
  assert.equal(await fn("blockContactRequest")(CY), true);
  assert.ok(store.isBlocked(CY));
  assert.deepEqual(store.contactRequestList(), [], "and it is gone");
  assert.deepEqual(sock.sent.filter((m) => m.to === CY), [], "they are told nothing");
});

test("a blocked key's channel post is hidden, and so is the rest of what they do in public", async () => {
  const { ctx, store, appended, notified, handle, fn, el } = await loadChat();
  await handle(chat(BEN, "Ben", "first post", 1));
  const first = drawnFrom(appended, BEN);
  assert.equal(first.length, 1, "before: drawn");
  assert.equal(notified.length, 1, "and notified");
  await handle({ type: "reaction", target_from: CY, target_timestamp: 5, emoji: "+1", from: BEN, from_name: "Ben" });
  await handle({ type: "reaction", target_from: CY, target_timestamp: 5, emoji: "+1", from: ANN, from_name: "Ann" });
  const badge = ctx.document.querySelector(`.reactions[data-from="${CY}"][data-ts="5"]`);
  assert.ok(badge.innerHTML.includes('<span class="count">2</span>'), "two reactions before");

  await fn("blockKey")(BEN);
  assert.equal(first[0].style.display, "none", "the post already on screen is hidden");
  assert.ok(badge.innerHTML.includes('<span class="count">1</span>'), "and their reaction no longer counted");
  notified.length = 0;
  // What is drawn from here on (the first post stays in the list, so Unblock can show it again).
  const mark = appended.length;
  const drawnSince = (key) => drawnFrom(appended.slice(mark), key);

  await handle(chat(BEN, "Ben", "second post", 2));
  await handle({ type: "reaction", target_from: CY, target_timestamp: 5, emoji: "heart", from: BEN, from_name: "Ben" });
  await handle({ type: "typing", from: BEN, from_name: "Ben" });
  assert.deepEqual(drawnSince(BEN), [], "a new post is not drawn");
  assert.equal(notified.length, 0, "or notified (a mention in it too)");
  assert.ok(!badge.innerHTML.includes("heart"), "a new reaction is not shown");
  assert.deepEqual(Object.keys(vm.runInContext("typingNames", ctx)), [], "nor their typing");
  // History, group messages (chat-groups-p2p.js draws through the same addChatMessage) and replies.
  fn("addChatMessage")("Ben", "group words", 3, BEN, true, false, null, null);
  assert.deepEqual(drawnSince(BEN), [], "nor their group message");
  fn("addChatMessage")("Cy", "replying", 4, CY, false, false, { from: BEN, from_name: "Ben", content: "the words Ben wrote", timestamp: 1 }, null);
  const reply = drawnSince(CY)[0];
  assert.ok(reply && !textOf(reply).includes("the words Ben wrote") && textOf(reply).includes("Someone you blocked"), "nor their words quoted in Cy's reply");
  vm.runInContext("(k) => { currentThread = { from: k, timestamp: 4, author: 'Cy', body: 'thread' }; }", ctx)(CY);
  fn("renderThreadMessages")([{ from: BEN, from_name: "Ben", content: "Ben in the thread", timestamp: 6 }, { from: ANN, from_name: "Ann", content: "Ann in the thread", timestamp: 7 }]);
  // Each thread message is a row of its own in the panel since 2026-10-18 (chat-messages.js
  // putThreadMessage): read the panel with its rows.
  const thread = textOf(el("thread-panel-messages"));
  assert.ok(!thread.includes("Ben in the thread") && thread.includes("Ann in the thread"), "nor their thread replies");
  // The member list (as chat-voice-rooms.js draws it) marks them, and no one else.
  await handle(membersTold(ctx, [{ public_key: BEN, name: "Ben", role: "", online: true }, { public_key: CY, name: "Cy", role: "", online: true }]));
  const list = el("peer-list").innerHTML;
  const row = (k) => { const at = list.indexOf(`data-pubkey="${k}"`); return at < 0 ? "" : list.slice(at, list.indexOf("</div>", at)); };
  // As the desktop's right_panel.rs marks them since 2026-12-19 (rung 2): the name muted (the row's
  // "blocked" class) and the hover words saying so and how to undo it.
  // The page's words for it (the key itself where no word list is loaded here, as the page's T).
  const blockedTip = vm.runInContext("(typeof window !== 'undefined' && window.i18n) ? window.i18n.t('chat.right_panel.blocked_tip') : 'chat.right_panel.blocked_tip'", ctx);
  // The class stands before the key, so it is read on the whole list.
  const mutedRow = (k) => new RegExp(`class="[^"]*\\bblocked\\b[^"]*" data-username="[^"]*" data-id="[^"]*" data-pubkey="${k}"`).test(list);
  assert.ok(mutedRow(BEN) && row(BEN).includes(blockedTip), "the member list marks them");
  assert.ok(row(CY) && !mutedRow(CY) && !row(CY).includes(blockedTip), "and no one else");

  // Unblock: the hidden post shows again.
  await fn("unblockKey")(BEN);
  assert.equal(first[0].style.display, "", "Unblock shows it again");
  await handle(chat(BEN, "Ben", "third post", 8));
  assert.equal(drawnSince(BEN).length, 1, "and their next post is drawn");
  assert.equal(store.isBlocked(BEN), false);
});

test("a ring from a blocked key sends nothing back, and their direct offer is not answered", async () => {
  const { ctx, sock, state, swNotes, chimes, handle, fn } = await loadChat();
  // Calls from anyone, so only the block keeps Ben out (the call setting has its own test below).
  await handle({ type: "reach_settings", settings: { message: "friends", call: "anyone", give: "friends" } });
  await fn("blockKey")(BEN);
  sock.sent.length = 0;
  const ring = (from) => ({ type: "voice_call", from, from_name: "x", to: ME, action: "ring" });
  state.hidden = true; // the tab is in the background: a ring would also go to the system tray

  await handle(ring(BEN));
  assert.equal(vm.runInContext("callState", ctx), "idle", "no incoming-call screen");
  assert.equal(chimes.length, 0, "no chime");
  assert.equal(swNotes.length, 0, "no system notification");
  assert.deepEqual(sock.sent, [], "and nothing back");

  // Busy: nothing goes back to anyone (BUG-177, 2026-10-10: an automatic reject told a caller
  // who cannot see us online that we were there), so a blocked caller and Cy alike learn
  // nothing; Cy's ring leaves a missed-call line here instead. Seen red with the old
  // automatic reject put back: "while busy, nothing goes back to Cy either".
  vm.runInContext("callState = 'in-call'; callPeerKey = null", ctx);
  await handle(ring(BEN));
  assert.deepEqual(sock.sent, [], "even while busy, no reject goes to them");
  await handle(ring(CY));
  assert.deepEqual(sock.sent, [], "while busy, nothing goes back to Cy either");
  // Notifications rung 3 (2026-11-01): a busy ring is a missed-call line and no notice (the
  // desktop's on_ring), and an idle one's notice is THE rule's (chat-notify.js ring), not the old
  // service-worker notice, which ignored quiet hours, the mutes and what a notice shows.
  assert.equal(swNotes.length, 0, "and Cy's busy ring is a missed-call line, not a notice");
  vm.runInContext("callState = 'idle'; callPeerKey = null", ctx);
  await handle(ring(CY));
  assert.equal(vm.runInContext("callState", ctx), "ringing-in", "Cy's ring rings");

  // A direct-connection offer: not answered, even from a contact. (Since step E, 2026-10-09,
  // only my own devices are answered at all, so Ann's, a contact not blocked, is not either;
  // scripts/tests/p2p-direct-offers.test.js.)
  sock.sent.length = 0;
  vm.runInContext("(a, b) => { p2pContacts[a] = { name: 'Ben' }; p2pContacts[b] = { name: 'Ann' }; }", ctx)(BEN, ANN);
  const offer = (from) => ({ type: "webrtc_signal", from, to: ME, signal_type: "dc_offer", data: JSON.stringify({ type: "offer", sdp: "v=0 x" }) });
  assert.equal(fn("mayAnswerDirectOffer")(BEN), false, "the direct-offer gate refuses them");
  await handle(offer(BEN));
  await handle(offer(ANN));
  await handle(offer(ME));
  const answers = (k) => sock.sent.filter((m) => m.type === "webrtc_signal" && m.signal_type === "dc_answer" && m.to === k);
  assert.deepEqual(answers(BEN), [], "their offer is not answered");
  assert.deepEqual(answers(ANN), [], "nor Ann's: direct links are my own devices only");
  assert.equal(answers(ME).length, 1, "while my own other device's is");
});

// THE FIX (BUG-437). Seen red 2026-12-24 with one line of the page changed at a time: what the server
// holds not joined ("device B blocks her too"), the block_list frame not read ("the server is given
// the list"), and the mail asked for without waiting ("it blocks Cy before it reads any mail").
test("a block made on one device of mine holds on the others, now and later", async () => {
  const a = await loadChat();
  const b = await loadChat();
  const server = listServer();
  const S3 = "33".repeat(16);
  b.store.recordPassSent(ANN, S3, MAY);
  b.store.setFollowing(ANN, true);
  b.store.storeCertFrom(CY, passFrom(CY));
  await b.handle({ type: "reach_settings", settings: { message: "anyone", call: "chosen", give: "friends" } });
  await b.handle(chat(ANN, "Ann", "a post", 1));
  b.sock.sent.length = 0;
  await server.signIn(a);
  await server.signIn(b);

  await a.fn("blockKey")(ANN);
  assert.equal(await server.take(a, [a, b]), 1, "the server is given the list");
  assert.ok(b.store.isBlocked(ANN), "device B blocks her too");
  assert.deepEqual(b.store.blockedList(), a.store.blockedList(), "with device A's date and name");
  assert.deepEqual(b.sock.sent, [{ type: "cert_revoke", serial: S3 }], "withdraws the pass B gave her, and sends nothing else");
  assert.equal(b.store.following.has(ANN), false);
  assert.equal(drawnFrom(b.appended, ANN)[0].style.display, "none", "and hides what she wrote");
  const old = server.frame();

  // Both change something at once: each ends with both changes, and then nobody sends any more.
  await a.fn("unblockKey")(ANN);
  await b.fn("blockKey")(CY);
  for (let n = 0; n < 3; n++) for (const page of [a, b]) await server.take(page, [a, b]);
  for (const page of [a, b]) assert.deepEqual([page.store.isBlocked(ANN), page.store.isBlocked(CY)], [false, true]);
  assert.equal(drawnFrom(b.appended, ANN)[0].style.display, "", "what she wrote shows again");
  assert.equal(b.store.following.has(ANN), false, "and she is not followed again");

  // An old copy from the server undoes nothing, and is brought up to date.
  a.sock.sent.length = 0;
  await a.handle(old);
  assert.ok(!a.store.isBlocked(ANN) && a.store.isBlocked(CY), "an old copy undoes nothing");
  assert.deepEqual(a.sock.sent.map((m) => [m.type, m.after]), [["block_list_put", 1]], "and is brought up to date");

  // A device set up later: the server says what it holds as it signs in, before the page has loaded
  // its own store, and no mail is asked for until that is read.
  const c = await loadChat();
  vm.runInContext("hosDmStore.scope = null; dmFetchSent = false;", c.ctx);
  assert.equal(c.fn("reachStore")(), null, "set up: the store is not loaded yet");
  await c.handle(server.frame());
  const atFetch = [];
  c.ctx.sendDmFetch = () => { atFetch.push(c.store.isBlocked(CY)); };
  await c.handle({ type: "channel_list", channels: [] });
  assert.deepEqual(atFetch, [true], "it blocks Cy before it reads any mail");
});

// The desktop's a_block_lifted_before_this_device_heard_of_it_still_takes_back and
// a_later_device_takes_up_nothing_from_before_a_block, for the website.
test("a block made and lifted while this device was off still takes back what it gave", async () => {
  const a = await loadChat();
  const b = await loadChat();
  const server = listServer();
  const give = (serial) => { b.store.recordPassSent(ANN, serial.repeat(16), MAY, b.store.dateFor(ANN)); b.store.setFollowing(ANN, true); };
  const given = (page = b) => [page.store.certSentTo(ANN), page.store.following.has(ANN)];
  give("51");
  await server.signIn(a);
  await a.fn("blockKey")(ANN);
  await a.fn("unblockKey")(ANN);
  await server.take(a);
  await server.signIn(b);
  assert.equal(b.store.isBlocked(ANN), false);
  assert.deepEqual(given(), [false, false], "what it gave before the block is taken back");
  give("54");
  await server.signIn(b);
  assert.deepEqual(given(), [true, true], "friends again: hearing the same list takes nothing back");

  // A device set up later, whose mailbox still holds my old follow, pass, contact request and choice.
  const c = await loadChat();
  await server.signIn(c);
  const blocked = c.store.blockMarks[block.HosBlockList.idOf(ANN)][0];
  const mail = async (ts, serial, asked) => {
    const cert = passFrom(ME, ANN, serial.repeat(16));
    let id = 0;
    for (const content of [
      envelope(ME, ANN, CTL_FOLLOW, ts),
      envelope(ME, ANN, CTL_FRIEND_CERT, ts, { cert }),
      envelope(ME, ANN, reach.contactRequestText("Me_1", passFrom(ME, ANN, asked.repeat(16))), ts),
      envelope(ME, ME, fp.choiceNoteText(ANN, "call," + MAY), ts),
    ]) await c.handle({ type: "dm_new", id: ts * 10 + ++id, content });
    return [...given(c), !!c.store.choiceOf(ANN) && c.store.choiceOf(ANN).may.includes("call")];
  };
  assert.deepEqual(await mail(blocked - 1, "52", "56"), [false, false, false], "none of it is taken up again");
  assert.deepEqual([...c.store.withdrawalsPending], ["52".repeat(16), "56".repeat(16)], "and its passes are withdrawn: the device that gave them may be gone");
  assert.deepEqual(await mail(blocked + 1, "53", "57"), [true, true, true], "what came after the Unblock is");
});

// The desktop's what_was_given_since_an_unblock_stays_when_the_block_is_heard_late. Blocked and unblocked
// on device A while that had no connection; then I befriend her again on B, which has not heard.
test("what was given since an Unblock stays when the block is heard late", async () => {
  const [a, b] = [await loadChat(), await loadChat()];
  const server = listServer();
  await server.signIn(a);
  await server.signIn(b);
  await a.fn("blockKey")(ANN);
  await a.fn("unblockKey")(ANN);
  const since = a.store.dateFor(ANN) + 1;
  b.store.setFollowing(ANN, true, since);
  b.store.recordPassSent(ANN, "61".repeat(16), MAY, since);
  b.store.makeChoice(ANN, "call," + MAY, since);
  b.store.queueFollow(BEN, false, since);
  b.sock.sent.length = 0;
  const stands = (when) => {
    assert.deepEqual([b.store.isBlocked(ANN), b.store.following.has(ANN), b.store.certSentTo(ANN)], [false, true, true], when + ": still a friend");
    assert.ok(b.store.choiceOf(ANN).may.includes("call") && b.store.choiceNotesPending.length === 1, when + ": and what she may do, on my other devices too");
    assert.deepEqual([...b.store.withdrawalsPending, ...b.sock.sent.filter((m) => m.type === "cert_revoke")], [], when + ": nothing is withdrawn");
  };
  await server.take(a);
  await server.take(b);
  await server.signIn(b);
  stands("heard late");
  assert.equal(b.store.followsPending.length, 1, "Ben, whom no block names, is left alone");
  // Loaded again, it still knows when each friendship was made.
  await settle();
  b.store.befriendedAt = {};
  assert.ok(await b.store.init(ME, "localhost"));
  assert.equal(b.store.befriendedAt[ANN], since);
  // A block that stands takes all of it, whatever its date: a clock here may run ahead.
  const ahead = Date.now() + 3600000;
  b.store.setFollowing(ANN, true, ahead);
  b.store.makeChoice(ANN, "call," + MAY, ahead);
  await a.fn("blockKey")(ANN);
  await server.take(a);
  await server.signIn(b);
  assert.deepEqual([b.store.isBlocked(ANN), b.store.following.has(ANN), b.store.certSentTo(ANN)], [true, false, false]);
  assert.ok(!b.store.choiceOf(ANN) && !b.store.choiceNotesPending.length);
});

// The desktop's a_pass_goes_by_its_own_date.
test("each pass goes by its own date when a block is heard late", async () => {
  const [a, b] = [await loadChat(), await loadChat()];
  const server = listServer();
  await server.signIn(a);
  await server.signIn(b);
  for (const key of [ANN, BEN, CY]) {
    await a.fn("blockKey")(key);
    await a.fn("unblockKey")(key);
  }
  await server.take(a);
  const since = Date.now() + 60000;
  const echo = (key, serial, ts, may) => b.fn("ingestDmControl")({ from: ME, to: key, ts, text: CTL_FRIEND_CERT, cert: passFrom(ME, key, serial.repeat(16), may) });
  // Ann's is from after the Unblock, and B never heard of the follow it came with.
  await echo(ANN, "a1", since);
  // Ben is a friend again since, but holds a pass from before as well.
  await echo(BEN, "b1", 1000);
  await b.fn("ingestDmControl")({ from: ME, to: BEN, ts: since, text: CTL_FOLLOW });
  await echo(BEN, "b2", since);
  // Cy's was renewed since, by a device that had not heard, with the Call I had once ticked for him.
  b.store.applyChoiceNote(CY, "call," + MAY, 2);
  b.store.recordPassSent(CY, "c1".repeat(16), "call," + MAY, since);
  await server.signIn(b);
  await b.fn("sweepFriendPasses")();
  const standing = (key) => (b.store.certsSent[key] || []).map((p) => p.serial.slice(0, 2));
  assert.deepEqual([standing(ANN), standing(BEN), standing(CY)], [["a1"], ["b2"], []]);
  assert.ok(b.store.following.has(BEN));
  assert.deepEqual(b.store.withdrawalsPending.map((s) => s.slice(0, 2)).sort(), ["b1", "c1"]);
});

// The desktop's a_block_is_dated_after_what_was_given.
test("a block is dated after everything given before it, though a clock running ahead gave it", async () => {
  const [a, b] = [await loadChat(), await loadChat()];
  const server = listServer();
  const ahead = Date.now() + 3600000;
  for (const { store } of [a, b]) {
    store.setFollowing(ANN, true, ahead);
    store.recordPassSent(BEN, "b1".repeat(16), MAY, ahead);
    store.passSending(CY, "c1".repeat(16), MAY, ahead);
    store.makeChoice(STRANGER, "give", ahead);
  }
  await server.signIn(a);
  for (const key of [ANN, BEN, CY, STRANGER]) {
    await a.fn("blockKey")(key);
    await a.fn("unblockKey")(key);
  }
  await server.take(a);
  await server.signIn(b);
  assert.deepEqual([b.store.following.has(ANN), b.store.passMayHeld(BEN), b.store.passMayHeld(CY), b.store.choiceOf(STRANGER)], [false, null, null, null]);
});

// Making a request or a pass takes a moment (a key card, the sealing), and Block may be pressed in it.
test("a request or a pass in the making when Block is pressed goes nowhere", async () => {
  for (const act of ["sendContactRequest", "setFollowLocal"]) {
    const { ctx, sock, store, fn } = await loadChat();
    store.setFollower(ANN, true);
    vm.runInContext("(k) => { myFollowers.add(k); }", ctx)(ANN);
    sock.sent.length = 0;
    const made = fn(act)(ANN, true);
    await Promise.all([made, fn("blockKey")(ANN)]);
    await settle();
    assert.deepEqual(sock.sent.filter((m) => m.type === "dm_put" && m.to === ANN), [], act + ": nothing is sent to somebody blocked");
    assert.deepEqual([store.following.has(ANN), store.passMayHeld(ANN)], [false, null], act + ": and nothing is given");
    assert.equal(await fn("pqBuildDmPuts")("hello", ANN, 1), null, "nor could anything else be sealed to her");
  }
});

// The follow a request makes counts from when I asked, as my other devices read it, and only once taken.
test("a contact request makes a friend from when it was signed, and only once it is taken", async () => {
  const { sock, store, handle, fn } = await loadChat();
  await fn("sendContactRequest")(ANN);
  const put = sock.sent.find((m) => m.contact_request);
  assert.equal(store.befriendedAt[ANN], undefined, "a refusal would leave no date behind");
  await handle({ type: "dm_put_ok", ref: put.ref });
  const signed = opened(put).inner.ts;
  assert.deepEqual([store.befriendedAt[ANN], store.certsSent[ANN][0].at], [signed, signed]);
});

// Closed after the block was kept and before what it takes back was: done when the page is open again.
test("a page closed in the middle of a Block takes back what it gave when it is open again", async () => {
  const { store, fn } = await loadChat();
  store.setFollowing(ANN, true);
  store.recordPassSent(ANN, "f1".repeat(16), MAY, Date.now());
  const { set, idOf } = block.HosBlockList;
  store.changeBlocks((marks) => set(marks, idOf(ANN), true, "Ann", Date.now() + 1));
  await fn("sweepFriendPasses")();
  assert.deepEqual([store.following.has(ANN), store.certSentTo(ANN), [...store.withdrawalsPending]], [false, false, ["f1".repeat(16)]]);
});

test("writing to somebody blocked sends nothing and says to unblock them first", async () => {
  const { ctx, sock, appended, fn } = await loadChat();
  await fn("blockKey")(ANN);
  vm.runInContext("(k) => { activeDmPartner = k; }", ctx)(ANN);
  sock.sent.length = 0;
  assert.equal(await fn("sendComposedContent")("hello"), false, "the draft stays");
  assert.deepEqual(sock.sent, []);
  assert.ok(shown(appended).includes(ctx.i18n.t("chat.safety.blocked_first")));
});

/** More of the page's scripts, for the tests that need them. */
const load = (ctx, ...rels) => { for (const rel of rels) vm.runInContext(fs.readFileSync(path.join(WEB, rel), "utf8"), ctx, { filename: rel }); };

// The desktop's a_note_that_waited_for_somebody_blocked_since_never_goes, and what is written.
test("what waits for somebody blocked is dropped, and holds up nobody else", async () => {
  const { ctx, sock, store, fn } = await loadChat();
  load(ctx, "chat/chat-outbox.js", "shared/file-transfer.js", "chat/chat-file-transfer.js");
  await fn("ftEnsureLoaded")();
  const offer = (key, id) => vm.runInContext(`(k, id) => { const t = ftNewTransfer('send', k, id); t.offer = { pass: null }; t.state = 'offered'; t.name = 'x.zip'; ftTransfers.set(id, t); return t; }`, ctx)(key, id.repeat(16));
  // One for somebody whose key is not known here is first: it cannot go yet, and Ben's still does.
  const [stranger, early, late, ben] = [offer(STRANGER, "0a"), offer(ANN, "0b"), offer(ANN, "0c"), offer(BEN, "0d")];
  sock.readyState = 3;
  for (const t of [stranger, early, ben]) await fn("ftCancel")(t);
  vm.runInContext("(k) => { activeDmPartner = k; }", ctx)(ANN);
  assert.ok(await fn("sendComposedContent")("written before"));
  assert.deepEqual([store.outbox.length, early.pendingNotes.length, ben.pendingNotes.length], [1, 1, 1]);
  await fn("blockKey")(ANN);
  assert.equal(store.outbox.length, 0, "the message goes as Block is pressed");
  await fn("ftCancel")(late);
  assert.equal(late.pendingNotes.length, 0, "nothing is kept to say to somebody blocked");
  await fn("unblockKey")(ANN);
  sock.readyState = 1;
  sock.sent.length = 0;
  await fn("ftFlushNotes")();
  await settle();
  const to = (key) => sock.sent.filter((m) => m.type === "dm_put" && m.to === key).length;
  assert.deepEqual([to(ANN), to(BEN), to(STRANGER)], [0, 1, 0]);
  assert.deepEqual([early, ben, stranger].map((t) => t.pendingNotes.length), [0, 0, 1]);
});

test("a message written after an Unblock keeps its own time, though a clock running ahead made the block", async () => {
  const { ctx, sock, store, fn } = await loadChat();
  load(ctx, "chat/chat-outbox.js");
  const ahead = Date.now() + 3600000;
  const { set, idOf } = block.HosBlockList;
  store.changeBlocks((marks) => set(marks, idOf(ANN), true, "Ann", ahead) && set(marks, idOf(ANN), false, "", 0));
  vm.runInContext("(k) => { activeDmPartner = k; }", ctx)(ANN);
  sock._identityAccepted = true;
  sock.sent.length = 0;
  assert.ok(await fn("sendComposedContent")("one"));
  const [sent] = sock.sent.filter((m) => m.type === "dm_put" && m.to === ANN).map((m) => opened(m).inner);
  assert.equal(sent.text, "one", "it goes: it was written after the block");
  assert.ok(sent.ts <= Date.now(), "with the time it was written");
});

// The desktop's a_block_ends_the_mark_its_withdrawal_left.
test("a block made elsewhere ends the mark its withdrawal left", async () => {
  const [a, b] = [await loadChat(), await loadChat()];
  const server = listServer();
  await server.signIn(a);
  await server.signIn(b);
  const serial = "a1".repeat(16);
  b.store.setFollowing(ANN, true, 1000);
  b.store.recordPassSent(ANN, serial, MAY, 1000);
  await a.fn("blockKey")(ANN);
  await b.handle({ type: "cert_revoked", serial });
  assert.ok(b.store.passChangedOnOtherDevice(ANN), "marked, not having heard why");
  await server.take(a);
  await server.signIn(b);
  assert.deepEqual([b.store.isBlocked(ANN), b.store.passChangedOnOtherDevice(ANN)], [true, false]);
});

test("a report about a group goes to its creator, though I blocked them", async () => {
  const { ctx, fn } = await loadChat();
  ctx.groupReportText = () => ({ text: "a report" });
  await fn("blockKey")(ANN);
  const { put } = await fn("pqBuildGroupReport")({ creator: ANN });
  assert.equal(put && put.to, ANN);
});

test("a contact request that would go by itself does not once they are blocked, and nothing is said", async () => {
  const { ctx, sock, appended, fn } = await loadChat();
  vm.runInContext("(k) => { reachRefused.add(k); }", ctx)(ANN);
  await fn("blockKey")(ANN);
  fn("reachWantRequest")(ANN);
  appended.length = 0;
  sock.sent.length = 0;
  assert.equal(fn("reachAskIfWanted")(ANN), false);
  await settle();
  assert.deepEqual([shown(appended), sock.sent], ["", []]);
});

// The desktop's a_pass_renewed_by_itself_makes_no_new_friendship.
test("a pass another device renewed by itself makes no new friendship", async () => {
  const [a, b] = [await loadChat(), await loadChat()];
  const server = listServer();
  await server.signIn(a);
  await a.fn("blockKey")(ANN);
  await a.fn("unblockKey")(ANN);
  await server.take(a);
  // My follow of Ann and my request to Ben, from before, are read only now, but count from when they were made.
  await b.fn("ingestDmControl")({ from: ME, to: ANN, ts: 5, text: CTL_FOLLOW });
  await b.fn("ingestContactRequest")({ from: ME, to: BEN, ts: 6, text: reach.contactRequestText("Me_1", passFrom(ME, BEN)) });
  b.store.adoptEchoedPass(ANN, "71".repeat(16), MAY, a.store.dateFor(ANN) + 60000);
  assert.ok(b.store.certSentTo(ANN));
  assert.deepEqual([b.store.befriendedAt[ANN], b.store.befriendedAt[BEN]], [5, 6]);
  await server.signIn(b);
  assert.deepEqual([b.store.following.has(ANN), b.store.certSentTo(ANN)], [false, false], "the friendship from before the block goes, that pass with it");
});

test("nobody blocked is followed or asked before Unblock", async () => {
  const { ctx, sock, store, appended, fn } = await loadChat();
  store.setFollower(ANN, true);
  await fn("blockKey")(ANN);
  sock.sent.length = 0;
  for (const act of ["setFollowLocal", "sendContactRequest"]) {
    appended.length = 0;
    vm.runInContext("lastSystemMessageText = null", ctx); // the page draws no line twice running
    assert.ok(!await fn(act)(ANN, true));
    assert.ok(shown(appended).includes(ctx.i18n.t("chat.safety.blocked_first")), act + " says why");
  }
  assert.deepEqual([store.following.has(ANN), sock.sent.filter((m) => m.type === "dm_put")], [false, []], "nothing is sent, nothing followed");
});

// The desktop's what_is_given_after_an_unblock_counts_on_every_device, for what this page sends.
test("what is given after an Unblock is dated after the block, though a clock running ahead made that one", async () => {
  const { sock, store, fn } = await loadChat();
  const ahead = Date.now() + 180000;
  const { set, idOf } = block.HosBlockList;
  store.changeBlocks((marks) => set(marks, idOf(ANN), true, "Ann", ahead) && set(marks, idOf(ANN), false, "", 0));
  sock.sent.length = 0;
  await fn("setFollowLocal")(ANN, true);
  const mine = sock.sent.filter((m) => m.type === "dm_put" && m.to === ME).map((m) => opened(m).inner);
  assert.deepEqual(mine.map((m) => [m.text, m.ts > ahead]), [[CTL_FOLLOW, true]]);
  assert.ok(store.choiceTimeNow(ANN) > ahead, "and a choice too");
  const request = await fn("pqBuildContactRequest")(ANN, "Me_1");
  assert.ok(opened(request.recipientPut).inner.ts > ahead, "and a contact request");
});

test("a block list that cannot be read is said, and never taken for an empty one", async () => {
  const { ctx, sock, store, appended, handle, fn } = await loadChat();
  const server = listServer();
  await fn("blockKey")(ANN);
  const line = "localhost could not give your block list.";
  const said = () => {
    vm.runInContext("lastSystemMessageText = null", ctx); // the page draws no line twice running
    return appended.splice(0).filter((e) => textOf(e).includes(line)).length;
  };
  const panel = () => fn("safetyPanelHtml")(fn("safetyModel")());
  said();
  const puts = () => sock.sent.splice(0).filter((m) => m.type === "block_list_put").length;

  // The server cannot read its own: it is given nothing, and nothing changes here.
  await handle({ type: "block_list", failed: true });
  assert.deepEqual([said(), puts(), store.isBlocked(ANN)], [1, 0, true]);
  await handle({ type: "block_list", failed: true });
  assert.equal(said(), 0, "said once, however often it is asked");
  assert.ok(panel().includes(line) && panel().includes("Ann"), "and the Safety page says so above the people known here");
  await server.signIn({ sock, handle });
  assert.ok(!panel().includes(line), "a copy that opens ends it");

  // A copy that does not open is written over by what this page knows.
  await handle({ type: "block_list", data: "AAAA", version: 7 });
  assert.deepEqual([said(), puts(), store.isBlocked(ANN)], [1, 1, true]);
  await server.signIn({ sock, handle });

  // A server that signs me in without a word of it, on a new connection.
  await handle({ type: "channel_list", channels: [] });
  assert.equal(said(), 0, "this one has said");
  const next = fakeSocket();
  vm.runInContext("(s) => { ws = s; }", ctx)(next);
  await handle({ type: "channel_list", channels: [] });
  assert.equal(said(), 1, "it never said");

  // This browser's own copy was damaged: said, and never "nobody is blocked" while it is not open.
  store.blocksLost = true;
  assert.ok(panel().includes("The block list on this device could not be read."));
  vm.runInContext("hosDmStore.scope = null;", ctx);
  assert.equal(fn("reachStore")(), null, "set up: the store is not open");
  assert.ok(!panel().includes("You have not blocked anyone.") && panel().includes(ctx.i18n.t("safety.blocked_locked")), "not open is not empty");
});

test("Block ends a call with them and sends them nothing", async () => {
  const { ctx, sock, handle, fn } = await loadChat();
  const inCall = vm.runInContext("(k) => { callState = 'in-call'; callPeerKey = k; }", ctx);
  const state = () => vm.runInContext("callState", ctx);
  inCall(CY);
  await fn("blockKey")(ANN);
  assert.equal(state(), "in-call", "a call with somebody else goes on");
  inCall(BEN);
  sock.sent.length = 0;
  await fn("blockKey")(BEN);
  await settle();
  assert.equal(state(), "idle");
  assert.deepEqual(sock.sent.filter((m) => m.type === "voice_call"), [], "no hang-up is sent");
});

test("a note to myself that this version does not know is never shown", async () => {
  const { store, handle } = await loadChat();
  await handle({ type: "dm_new", id: 1, content: envelope(ME, ME, "[[hum:block:v1]]" + ANN + "/on") });
  await handle({ type: "dm_new", id: 2, content: envelope(ME, ME, "my own words") });
  assert.deepEqual((store.conversations.get(ME) || []).map((m) => m.text), ["my own words"]);
});

test("Unblock takes them off the list, tells my devices, and does not follow them again", async () => {
  const { ctx, sock, store, appended, handle, fn } = await loadChat();
  const server = listServer();
  await server.signIn({ sock, handle });
  store.recordPassSent(ANN, "44".repeat(16), MAY);
  store.setFollowing(ANN, true);
  store.storeCertFrom(ANN, passFrom(ANN));
  await fn("blockKey")(ANN);
  await server.take({ sock, handle });
  sock.sent.length = 0;

  assert.equal(await fn("unblockKey")(ANN), true);
  assert.equal(store.isBlocked(ANN), false, "off the list");
  assert.deepEqual(store.blockedList(), []);
  assert.deepEqual(sock.sent.map((m) => m.type), ["block_list_put"], "the list, nothing else");
  assert.equal(store.following.has(ANN), false, "not followed again");
  assert.equal(vm.runInContext("(k) => myFollowing.has(k)", ctx)(ANN), false);
  assert.equal(store.certSentTo(ANN), false, "and no pass given");
  assert.ok(shown(appended).includes(block.UNBLOCKED_LINE));
  assert.equal(store.certFor(ANN), passFrom(ANN), "the pass she gave me is hers to withdraw, so it stays");
  sock.sent.length = 0;
  assert.equal(await fn("unblockKey")(ANN), true, "unblocking someone not blocked");
  assert.deepEqual(sock.sent, [], "sends nothing");
});

test("Settings > Safety > Blocked people, the commands, the menus, and a Block made offline", async () => {
  const { ctx, sock, store, appended, handle, fn, el } = await loadChat();
  const model = fn("safetyModel");
  const html = fn("safetyPanelHtml");
  assert.deepEqual(model().blocked, []);
  assert.ok(html(model()).includes("Blocked people") && html(model()).includes("Nobody is blocked."));
  const afresh = "Anyone you blocked before then has to be blocked once more."; // a list from before 2026-12-24 is not carried over
  assert.ok(html(model()).includes(afresh), "an empty list says so");

  await fn("blockKey")(STRANGER); // not in the member list
  await fn("blockKey")(ANN);
  const m = model();
  const shortKey = fn("shortKey");
  const { idOf } = block.HosBlockList;
  assert.deepEqual(m.blocked.map((b) => [b.id, b.name]).sort(), [[idOf(ANN), "Ann"], [idOf(STRANGER), shortKey(STRANGER)]].sort(),
    "by the name they went by, or a short key");
  const page = html(m);
  const today = fn("blockDateLabel")(Date.now());
  for (const b of m.blocked) {
    assert.equal(b.date, today, "with the date blocked");
    assert.ok(page.includes(`data-unblock="${b.id}"`) && page.includes(`Blocked ${b.date}`), "each row has the date and Unblock");
  }
  assert.ok(!page.includes("Nobody is blocked."));
  assert.ok(page.includes(afresh), "and so does one with people in it");

  // /block <name> and /unblock <name>, through the composer.
  const input = el("msg-input");
  const send = async (text) => { input.value = text; await fn("sendMessage")(); await new Promise((r) => setImmediate(r)); };
  await send("/block cy");
  assert.ok(store.isBlocked(CY), "/block takes the member list's name, letter case aside");
  await send("/unblock Cy");
  assert.equal(store.isBlocked(CY), false, "/unblock too");
  await send("/block Nobody_Here");
  assert.ok(shown(appended).includes('No one called "Nobody_Here" is in the member list.'));
  await send(`/unblock ${shortKey(STRANGER)}`);
  assert.equal(store.isBlocked(STRANGER), false, "/unblock takes the short key a blocked person is listed under");
  await send("/blocklist");
  assert.ok(shown(appended).includes("Blocked: Ann (since "), "/blocklist lists them");

  // The message and member list menu: Block beside Report, Unblock (and no Follow) while blocked.
  const ev = { preventDefault() {}, stopPropagation() {}, clientX: 10, clientY: 10 };
  fn("showUserContextMenu")(ev, "Ben", BEN);
  let menu = showHandlers(el("user-context-menu").innerHTML, fn("hosOn"));
  assert.ok(menu.indexOf("blockFromCtx()") > 0 && menu.indexOf("blockFromCtx()") < menu.indexOf("reportUser()"), "Block, then Report");
  fn("blockFromCtx")();
  await settle();
  assert.ok(store.isBlocked(BEN), "the menu blocks by key");
  fn("showUserContextMenu")(ev, "Ben", BEN);
  menu = showHandlers(el("user-context-menu").innerHTML, fn("hosOn"));
  assert.ok(menu.includes("unblockFromCtx()") && !menu.includes("followFromCtx(true)"), "Unblock, and no Follow, while blocked");

  // The DM conversation header.
  vm.runInContext("(k) => { activeDmPartner = k; activeDmPartnerName = 'Cy'; }", ctx)(CY);
  fn("renderDmHeader")();
  const dmHeader = showHandlers(el("channel-header").innerHTML, fn("hosOn"));
  assert.ok(dmHeader.includes("toggleBlockActiveDm()") && dmHeader.includes(">Block</button>"), "the DM header offers Block");
  // Call in the conversation's header (BUG-453, 2026-12-01), as the phone app's direct-message menu
  // has it, with the same hint by key. Seen red before the fix: "the DM header offers Call".
  {
    assert.ok(dmHeader.includes("callActiveDm()") && dmHeader.includes(">" + ctx.i18n.t("chat.phone.call") + "</button>"), "the DM header offers Call");
    assert.ok(dmHeader.includes(ctx.i18n.html("chat.phone.call_hint")), "with the hint that it rings only if they allowed calls from you");
    vm.runInContext("startCall = function (k, n) { globalThis.__rang = [k, n]; };", ctx);
    fn("callActiveDm")();
    assert.deepEqual(vm.runInContext("globalThis.__rang", ctx), [CY, "Cy"], "Call rings the person this conversation is with");
  }
  fn("toggleBlockActiveDm")();
  await settle();
  assert.ok(store.isBlocked(CY), "which blocks them");
  assert.ok(el("channel-header").innerHTML.includes(">Unblock</button>"), "and then offers Unblock");

  // Offline: the list changes at once; the server learns of it as it signs this page in again.
  sock.sent.length = 0;
  sock.readyState = 3;
  await fn("unblockKey")(CY);
  assert.equal(store.isBlocked(CY), false);
  assert.deepEqual(sock.sent, [], "nothing sent while offline");
  sock.readyState = 1;
  await handle(listServer().frame());
  assert.deepEqual(sock.sent.map((m) => m.type), ["block_list_put"], "sent on reconnect");
});

test("web's old list of names is gone", () => {
  const files = [];
  const walk = (dir) => {
    for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
      const p = path.join(dir, ent.name);
      if (ent.isDirectory()) { if (ent.name !== "vendor" && ent.name !== "node_modules") walk(p); }
      else if (/\.(js|html)$/.test(ent.name)) files.push(p);
    }
  };
  walk(WEB);
  const offenders = [];
  for (const f of files) {
    const s = fs.readFileSync(f, "utf8");
    if (/humanity_blocks?\b|humanity_blocked\b|\bfunction (isBlocked|blockUser|unblockUser|getBlockList)\s*\(|\bisBlocked\(\s*(name|u\.name|author)\b/.test(s)) offenders.push(path.relative(WEB, f));
  }
  assert.deepEqual(offenders, [], "no name-based block list or its localStorage key remains in web/");
});

// A ring my own call setting refuses is ignored here too (the relay checks first; this is for a
// server that passes one on anyway), the way a blocked caller's is, the desktop app's
// engine/call_relay.rs on_ring. Seen red 2026-10-10 without ringIgnored in handleVoiceCallMessage:
// "a stranger's ring shows no incoming-call screen under the defaults".
test("a ring my call setting refuses shows nothing and sends nothing back; one it allows rings", async () => {
  const { ctx, sock, state, swNotes, chimes, store, handle } = await loadChat();
  const ring = (from) => ({ type: "voice_call", from, from_name: "x", to: ME, action: "ring" });
  const idle = () => vm.runInContext("callState = 'idle'; callPeerKey = null", ctx);
  state.hidden = true;
  sock.sent.length = 0;
  store.recordPassSent(ANN, "11".repeat(16), "give,invite,message,voice_message");
  store.recordPassSent(BEN, "22".repeat(16), "call,give,invite,message,voice_message");

  await handle(ring(CY));
  assert.equal(vm.runInContext("callState", ctx), "idle", "a stranger's ring shows no incoming-call screen under the defaults");
  await handle(ring(ANN));
  assert.equal(vm.runInContext("callState", ctx), "idle", "nor a friend's whose pass does not name calls");
  assert.equal(chimes.length, 0, "no chime");
  assert.equal(swNotes.length, 0, "no system notification");
  assert.deepEqual(sock.sent, [], "and nothing back");

  await handle(ring(BEN));
  assert.equal(vm.runInContext("callState", ctx), "ringing-in", "a friend whose pass names calls rings");
  idle();
  await handle({ type: "reach_settings", settings: { message: "friends", call: "anyone", give: "friends" } });
  await handle(ring(CY));
  assert.equal(vm.runInContext("callState", ctx), "ringing-in", "under Anyone a stranger rings");
});

// BUG-456 (2026-12-01): the server answers a ring to someone not connected (who does not hide their
// presence) with voice_call offline from them. The ring ends at once, in plain words, and an
// offline answer from anyone else leaves it alone. Seen red against the old chat-voice-calls.js
// (HOS_WEB_DIR): "the ring ends at once" (callState stayed ringing-out).
test("BUG-456: a ring to someone offline ends at once and says so", async () => {
  const { ctx, handle } = await loadChat();
  vm.runInContext("globalThis.__said = []; addSystemMessage = function (t) { globalThis.__said.push(String(t)); };", ctx);
  vm.runInContext("callState = 'ringing-out'; callPeerKey = " + JSON.stringify(BEN) + "; callPeerName = 'Ben'", ctx);
  await handle({ type: "voice_call", from: CY, from_name: "Cy", to: ME, action: "offline" });
  assert.equal(vm.runInContext("callState", ctx), "ringing-out", "another person's answer leaves the ring alone");
  await handle({ type: "voice_call", from: BEN, from_name: "Ben", to: ME, action: "offline" });
  assert.equal(vm.runInContext("callState", ctx), "idle", "the ring ends at once");
  const said = vm.runInContext("globalThis.__said", ctx);
  assert.ok(said.some((t) => t.startsWith("Ben is not online right now")), "in plain words: " + JSON.stringify(said));
});

// 10m R8 (2026-10-10, docs/design/blocking-and-safe-mode.md): group membership in the app's own
// check is the server's call. Under "Friends and people in my groups" a ring the server let
// through rings, whatever this page's own list of groups says: the relay checked membership
// against its own records, and this page's list loads on connect and after my own group changes,
// so someone who joined a group since was dropped. The other audiences do not look at groups.
// Seen red 2026-10-10 against web/ as at bf8c4c582 (HOS_WEB_DIR): "a ring from someone who joined
// my group since rings" (callState stayed idle).
test("10m R8: under Groups, a ring the server let through rings whatever this page's group list says", async () => {
  const { ctx, sock, handle } = await loadChat();
  const ring = (from) => ({ type: "voice_call", from, from_name: "x", to: ME, action: "ring" });
  await handle({ type: "reach_settings", settings: { message: "friends", call: "groups", give: "friends" } });
  // This page loaded its groups before Cy joined one of them.
  ctx._p2pGroups = [{ group_id: "g1", name: "Hikers", members: [ME, ANN] }];
  sock.sent.length = 0;
  await handle(ring(CY));
  assert.equal(vm.runInContext("callState", ctx), "ringing-in", "a ring from someone who joined my group since rings");
  vm.runInContext("callState = 'idle'; callPeerKey = null", ctx);
  // Under People I choose, groups are not looked at: a stranger's ring stays quiet.
  await handle({ type: "reach_settings", settings: { message: "friends", call: "chosen", give: "friends" } });
  await handle(ring(CY));
  assert.equal(vm.runInContext("callState", ctx), "idle", "under People I choose a stranger's ring shows nothing");
});
