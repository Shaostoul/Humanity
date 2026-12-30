// "Who can reach me" in the web chat client (step B, 2026-10-09,
// docs/design/blocking-and-safe-mode.md 10c, contact requests as amended in review the same day),
// mirroring native Settings > Safety.
//
// Run: node --test scripts/tests/reach-web.test.js   (in `just rig-tests`)
//
// The page scripts run as they do in the browser, in one shared global scope (node:vm), with
// the DOM replaced by a stub, as in friend-pass-web.test.js: the real friend-pass.js, reach.js,
// block.js, crypto.js, chat-dm-store.js (over a stand-in IndexedDB), app.js, chat-dms.js, chat-social.js
// and chat-privacy.js. Only the Dilithium and Kyber primitives are stand-ins: "signing" returns
// the signed words and "checking" compares them; "sealing" base64s the plaintext and names the
// key it was sealed to, so a test can read exactly what would travel inside the ciphertext.
// The real primitives are covered by scripts/pq-kat.mjs and the relay's tests.
//
// What it proves:
//  0. The words: the padding buckets are the same in the relay's Rust (src/net/dm_pq.rs) and the
//     web sealer (crypto.js); a contact request's text is the marker and {name, pass}; the five
//     audiences decide as 10c says.
//  1. `reach_settings` from the relay is what the Safety page shows; before it arrives the rows
//     show the safe defaults and cannot be changed.
//  2. Changing a row sends `reach_set` with only that kind, and the row shows the relay's answer.
//  3. A `reach_refused` for a message shows the notice, once a minute per person, with no button
//     (2026-12-20): when the person's own Follow or message was what the gate refused, the contact
//     request goes by itself, exactly once per person, never while a pass or request to them waits
//     for its answer, never once one was sent, never to someone not taking requests (the desktop
//     app's src/gui/pages/chat/reach_tests.rs holds the same four cases).
//  4. A contact request goes out as an ordinary signed, sealed, padded DM flagged
//     `contact_request`, carrying my name and my pass for them (the default `may`, this server),
//     with a self-copy; from then on they hold my pass and I follow them.
//  5. Receiving: a request whose pass checks is listed under the name the member list has for the
//     signed sender (never the claimed one) and its text is kept nowhere; one whose pass does not
//     check is dropped; Accept follows back and sends my pass, each put presenting the
//     requester's pass as `friend_cert`; Ignore sends nothing; my own request echoed from another
//     device records the pass I gave. A DM from someone my settings refuse is listed by name with
//     its text dropped; "nobody" lists neither; under "groups" a DM the server let through is
//     kept whatever this page's own group list says (10m R8: membership is the server's call).
//     And window.peerData is the member list app.js keeps.
//  6. "People I choose" (10c-ii, 2026-10-10, which replaced "People who may call me"): a friend
//     with no choice gets the default `may`; unticking Message drops exactly `message`, `invite`
//     and `voice_message`; ticking Call adds only `call`; all three unticked still gives a valid
//     pass, `invite` alone; each tick re-issues the pass and withdraws the old serial after the
//     new pass went; Unfollow and Block clear the choice, so a friendship begun again starts from
//     the defaults; the "In use now" line for every mix of row settings; the page lists each
//     friend once with three ticks, wired, held still while their pass is minted.
//  7. 10l (2026-10-10): a re-issued pass (a tick) and a contact request's pass carry a ref and
//     count as given only after the relay's `dm_put_ok`, which is also when the passes they
//     replace are withdrawn, the self-copy goes and (for a request) I follow them; refused or
//     unanswered for 30 seconds, nothing is recorded or withdrawn, the ticks stay as chosen
//     (also on the Safety page), a request says it was not delivered, and the next sweep sends
//     the same `may`; a reply on a pass that went unanswered is not dropped as a stranger's, and
//     Block withdraws that pass. Tests that go on to use a pass answer the relay's way first
//     (answerPuts), since it counts as given only then.
//  8. 10m (2026-10-10, passes across my own devices): a pass my other device withdrew is not
//     replaced with the defaults: the friend is marked, kept across a reload, listed "(updating
//     their pass)" with free ticks, and given nothing by the sweep or their follow until that
//     device's choice note arrives (10n) or I tick, follow or accept here. A pass refused for
//     "reach" is not sent again by itself, so its offer shows once. See the block at the end of
//     this file. (10m R2, an untick's self-copy sent at once, was withdrawn by 10n N5: see 9.)
//  9. 10n (2026-10-10, the choice for each friend syncs as its own note): an echo of my own pass
//     is only a pass (N4: it stands unless it grants beyond my choice, and never changes the
//     choice or withdraws another pass); every pass's self-copy waits for dm_put_ok again, an
//     untick's too, and the choice reaches my other devices in its note first (N5). The rest
//     of 10n, with the two-device sequences, is scripts/tests/choice-web.test.js.
// 10. Ship homes 5b (2026-10-12, docs/design/ship-homes-increment-5b-plan.md 3.12): a household
//     permit is the desktop app's alone. Its marker is native CTL_PERMIT, read out of
//     src/net/dm_pq.rs; a permit note from a friend, live (`dm_new`) and from the mailbox
//     (`dm_batch`), my own desktop app's self-copy included, is not stored, listed or notified;
//     one from a stranger is not listed under Requests. See the test at the end of this file.
//
// Red first, 2026-10-09 (each mutation made in a copy of web/, run, seen failing; tests 0, 4 and 5
// seen red again after the amendment):
//  0: crypto.js DM_PAD_BUCKETS starting at 512 failed "the buckets match and a request is the
//     marker and a pass"; so did reach.js's marker spelled "[[hum:contact-request]]".
//  1: onReachSettings without `reachKnown = reachSettingsFrom(settings)` failed "reach_settings
//     drives what the Safety page shows" (the rows stayed on the defaults, disabled).
//  2: chooseReachAudience sending the whole current set instead of the one kind failed
//     "a changed row sends reach_set with only that kind".
//  3: the `reach_refused` branch taken out of chat-privacy.js's handleMessage failed
//     "a refusal offers a contact request" (no sentence, no button).
//  4: pqBuildContactRequest without `built.recipientPut.contact_request = true` failed "a contact
//     request goes out as a signed DM" (not flagged).
//  5: ingestContactRequest without the pass check listed a request whose pass named someone else;
//     acceptContactRequest without storeCertFrom sent its reply with no friend_cert; the
//     reachScreenDm call taken out of app.js's dm_new kept a refused DM's text; and
//     reachSharesGroupWith answering false for a loaded group list refused a shared group: each
//     failed "receiving a request; a DM my settings refuse". Without `window.peerData = peerData`
//     in app.js it failed too.
//  6: sendPendingWithdrawals() taken out of chat-social.js reissuePassTo failed "the call list
//     re-issues the pass" (no cert_revoke for the old serial). That test became the 10c-ii ones.
//
// Red first, 2026-10-10 (10c-ii; one break at a time in a copy of web/ named by HOS_WEB_DIR):
//  reach.js: Message giving `message` alone failed "the ticks and the pass they give", "a tick
//     re-issues" and the page test; all three off giving an empty `may` failed the first two;
//     Call ticked by default failed the first; "In use now" without grouping rows on one
//     audience failed "the lines above the list" and the page test; the old call-row sentence
//     failed the same two.
//  chat-social.js: setFriendTick adding or dropping only the kind's own word (the old call
//     tick's way) failed "a tick re-issues" ('call,give,invite,voice_message' for 'call,give');
//     Unfollow without withdrawPassesTo failed "Unfollow and Block clear the choice".
//  chat-privacy.js: blockLocally without withdrawPassesTo failed "Unfollow and Block clear the
//     choice"; the tick boxes not wired, and the model reading every friend as the defaults,
//     each failed the page test.
//
// Red first, 2026-10-10 (the batch review; the three tests at the end, each run against web/ as
// at a3ca8f167 through HOS_WEB_DIR and seen failing there):
//  reach.js: the web's own help sentences, which differed from src/net/reach.rs in 11 places:
//     "message under nobody: the desktop app's words".
//  chat-privacy.js: a request refusal leaving earlier offers as they were: "the earlier offer's
//     button is turned off".
//  chat-social.js: an echoed pass only added beside the old ones: "the ticks are the echoed
//     pass's, not the union with the old one". With adoptEchoedPass not skipping a serial this
//     device already withdrew: "a pass already taken back here is not standing again". (10n N4
//     reversed the first of these: the choice travels in its own note, and an echo stands beside
//     the others. That test is now the 10n N4 one.)
//
// Red first, 2026-10-10 (10l parity with the desktop app; one break at a time through HOS_WEB_DIR):
//  chat-social.js: reissuePassTo not withdrawing the passes an untick takes away: "the pass
//     allowing calls is withdrawn at once, before any answer".
//  chat-privacy.js: the list built from standing passes only: "Ann stays on the list, Call
//     unticked, held still".
//  chat-dm-store.js: no cap on the passes never answered (friend-pass-web.test.js): "the fifth
//     withdraws the oldest".
//
// Red first, 2026-10-12 (10, ship homes 5b; in a copy of web/ named by HOS_WEB_DIR):
//  chat-social.js: the CTL_PERMIT line taken out of ingestDmControl failed "the permit note is
//     stored as a DM" (a friend's note, live, was kept as a message). With the line back the
//     test passes.
//  crypto.js: CTL_PERMIT spelled '[[hum:permit]]': "the web's permit marker is not the desktop
//     app's".
//
// Red first, 2026-12-08 (voice messages, gap C4; in a copy of web/ named by HOS_WEB_DIR):
//  reach.js as at HEAD (three kinds, before voice_message): 21 tests failed, among them "the safe
//     defaults", "before the relay speaks: the safe defaults, not changeable, voice messages the
//     second row (2026-12-08)", the In use now line without "Voice messages", and
//     "voice_message/nobody is a kind and an audience the web knows" (the 20 arms of
//     src/net/reach.rs). With the new reach.js back, every test passes.
//  chat-privacy.js: the voice check taken out of reachScreenDm failed "a friend's voice message
//     under Nobody is not stored"; the voice_message branch taken out of onReachRefused failed "a
//     refused voice message has its own notice" (the last test in this file).

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, "..", "..", "web");
const ROOT = path.join(__dirname, "..", "..");
const reach = require(path.join(WEB, "shared", "reach.js"));
const fp = require(path.join(WEB, "shared", "friend-pass.js"));
const { MEMBER_SCRIPTS, membersTold } = require("./members-web.js");
// The app's words (data/i18n/en.json), as both apps read them.
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "i18n", "en.json"), "utf8"));
function word(key) {
  return key.split(".").reduce((o, k) => (o && typeof o === "object" ? o[k] : undefined), EN);
}
function wordFilled(key, vars) {
  const w = word(key);
  if (typeof w !== "string") return key;
  return w.replace(/\{\{(\w+)\}\}/g, (all, name) => (vars && vars[name] !== undefined ? String(vars[name]) : all));
}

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

// An element that keeps what is written to it (text, children, handlers) and absorbs the rest.
function fakeElement(tag) {
  const own = { tag, children: [], style: {}, dataset: {}, className: "", textContent: "", disabled: false };
  own.appendChild = (c) => { own.children.push(c); return c; };
  return new Proxy(own, {
    get(t, prop) {
      if (prop === "then") return undefined;
      if (prop in t) return t[prop];
      return anything();
    },
    set(t, prop, v) { t[prop] = v; return true; },
  });
}
const fakeDocument = new Proxy({}, {
  get(_t, prop) { return prop === "createElement" ? fakeElement : anything(); },
  set: () => true,
});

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

const ME = "a1".repeat(32);
const ANN = "b2".repeat(32);
const BEN = "c3".repeat(32);
const CY = "d4".repeat(32);
const SERVER = "did:hum:4dQe1bVHyiHm1Vh8rWbx2F";
// The address the page opened (pq.js `pqAudience`, stubbed here): what every pass names since v3
// (2026-11-21), never the did:hum the server claims.
const AUD = "chat.example";
const CTL_FOLLOW = "[[hum:follow]]";
const CTL_FRIEND_CERT = "[[hum:friend-cert]]";
const MY_KYBER = "my-kyber";
const kyberOf = (k) => "kyber-" + k.slice(0, 4);

// Wait until the page is idle, not for a fixed number of turns (2026-10-09): the page's real
// asynchronous work is WebCrypto (the store hashes and encrypts every record), and a fixed 12
// turns was outrun on a loaded machine, failing about 2 runs in 12. Counting the WebCrypto calls
// in flight is block-web.test.js's way; settle() now waits for 12 idle turns in a row.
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

const b64 = (s) => Buffer.from(s, "utf8").toString("base64");
const unb64 = (s) => Buffer.from(s, "base64").toString("utf8");

// The relay's answer (10l, 2026-10-10) to every put that carried a ref and has not been answered
// yet: `dm_put_ok`, as a relay that stored them sends, or `dm_put_refused` with `reason`. A pass
// counts as given only after `dm_put_ok`, so tests that go on to use a pass answer first.
const answeredRefs = new Set();
async function answerPuts(t, type = "dm_put_ok", reason = "rate") {
  for (const m of [...t.sock.sent]) {
    if (m.type !== "dm_put" || typeof m.ref !== "string" || answeredRefs.has(m.ref)) continue;
    answeredRefs.add(m.ref);
    await t.handle(type === "dm_put_ok" ? { type, ref: m.ref } : { type, ref: m.ref, reason });
  }
  await settle();
}

// `opts.real`: {seed, people: [[key, name, kyber]], server}, a page with the website's own post-quantum
// code (scripts/lib/chat-pq-page.js) and the identity of the master seed `[seed; 32]`, nothing stubbed
// on the sealing path, for the pair with the desktop app at the end of this file.
async function loadChat(opts = {}) {
  const appended = [];
  const notified = [];
  const ctx = {
    console: { log() {}, warn() {}, error() {}, info() {}, debug() {} },
    document: fakeDocument,
    navigator: anything(),
    location: { hash: "", host: "localhost", protocol: "https:", pathname: "/chat", search: "", reload() {} },
    localStorage: fakeStorage(),
    sessionStorage: fakeStorage(),
    indexedDB: fakeIndexedDB(),
    fetch: () => Promise.reject(new Error("no network in tests")),
    setTimeout: () => 0,
    clearTimeout: () => {},
    setInterval: () => 0,
    clearInterval: () => {},
    WebSocket: Object.assign(function () { return fakeSocket(); }, { OPEN: 1, CONNECTING: 0, CLOSED: 3 }),
    Audio: function () { return anything(); },
    addEventListener: () => {},
    removeEventListener: () => {},
    matchMedia: () => anything(),
    requestAnimationFrame: () => 0,
    Notification: anything(),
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
  // The page's words, from data/i18n/en.json with {{placeholders}} filled (web/shared/i18n.js's
  // `t`, which shell.js brings in on the real page).
  ctx.i18n = { t: (key, vars) => wordFilled(key, vars), has: (key) => typeof word(key) === "string" };
  vm.createContext(ctx);
  const run = (rel) => vm.runInContext(fs.readFileSync(path.join(WEB, rel), "utf8"), ctx, { filename: rel });
  run("shared/safe-markup.js"); // as the pages load it in their <head> (hosArg, hosNum, hosOn; 2026-11-20)
  run("shared/events.js");
  run("shared/friend-pass.js");
  run("shared/reach.js");
  run("shared/block.js"); // Block's words, for the 10c-ii test that blocks a friend
  run("shared/key-card.js");
  run("shared/strict-json.js");
  run("shared/key-store.js");
  if (opts.real) run("chat/pq.js");
  run("chat/crypto.js");
  run("chat/chat-dm-store.js");
  run("chat/chat-key-cards.js");
  run("shared/chat-access.js"); // who can read and post (2026-11-02), as web/chat/index.html loads it before app.js
  run("shared/chat-commands.js"); // what a typed command is (2026-12-21), as web/chat/index.html loads it before app.js
  run("shared/message-links.js"); // what in a message is a link (2026-12-22), before app.js the same way
  run("shared/names.js"); // the name rules (2026-12-22), the same way
  for (const rel of MEMBER_SCRIPTS) run(rel); // who is on the server (2026-12-24), before app.js the same way
  run("shared/keys-once.js");
  run("chat/app.js");
  run("chat/chat-my-name.js"); // who I am here, and what a command does
  vm.runInContext(fs.readFileSync(path.join(__dirname, "key-pins-shim.js"), "utf8"), ctx, { filename: "key-pins-shim.js" }); // stand-in keys pinned as checked cards (key cards, 2026-10-22)
  run("chat/chat-dms.js");
  for (const name of ["updateStats", "renderServerList", "renderGroupList", "hosIcon", "playNotificationChime", "renderPresenceSidebarForActiveContext", "roleBadge", "isBlocked", "generateIdenticon", "switchSidebarTab", "renderChannelList", "isMobile"]) {
    if (typeof ctx[name] !== "function") ctx[name] = () => "";
  }
  ctx.notifyNewMessage = (...args) => { notified.push(args); };
  // A message I write waits in chat-outbox.js for its answer (web/chat/index.html loads it before
  // chat-social.js). Only for the tests that write messages: with it the pass sweep paces itself
  // through the outbox's timers, which the older tests here hold still.
  if (opts.outbox) run("chat/chat-outbox.js");
  run("chat/chat-social.js");
  run("chat/chat-privacy.js");
  // Record what is drawn into the message area (system lines and the refusal offer).
  ctx.appendMessage = (el) => { appended.push(el); };
  // The stand-in primitives (see the top of this file).
  const key = await globalThis.crypto.subtle.generateKey({ name: "AES-GCM", length: 256 }, false, ["encrypt", "decrypt"]);
  ctx.getDmStoreKey = async () => key;
  ctx.pqAudience = () => (opts.real ? opts.real.server : AUD);
  if (!opts.real) {
  ctx.pqSignMessage = async (_secret, bytes) => new Uint8Array(bytes);
  ctx.pqVerifyMessage = async (_pk, bytes, sig) => Buffer.from(bytes).equals(Buffer.from(sig));
  ctx.pqDmSeal = async (pub, plaintext) => ({ ek_ct_b64: b64(pub), nonce_b64: "AAAA", ct_b64: b64(plaintext) });
  ctx.pqDmOpen = async (_secret, ek, _nonce, ct) => (unb64(ek) === MY_KYBER ? unb64(ct) : null);
  vm.runInContext(`(s, me) => {
    ws = s; myKey = me; myName = 'Me_1';
    myDilithiumPublicHex = me; myDilithiumSecret = new Uint8Array(4);
    myKyberPublicBase64 = '${MY_KYBER}'; myKyberSecret = new Uint8Array(4);
  }`, ctx)(fakeSocket(), ME);
  } else {
    vm.runInContext("(m, s) => { _pqMod = m; ws = s; myName = 'Me_1'; }", ctx)(await loadNoble(), fakeSocket());
    vm.runInContext(`myIdentity = { seed32: new Uint8Array(32).fill(${Number(opts.real.seed)}) };`, ctx);
    assert.ok(await vm.runInContext("attachPqIdentity", ctx)(), "the page's own identity");
    vm.runInContext("myKey = myDilithiumPublicHex", ctx);
    ctx.getPeerEcdhPublic = (key) => (opts.real.people.find(([k]) => k === key) || [])[2] || null;
  }
  const sock = vm.runInContext("ws", ctx);
  const handle = (msg) => vm.runInContext("handleMessage", ctx)(msg);
  // The relay's challenge names the server; the member list carries names and DM keys.
  await handle({ type: "identify_challenge", nonce: "ab", server_did: SERVER });
  const store = vm.runInContext("hosDmStore", ctx);
  assert.ok(await store.init(vm.runInContext("myKey", ctx), "localhost"), "the store loads");
  const users = (opts.real ? opts.real.people : [[ANN, "Ann"], [BEN, "Ben"], [CY, "Cy"]]).map(([k, name, kyber]) => ({ public_key: k, name, role: "", kyber_public: kyber || kyberOf(k) }));
  await handle(membersTold(ctx, users));
  await settle();
  sock.sent.length = 0;
  appended.length = 0;
  const fn = (name) => vm.runInContext(name, ctx);
  return { ctx, sock, store, appended, notified, handle, fn };
}

// Everything readable in a recorded element and its children.
function textOf(el) {
  if (!el) return "";
  const own = [el.textContent, typeof el.innerHTML === "string" ? el.innerHTML : ""].filter((s) => typeof s === "string").join(" ");
  return [own, ...(el.children || []).map(textOf)].join(" ");
}
function findButton(el, label) {
  if (!el) return null;
  if (el.tag === "button" && el.textContent === label) return el;
  for (const c of el.children || []) { const b = findButton(c, label); if (b) return b; }
  return null;
}

// What a sealed dm_put carries (the stand-in seal is base64 of the plaintext).
function opened(put) {
  const env = JSON.parse(put.content);
  return { sealedTo: unb64(env.ek_ct_b64), plain: unb64(env.ct_b64) };
}

// A DM as a sender's client seals it to me (signed with the stand-in signer).
function dmEnvelope(from, text, ts = 1760000000000) {
  const sig = b64(`hum/dm/v2\n${from}\n${ME}\n${ts}\n${text}`);
  const inner = JSON.stringify({ v: 2, from, to: ME, ts, text, sig });
  return JSON.stringify({ v: 2, ek_ct_b64: b64(MY_KYBER), nonce_b64: "AAAA", ct_b64: b64(inner) });
}
// My choice for `peer` (10n), as one arriving from my other device sets it: no note is queued here.
function chose(store, peer, may, at = 1) {
  assert.ok(store.applyChoiceNote(peer, may, at) || store.choiceMay(peer) === may, `the choice for ${peer.slice(0, 4)} is ${may}`);
}
// A pass `issuer` gave `grantee` at the server address `aud` (the stand-in signature is the signed words).
function passFrom(issuer, grantee = ME, aud = AUD, serial = "0123456789abcdef0123456789abcdef", may = "give,invite,message,voice_message") {
  return fp.friendPassJson(aud, serial, may, b64(fp.friendPassPreimage(aud, issuer, grantee, serial, may)));
}
// The same pass with its server address changed after it was signed.
function moved(pass) {
  return JSON.stringify({ ...JSON.parse(pass), aud: "elsewhere.example" });
}
// A contact request from `from` claiming `name`, carrying `pass`.
function requestEnvelope(from, name, pass, ts) {
  return dmEnvelope(from, reach.contactRequestText(name, pass), ts);
}
/** Passes on record, without their dates (block-web.test.js looks at those). */
const undated = (passes) => passes.map(({ serial, may }) => ({ serial, may }));


test("the buckets match and a request is the marker and a pass", async () => {
  const rust = fs.readFileSync(path.join(ROOT, "src", "net", "dm_pq.rs"), "utf8");
  const m = rust.match(/DM_PAD_BUCKETS:\s*\[usize;\s*\d+\]\s*=\s*\[([^\]]+)\]/);
  assert.ok(m, "src/net/dm_pq.rs still declares DM_PAD_BUCKETS");
  const rustBuckets = m[1].split(",").map((s) => Number(s.trim()));
  const { ctx } = await loadChat();
  const webBuckets = Array.from(vm.runInContext("DM_PAD_BUCKETS", ctx));
  assert.deepEqual(webBuckets, rustBuckets, "web and native pad to the same buckets");
  // Every other copy of the list (the organisation door's D6, 2026-12-09: five copies and the test
  // list). Seen red 2026-12-09 with web/shared/mine-tasks.js left at five buckets: "web/shared/mine-tasks.js
  // pads to the same buckets as dm_pq.rs".
  for (const [rel, re] of [
    ["web/shared/org-engine.js", /const bucket = \[([^\]]+)\]/],
    ["web/shared/mine-tasks.js", /DM_PAD_BUCKETS = \[([^\]]+)\]/],
    ["scripts/lib/sealed-dm.js", /DM_PAD_BUCKETS = Object\.freeze\(\[([^\]]+)\]/],
    ["scripts/tests/dm-padding-web.test.js", /const BUCKETS = \[([^\]]+)\]/],
  ]) {
    const hit = fs.readFileSync(path.join(ROOT, ...rel.split("/")), "utf8").match(re);
    assert.ok(hit, `${rel} still declares its bucket list`);
    assert.deepEqual(hit[1].split(",").map((s) => Number(s.trim())), rustBuckets, `${rel} pads to the same buckets as dm_pq.rs`);
  }

  // The request's words (10c as amended): the marker, then {name, pass}.
  assert.equal(reach.CONTACT_REQUEST_MARKER, "[[hum:contact-request:v1]]");
  const pass = passFrom(ME, ANN);
  for (const name of ["A", "Me_1", "x".repeat(24), "a-b_C9", "café", "小明"]) {
    const text = reach.contactRequestText(name, pass);
    assert.ok(text.startsWith("[[hum:contact-request:v1]]{"), "the marker, then the JSON");
    assert.deepEqual(JSON.parse(text.slice(reach.CONTACT_REQUEST_MARKER.length)), { name, pass }, "a name and a pass, nothing else");
    assert.ok(reach.isContactRequestText(text));
    assert.deepEqual(reach.contactRequestParse(text), { name, pass });
  }
  for (const bad of ["", "two words", "x".repeat(25), "Аnn", "a.b", "http://x", null]) {
    assert.equal(reach.contactRequestText(bad, pass), null, `"${bad}" is not a registered-name word`);
  }
  assert.equal(reach.contactRequestText("Ann", ""), null, "no pass, no request");
  assert.equal(reach.contactRequestParse("hello"), null, "plain text is not a request");
  assert.equal(reach.contactRequestParse("[[hum:contact-request:v1]]{\"name\":\"Ann\"}"), null, "a request without a pass is not one");
  assert.equal(reach.contactRequestParse("[[hum:contact-request:v1]]not json"), null);
  assert.ok(reach.isContactRequestText("[[hum:contact-request:v1]]not json"), "but it is still kept out of the conversation");

  // The five audiences (10c).
  const who = (passMay, sharesGroup) => ({ passMay, sharesGroup });
  const table = [
    ["nobody", who("call,message", true), false],
    ["chosen", who(null, true), false],
    ["chosen", who("give,invite,message,voice_message", false), false], // a pass without call
    ["chosen", who("call,invite,message", false), true],
    ["friends", who(null, true), false],
    ["friends", who("invite,message", false), true],
    ["groups", who(null, false), false],
    ["groups", who(null, true), true],
    ["groups", who("message", false), true],
    ["anyone", who(null, false), true],
    ["everyone", who("call", true), false], // an unknown word reaches no one
  ];
  for (const [audience, w, want] of table) {
    assert.equal(reach.reachAllows(audience, "call", w), want, `${audience} ${JSON.stringify(w)}`);
  }
  assert.deepEqual(reach.reachSettingsFrom(null), { message: "friends", voice_message: "friends", call: "chosen", give: "friends", name: "friends" }, "the safe defaults");
  assert.deepEqual(reach.reachSettingsFrom({ message: "anyone", call: "sometimes", name: "groups" }), { message: "anyone", voice_message: "friends", call: "chosen", give: "friends", name: "friends" });
  assert.deepEqual(reach.REACH_AUDIENCES.filter((a) => reach.reachSetFrame({ name: a })), ["nobody", "friends", "anyone"], "a name is for nobody, for friends or for everybody");
  assert.ok(reach.reachSetFrame({ voice_message: "anyone" }), "voice messages are a kind the relay takes");
  assert.equal(reach.reachSetFrame({ message: "anyone", bogus: "friends" }), null, "an unknown kind refuses the whole set");
  assert.equal(reach.reachSetFrame({ message: "everyone" }), null, "an unknown audience refuses the whole set");
  assert.equal(reach.reachSetFrame({}), null);
});

test("reach_settings drives what the Safety page shows", async () => {
  const { store, handle, fn } = await loadChat();
  const model = fn("safetyModel");
  const html = fn("safetyPanelHtml");

  let m = model();
  assert.equal(m.known, false);
  assert.deepEqual(m.rows.map((r) => [r.kind, r.label, r.audience, r.disabled]), [
    ["message", "Messages", "friends", true], ["voice_message", "Voice messages", "friends", true], ["call", "Calls", "chosen", true],
    ["give", "Gifts", "friends", true], ["name", "Your name in the world", "friends", true],
  ], "before the relay speaks: the safe defaults, not changeable, voice messages the second row (2026-12-08)");
  assert.ok(html(m).includes("Waiting for this server"), "and the page says why");

  await handle({ type: "reach_settings", settings: { message: "anyone", voice_message: "groups", call: "friends", give: "nobody", name: "anyone" } });
  m = model();
  assert.equal(m.known, true);
  assert.deepEqual(m.rows.map((r) => [r.kind, r.audience, r.disabled]), [
    ["message", "anyone", false], ["voice_message", "groups", false], ["call", "friends", false], ["give", "nobody", false], ["name", "anyone", false],
  ], "the relay's word is what the rows show");
  for (const r of m.rows) {
    const name = r.kind === "name";
    assert.equal(r.explain, reach.reachExplain(r.kind, r.audience) + (name ? " Chat always shows your name. Somebody who knows how you look may still know that it is you." : ""), "each row explains its choice");
    assert.deepEqual(r.options.map((o) => o.label), name ? ["Nobody", "Friends", "Anyone"] : ["Nobody", "People I choose", "Friends", "Friends and people in my groups", "Anyone"]);
  }
  const page = html(m);
  assert.ok(!page.includes("Waiting for this server"));
  const rowHtml = (kind) => page.slice(page.indexOf(`data-kind="${kind}"`), page.indexOf("</select>", page.indexOf(`data-kind="${kind}"`)));
  assert.ok(rowHtml("message").includes('<option value="anyone" selected>'), "Messages shows Anyone");
  assert.ok(rowHtml("voice_message").includes('<option value="groups" selected>'), "Voice messages shows Friends and people in my groups");
  assert.ok(rowHtml("call").includes('<option value="friends" selected>'), "Calls shows Friends");
  assert.ok(rowHtml("give").includes('<option value="nobody" selected>'), "Gifts shows Nobody");
  assert.ok(!rowHtml("message").includes(" disabled"), "and they can be changed");
  assert.ok(page.includes(reach.REACH_TICKS_UNUSED), "the People I choose list says no row uses it");

  // The list is the friends I gave a pass, each with my choice for them (10n): Ann's includes
  // call, Ben has the defaults (no choice made).
  chose(store, ANN, "call,give,invite,message,voice_message");
  store.recordPassSent(ANN, "aa".repeat(16), "call,give,invite,message,voice_message");
  store.recordPassSent(BEN, "bb".repeat(16), "give,invite,message,voice_message");
  m = model();
  assert.deepEqual(m.chosen.map((c) => [c.name, c.ticks.call]), [["Ann", true], ["Ben", false]]);
  assert.ok(/data-tick-key="[0-9a-f]+" data-tick-kind="call"[^>]* checked/.test(html(m)), "a ticked Call is drawn ticked");
});

test("a changed row sends reach_set with only that kind, and shows the answer", async () => {
  const { sock, handle, fn } = await loadChat();
  const choose = fn("chooseReachAudience");
  assert.equal(choose("call", "friends"), false, "nothing is sent before the relay has said what the settings are");
  assert.equal(sock.sent.length, 0);

  await handle({ type: "reach_settings", settings: { message: "friends", call: "chosen", give: "friends" } });
  assert.equal(choose("call", "friends"), true);
  assert.deepEqual(sock.sent, [{ type: "reach_set", settings: { call: "friends" } }], "the exact 10c frame, one kind");
  let row = fn("safetyModel")().rows.find((r) => r.kind === "call");
  assert.deepEqual([row.audience, row.saving], ["friends", true], "the row shows the choice while it is saved");

  await handle({ type: "reach_settings", settings: { message: "friends", call: "friends", give: "friends" } });
  row = fn("safetyModel")().rows.find((r) => r.kind === "call");
  assert.deepEqual([row.audience, row.saving], ["friends", false], "then the relay's answer");

  assert.equal(choose("call", "everyone"), false, "an unknown audience is not sent");
  assert.equal(choose("voice", "anyone"), false, "nor an unknown kind");
  assert.equal(sock.sent.length, 1);
});

// THE CONTACT REQUEST GOES BY ITSELF (operator, 2026-12-20: "it seems silly to have this extra
// step. Obviously I want to send the request."; docs/design/blocking-and-safe-mode.md 10c,
// "Changed 2026-12-20"). The desktop app's src/gui/pages/chat/reach_tests.rs holds the same four
// cases. Red first, 2026-12-20: each was run against web/ as at HEAD 339e71ef2 (a copy named by
// HOS_WEB_DIR, this file as it is now) and failed at the assertion its comment names.

/** The contact requests the page sent to `to`. */
function requestsTo(sock, to) {
  return sock.sent.filter((m) => m.type === "dm_put" && m.to === to && m.contact_request === true);
}
/** The relay's word that `to`'s gate turned away one of my puts (a message, a follow notice, a pass). */
async function refusedBy(t, to) {
  await t.handle({ type: "reach_refused", kind: "message", to });
  await settle();
}
let writeClock = 1760000100000;
/**
 * Write `words` to `to` as the chat page does (crypto.js pqBuildDmPuts, then chat-outbox.js keepDm
 * and flush), and have their gate turn it away: `reach_refused`, then `dm_put_refused` (reach) for
 * the message's put.
 */
async function writeRefused(t, to, words) {
  writeClock += 10000;
  const built = await t.fn("pqBuildDmPuts")(words, to, writeClock);
  assert.ok(built, "the message is sealed");
  const outbox = t.fn("hosOutbox");
  assert.equal(await outbox.keepDm(to, built), true, "kept in the outbox");
  outbox.flush((frame) => t.sock.send(frame), { now: writeClock });
  const put = t.sock.sent.filter((m) => m.type === "dm_put" && m.to === to && typeof m.ref === "string" && !m.contact_request).pop();
  assert.ok(put, "the message went to them");
  answeredRefs.add(put.ref); // answered here, so answerPuts leaves it
  await refusedBy(t, to);
  await t.handle({ type: "dm_put_refused", ref: put.ref, reason: "reach" });
  await settle();
  return put;
}
/** The refusal notices drawn for the person called `name`. */
function noticesFor(appended, name) {
  return appended.filter((el) => el.className === "message system reach-refused" && textOf(el).includes(`Not delivered to ${name}.`));
}
/** How many buttons an element holds, itself included. */
function buttonsIn(el) {
  if (!el) return 0;
  return (el.tag === "button" ? 1 : 0) + (el.children || []).reduce((n, c) => n + buttonsIn(c), 0);
}

// Following a gated person: Ben follows me and his gate is the safe default (Friends, and I hold
// no pass from him), so Follow back sends my follow notice and my pass and his gate turns both
// away. The request waits for the pass's answer (one put on its way per person, 10m R6), then
// goes, once. Cy, followed with no follow from him (the member list's menu, /follow, a friend
// code), gets his the moment his gate turns the follow away.
// Seen red: "Follow back toward a gated person sends one contact request" (0 !== 1).
test("following a gated person sends exactly one contact request, by itself", async () => {
  const t = await loadChat({ outbox: true });
  const { sock, store, fn } = t;
  store.setFollower(BEN, true);
  vm.runInContext("(k) => { myFollowers.add(k); }", t.ctx)(BEN);
  await fn("setFollowLocal")(BEN, true);
  await settle();
  const pass = sock.sent.find((m) => m.type === "dm_put" && m.to === BEN && typeof m.ref === "string");
  assert.ok(pass, "Follow back sends my pass");
  assert.equal(requestsTo(sock, BEN).length, 0, "nothing is asked before his gate says no");
  await refusedBy(t, BEN); // the follow notice
  await refusedBy(t, BEN); // the pass
  assert.equal(requestsTo(sock, BEN).length, 0, "not while my pass waits for its answer (10m R6)");
  answeredRefs.add(pass.ref);
  await t.handle({ type: "dm_put_refused", ref: pass.ref, reason: "reach" });
  await settle();
  assert.equal(requestsTo(sock, BEN).length, 1, "Follow back toward a gated person sends one contact request");
  await refusedBy(t, BEN);
  await refusedBy(t, BEN);
  assert.equal(requestsTo(sock, BEN).length, 1, "and no second");

  await fn("setFollowLocal")(CY, true);
  await settle();
  assert.equal(requestsTo(sock, CY).length, 0, "following Cy sends his follow notice, no request yet");
  await refusedBy(t, CY);
  assert.equal(requestsTo(sock, CY).length, 1, "his gate turned the follow away: one contact request, at once");
  await refusedBy(t, CY);
  assert.equal(requestsTo(sock, CY).length, 1, "and only one");
});

// A refused message sends one request with nothing pressed; a second refused message sends none
// while it waits for the server's answer, a third none once the server took it, and a Follow after
// them none either. The notice says the request went, once a minute, in en.json's words.
// Seen red: "a refused message sends one contact request" (0 !== 1).
test("a refused message sends one contact request, and a second refused message sends none", async () => {
  const t = await loadChat({ outbox: true });
  const { sock, appended, fn } = t;
  await writeRefused(t, BEN, "hello, are you the Ben from the garden?");
  assert.equal(requestsTo(sock, BEN).length, 1, "a refused message sends one contact request");
  const notices = noticesFor(appended, "Ben");
  assert.equal(notices.length, 1, "and the notice says so");
  assert.equal(textOf(notices[0]).trim(), wordFilled("chat.reach.request_sent", { name: "Ben" }), "in the words both apps read");
  await writeRefused(t, BEN, "it's Ann");
  assert.equal(requestsTo(sock, BEN).length, 1, "a second refused message sends none while the first request waits");
  await answerPuts(t); // the server takes the request
  await writeRefused(t, BEN, "talk soon");
  assert.equal(requestsTo(sock, BEN).length, 1, "nor once the server took it");
  await fn("setFollowLocal")(BEN, true);
  await settle();
  await refusedBy(t, BEN);
  assert.equal(requestsTo(sock, BEN).length, 1, "nor a Follow after the messages");
  assert.equal(noticesFor(appended, "Ben").length, 1, "and the notice shows once a minute, not at every refusal");
});

// Not taking requests (only "Nobody" refuses a contact request; the relay marks it
// `request: true`): it says so, once, the notice drawn earlier says so too, and nothing sends
// another: not a second message, not a Follow.
// Seen red: "the first refused message sends one" (0 !== 1).
test("not taking requests sends none", async () => {
  const t = await loadChat({ outbox: true });
  const { sock, appended, fn } = t;
  await writeRefused(t, BEN, "hello");
  assert.equal(requestsTo(sock, BEN).length, 1, "the first refused message sends one");
  const asked = requestsTo(sock, BEN)[0];
  await t.handle({ type: "reach_refused", kind: "message", to: BEN, request: true });
  answeredRefs.add(asked.ref);
  await t.handle({ type: "dm_put_refused", ref: asked.ref, reason: "reach" });
  await settle();
  const notTaking = wordFilled("chat.reach.not_taking_requests", { name: "Ben" });
  assert.equal(appended.filter((el) => textOf(el).includes(notTaking) && el.className !== "message system reach-refused").length, 1, "it says he is not taking requests, once");
  assert.ok(noticesFor(appended, "Ben").every((el) => textOf(el).trim() === notTaking), "and the notice drawn earlier says so too");
  await t.handle({ type: "reach_refused", kind: "message", to: BEN, request: true });
  await writeRefused(t, BEN, "hello again");
  assert.equal(requestsTo(sock, BEN).length, 1, "a second refused message sends none");
  await fn("setFollowLocal")(BEN, true);
  await settle();
  await refusedBy(t, BEN);
  assert.equal(requestsTo(sock, BEN).length, 1, "nor a Follow");
  assert.equal(appended.filter((el) => textOf(el).includes(notTaking) && el.className !== "message system reach-refused").length, 1, "and it was said once");
});

// The notice holds no button in any state: nothing of mine behind the refusal (no request goes,
// and it says the next message sends one), a request sent, not taking requests, a voice message.
// Seen red: "no button in the notice" (1 !== 0): the Send request button.
test("the notice holds no button, in any state", async () => {
  const t = await loadChat({ outbox: true });
  const { appended, handle } = t;
  await handle({ type: "reach_refused", kind: "message", to: CY });
  await settle();
  const cy = noticesFor(appended, "Cy");
  assert.equal(cy.length, 1, "a notice for Cy");
  assert.equal(buttonsIn(cy[0]), 0, "no button in the notice");
  assert.equal(requestsTo(t.sock, CY).length, 0, "nothing of mine was behind it, so no request went");
  assert.equal(textOf(cy[0]).trim(), wordFilled("chat.reach.refused", { name: "Cy" }), "it says his next message sends one");

  await writeRefused(t, BEN, "hello");
  const ben = noticesFor(appended, "Ben");
  assert.equal(ben.length, 1, "a notice for Ben, his request sent");
  assert.equal(buttonsIn(ben[0]), 0, "no button with a request sent");
  await handle({ type: "reach_refused", kind: "message", to: BEN, request: true });
  assert.equal(buttonsIn(ben[0]), 0, "nor once he is not taking requests");

  await handle({ type: "reach_refused", kind: "voice_message", to: ANN });
  const voice = appended.filter((el) => textOf(el).includes(word("voice_note.refused")));
  assert.equal(voice.length, 1, "a refused voice message has its own line");
  assert.equal(buttonsIn(voice[0]), 0, "with no button either");
});

// A refused contact request (only "Nobody" refuses one; the relay marks it `request: true`,
// 2026-10-10) says they are not taking requests, once, and no request goes to them again. Seen red
// with the `request` branch taken out of onReachRefused: "says they are not taking requests".
test("a refused contact request says they are not taking requests, and none goes again", async () => {
  const { appended, handle } = await loadChat();
  const notTaking = wordFilled("chat.reach.not_taking_requests", { name: "Cy" });
  await handle({ type: "reach_refused", kind: "message", to: CY, request: true });
  const said = appended.filter((el) => textOf(el).includes(notTaking));
  assert.equal(said.length, 1, "says they are not taking requests");
  assert.ok(textOf(said[0]).includes("Not delivered to Cy."), "and who it did not reach");
  await handle({ type: "reach_refused", kind: "message", to: CY, request: true });
  assert.equal(appended.filter((el) => textOf(el).includes(notTaking)).length, 1, "once");
  await handle({ type: "reach_refused", kind: "message", to: CY });
  assert.ok(!appended.some((el) => textOf(el).includes(wordFilled("chat.reach.refused", { name: "Cy" }))), "and a later refused message draws no new notice");
});

test("a contact request goes out as a signed DM, flagged, carrying my name and my pass for them", async () => {
  const t = await loadChat();
  const { sock, store, fn } = t;
  assert.equal(await fn("sendContactRequest")(ANN), true);
  // The self-copy follows once the server took the request (10l).
  assert.equal(sock.sent.filter((m) => m.type === "dm_put" && m.to === ME).length, 0, "no self-copy before the server's answer");
  await answerPuts(t);
  const puts = sock.sent.filter((m) => m.type === "dm_put");
  const toAnn = puts.filter((m) => m.to === ANN);
  const toMe = puts.filter((m) => m.to === ME);
  assert.equal(toAnn.length, 1, "one deposit for them");
  assert.equal(toMe.length, 1, "and the self-copy, which tells my other devices");
  const put = toAnn[0];
  assert.equal(put.contact_request, true, "flagged");
  assert.ok(!("friend_cert" in put), "I hold no pass from them to present");
  assert.ok(!("contact_request" in toMe[0]), "the self-copy is not flagged");

  const { sealedTo, plain } = opened(put);
  assert.equal(sealedTo, kyberOf(ANN), "sealed to their DM key");
  const webBuckets = Array.from(vm.runInContext("DM_PAD_BUCKETS", (await loadChat()).ctx));
  const inner = JSON.parse(plain);
  // The ordinary padding (crypto.js pqBuildDmPuts): a pad field fills it to just under a bucket.
  assert.equal(typeof inner.pad, "string", "padded like any DM");
  assert.ok(webBuckets.some((size) => plain.length <= size && plain.length > size - 12), "to just under a bucket");
  assert.deepEqual([inner.v, inner.from, inner.to], [2, ME, ANN], "an ordinary v2 inner payload");
  assert.equal(unb64(inner.sig), `hum/dm/v2\n${ME}\n${ANN}\n${inner.ts}\n${inner.text}`, "signed by me, as every DM is");
  const req = reach.contactRequestParse(inner.text);
  assert.ok(req, "its text is a contact request");
  assert.equal(req.name, "Me_1", "my registered name");
  const pass = fp.friendPassParse(req.pass);
  assert.ok(pass, "and a v2 pass");
  assert.equal(pass.may, "give,invite,message,voice_message", "with the default may: no calls");
  assert.equal(unb64(pass.sig), fp.friendPassPreimage(AUD, ME, ANN, pass.serial, pass.may), "given by me to them for the address this page opened");

  assert.deepEqual(undated(store.certsSent[ANN]), [{ serial: pass.serial, may: pass.may }], "they now hold my pass, so their reply gets in");
  assert.ok(store.following.has(ANN), "and I follow them, so their Accept completes the friendship");
});

// BUG-748: two people who follow each other are friends, whichever follow or request came first. The
// desktop app's twins: a_request_from_somebody_i_follow_completes and
// following_somebody_who_asked_is_accepting in src/engine/reach.rs.
test("a contact request from somebody I follow makes us friends, with nothing to accept", async () => {
  const t = await loadChat();
  const { sock, store, appended, handle, fn } = t;
  await fn("setFollowLocal")(ANN, true);
  await refusedBy(t, ANN);
  assert.equal(requestsTo(sock, ANN).length, 1, "her gate turned my follow away, so my request went");
  await answerPuts(t);
  sock.sent.length = appended.length = 0;
  const hers = passFrom(ANN);
  await handle({ type: "dm_new", id: 1, content: requestEnvelope(ANN, "Ann", hers) });
  await settle();
  assert.deepEqual(store.contactRequestList(), [], "nothing is listed to accept");
  assert.ok(store.followers.has(ANN) && store.certFor(ANN) === hers, "her request is her follow, and its pass is kept");
  assert.ok(store.isFriendPeer(ANN), "we are friends");
  assert.ok(appended.map(textOf).join("\n").includes(wordFilled("chat.follow_web.friends_now", { name: "Ann" })), "and it says so");
  assert.equal(sock.sent.filter((m) => m.type === "dm_put" && m.to === ANN).length, 0, "she has my pass already, from my request");

  // Ben, followed while his gate was shut and never asked: my pass goes now, presenting his.
  store.setFollowing(BEN, true);
  await handle({ type: "dm_new", id: 2, content: requestEnvelope(BEN, "Ben", passFrom(BEN)) });
  await settle();
  const [toBen, ...more] = sock.sent.filter((m) => m.type === "dm_put" && m.to === BEN);
  assert.deepEqual([JSON.parse(opened(toBen).plain).text, toBen.friend_cert, more.length], [CTL_FRIEND_CERT, passFrom(BEN), 0]);

  // With the protected setup on my pass would be refused him, so Cy's is listed: its Accept needs the PIN.
  store.setFollowing(CY, true);
  t.ctx.protectedPassAllowed = () => false;
  await handle({ type: "dm_new", id: 3, content: requestEnvelope(CY, "Cy", passFrom(CY)) });
  await settle();
  assert.deepEqual([store.contactRequestList().map((r) => r.key), store.isFriendPeer(CY)], [[CY], false]);
});

test("following somebody whose contact request is listed is accepting it", async () => {
  const { sock, store, handle, fn } = await loadChat();
  const hers = passFrom(ANN);
  await handle({ type: "dm_new", id: 1, content: requestEnvelope(ANN, "Ann", hers) });
  await handle({ type: "dm_new", id: 2, content: dmEnvelope(CY, "hello") });
  await settle();
  assert.deepEqual(store.contactRequestList().map((r) => r.key).sort(), [ANN, CY].sort(), "a stranger's is listed, as before");
  sock.sent.length = 0;
  await fn("setFollowLocal")(ANN, true);
  await settle();
  assert.deepEqual(store.contactRequestList().map((r) => r.key), [CY], "hers is answered");
  assert.ok(store.isFriendPeer(ANN) && store.certFor(ANN) === hers);
  const toAnn = sock.sent.filter((m) => m.type === "dm_put" && m.to === ANN);
  assert.deepEqual(toAnn.map((m) => JSON.parse(opened(m).plain).text), [CTL_FOLLOW, CTL_FRIEND_CERT]);
  assert.ok(toAnn.every((m) => m.friend_cert === hers), "each carries her pass past her gate");
  // Cy only wrote to me: following him asks him, and makes no friend by itself.
  await fn("setFollowLocal")(CY, true);
  await settle();
  assert.ok(!store.isFriendPeer(CY) && store.contactRequestList().length === 1);
});

test("asking somebody whose own request is waiting is accepting it, and no request goes", async () => {
  const t = await loadChat({ outbox: true });
  const { sock, store, handle, fn } = t;
  await handle({ type: "dm_new", id: 1, content: requestEnvelope(ANN, "Ann", passFrom(ANN)) });
  await handle({ type: "dm_new", id: 2, content: requestEnvelope(BEN, "Ben", passFrom(BEN)) });
  await settle();
  sock.sent.length = 0;
  // The card's Add.
  assert.equal(await fn("sendContactRequest")(ANN), false, "no request went, so the card does not say one did");
  await settle();
  assert.ok(store.isFriendPeer(ANN), "both have said yes");
  assert.deepEqual(sock.sent.filter((m) => m.type === "dm_put" && m.to === ANN).map((m) => [JSON.parse(opened(m).plain).text, m.friend_cert]), [[CTL_FOLLOW, passFrom(ANN)], [CTL_FRIEND_CERT, passFrom(ANN)]]);
  // The one that goes by itself when a message is refused.
  await writeRefused(t, BEN, "are you there?");
  await settle();
  assert.deepEqual([requestsTo(sock, ANN).length, requestsTo(sock, BEN).length, store.isFriendPeer(BEN)], [0, 0, true]);
  assert.deepEqual(store.contactRequestList(), []);
});

test("somebody I follow whose request was left waiting is settled once the mailbox is read", async () => {
  const { ctx, sock, store, fn } = await loadChat();
  // As a page before this kept them: followed, and their request listed.
  for (const key of [ANN, BEN, CY]) {
    store.setFollowing(key, true);
    store.addContactRequest({ key, name: key.slice(0, 4), pass: passFrom(key), ts: 1 });
  }
  const DAN = "f6".repeat(32);
  store.addContactRequest({ key: DAN, name: "Dan", pass: passFrom(DAN), ts: 1 });
  store.passChangedElsewhere[CY] = 1; // my other device withdrew my pass to Cy
  ctx.protectedPassAllowed = (key) => key !== BEN; // and the protected setup has not let Ben in
  await fn("sweepFriendPasses")();
  await settle();
  assert.deepEqual([ANN, BEN, CY, DAN].map((k) => store.isFriendPeer(k)), [true, false, false, false]);
  assert.deepEqual(store.contactRequestList().map((r) => r.key).sort(), [BEN, CY, DAN].sort(), "those wait for my own word");
  assert.deepEqual(sock.sent.filter((m) => m.type === "dm_put" && m.to === ANN).map((m) => m.friend_cert), [passFrom(ANN)], "she gets my pass");
});

test("a pass from somebody I follow is their follow too", async () => {
  // Whose request of mine was settled on their side: their follow was turned away long ago, and only their pass comes.
  const { store, handle } = await loadChat();
  store.setFollowing(ANN, true);
  await handle({ type: "dm_new", id: 1, content: controlEnvelope(ANN, CTL_FRIEND_CERT, passFrom(ANN)) });
  await settle();
  assert.ok(store.certFor(ANN) && store.isFriendPeer(ANN), "we are friends, as it says");
});

test("a block on either side: a request, waiting or new, makes no friend", async () => {
  const { sock, store, handle, fn } = await loadChat();
  store.setFollowing(ANN, true);
  await handle({ type: "dm_new", id: 1, content: requestEnvelope(BEN, "Ben", passFrom(BEN)) });
  await settle();
  await fn("blockKey")(ANN);
  await fn("blockKey")(BEN); // his was waiting: it goes with the block
  store.setFollowing(ANN, true); // a follow still standing beside the block
  sock.sent.length = 0;
  await handle({ type: "dm_new", id: 2, content: requestEnvelope(ANN, "Ann", passFrom(ANN)) });
  store.contactRequests[ANN] = { key: ANN, name: "Ann", pass: passFrom(ANN), ts: 1 }; // or one listed before it
  await fn("sweepFriendPasses")();
  await settle();
  assert.deepEqual([store.isFriendPeer(ANN), store.isFriendPeer(BEN), !!store.certFor(ANN)], [false, false, false]);
  assert.ok(!store.contactRequests[BEN], "the block took his request off the list");
  assert.equal(sock.sent.filter((m) => m.type === "dm_put" && (m.to === ANN || m.to === BEN)).length, 0, "and nothing goes to either");
});

test("receiving a request; a DM my settings refuse; Accept and Ignore", async () => {
  const { ctx, sock, store, appended, notified, handle, fn } = await loadChat();
  assert.equal(ctx.peerData && ctx.peerData[BEN] && ctx.peerData[BEN].display_name, "Ben", "window.peerData is the member list app.js keeps");
  await handle({ type: "reach_settings", settings: { message: "friends", call: "chosen", give: "friends" } });
  store.recordPassSent(ANN, "aa".repeat(16), "give,invite,message,voice_message"); // Ann is a friend
  const everything = () => [...appended.map(textOf), ...notified.map((a) => a.join(" ")), JSON.stringify(store.contactRequests), fn("contactRequestsSidebarHtml")(), fn("safetyPanelHtml")(fn("safetyModel")())].join("\n");

  // A refused DM: listed by name, its text nowhere.
  const SECRET = "meet me at the old mill, here is my number";
  await handle({ type: "dm_new", id: 1, content: dmEnvelope(CY, SECRET) });
  await settle();
  assert.deepEqual(store.conversation(CY), [], "the text is not kept");
  assert.deepEqual(store.contactRequestList().map((r) => [r.id, r.key, r.name, r.hasPass]), [[CY, CY, "Cy", false]], "Cy is listed by name");
  assert.ok(!everything().includes("old mill"), "and the text is shown nowhere");
  assert.ok(fn("contactRequestsSidebarHtml")().includes(`data-req-accept="${CY}"`), "the DMs tab lists it with Accept");

  await handle({ type: "dm_new", id: 2, content: dmEnvelope(ANN, "hi from Ann") });
  await settle();
  assert.equal(store.conversation(ANN).length, 1, "a friend's DM is kept as before");

  // Contact requests: the pass must be Ben's, for me, on this server; the name shown is the member list's.
  const bensPass = passFrom(BEN);
  await handle({ type: "dm_new", id: 3, content: requestEnvelope(BEN, "Admin_Team", passFrom(BEN, ANN)) });
  await handle({ type: "dm_new", id: 4, content: requestEnvelope(BEN, "Admin_Team", moved(passFrom(BEN))) });
  await handle({ type: "dm_new", id: 5, content: requestEnvelope(BEN, "Admin_Team", passFrom(ANN)) });
  await settle();
  assert.deepEqual(store.contactRequestList().map((r) => r.key), [CY], "a request whose pass does not check is dropped");
  await handle({ type: "dm_new", id: 6, content: requestEnvelope(BEN, "Admin_Team", bensPass) });
  await settle();
  const ben = store.contactRequestList().find((r) => r.key === BEN);
  assert.ok(ben && ben.hasPass, "a request whose pass checks is listed");
  assert.equal(ben.name, "Ben", "under the member list's name for the signed sender, not the one claimed");
  assert.ok(!everything().includes("Admin_Team"), "the claimed name is shown nowhere");
  assert.deepEqual(store.conversation(BEN), [], "and the request is not a message");
  const STRANGER = "e5".repeat(32);
  await handle({ type: "dm_new", id: 7, content: requestEnvelope(STRANGER, "Admin_Team", passFrom(STRANGER)) });
  await settle();
  assert.equal(store.contactRequestList().find((r) => r.key === STRANGER).name, vm.runInContext("shortKey", ctx)(STRANGER), "someone the member list does not know shows as their short key");
  fn("ignoreContactRequest")(STRANGER);

  // Ignore: gone, nothing sent.
  sock.sent.length = 0;
  fn("ignoreContactRequest")(CY);
  assert.deepEqual(store.contactRequestList().map((r) => r.key), [BEN]);
  assert.equal(sock.sent.length, 0, "Ignore tells no one");

  // Accept: follow back and send my pass, each put presenting Ben's pass to his relay.
  assert.equal(await fn("acceptContactRequest")(BEN), true);
  await settle();
  const toBen = sock.sent.filter((m) => m.type === "dm_put" && m.to === BEN);
  const texts = toBen.map((m) => JSON.parse(opened(m).plain).text);
  assert.ok(texts.includes(CTL_FOLLOW), "Accept follows them back");
  assert.ok(texts.includes(CTL_FRIEND_CERT), "and gives them my pass");
  for (const m of toBen) assert.equal(m.friend_cert, bensPass, "each reply carries the pass Ben's request gave me");
  assert.equal(store.certFor(BEN), bensPass);
  await answerPuts({ sock, handle }); // my pass counts as given once the server took it (10l)
  assert.ok(store.certSentTo(BEN));
  assert.deepEqual(store.contactRequestList(), []);

  // My own request, echoed from another of my devices: the pass I gave is recorded.
  const mine = passFrom(ME, CY, AUD, "fedcba9876543210fedcba9876543210");
  const echo = JSON.stringify({ v: 2, ek_ct_b64: b64(MY_KYBER), nonce_b64: "AAAA", ct_b64: b64(JSON.stringify({
    v: 2, from: ME, to: CY, ts: 5, text: reach.contactRequestText("Me_1", mine),
    sig: b64(`hum/dm/v2\n${ME}\n${CY}\n5\n${reach.contactRequestText("Me_1", mine)}`),
  })) });
  await handle({ type: "dm_new", id: 8, content: echo });
  await settle();
  assert.deepEqual(undated(store.certsSent[CY]), [{ serial: "fedcba9876543210fedcba9876543210", may: "give,invite,message,voice_message" }]);
  assert.ok(store.following.has(CY));
  assert.deepEqual(store.contactRequestList(), [], "and it is not a request to me");

  // "Nobody": not even a request.
  const DAN = "f6".repeat(32);
  await handle({ type: "reach_settings", settings: { message: "nobody", call: "chosen", give: "friends" } });
  await handle({ type: "dm_new", id: 9, content: requestEnvelope(DAN, "Dan", passFrom(DAN)) });
  await handle({ type: "dm_new", id: 10, content: dmEnvelope(DAN, "again") });
  await settle();
  assert.deepEqual(store.contactRequestList(), [], "nobody lists no request");
  assert.deepEqual(store.conversation(DAN), [], "and keeps no text");

  // "Groups": group membership is the server's call (10m R8, 2026-10-10). Someone it let through
  // shares a group as far as this page is concerned, even when this page's own list of groups,
  // loaded on connect, does not show it yet (they joined since). This used to check that list and
  // turn the DM into a request with its text dropped.
  await handle({ type: "reach_settings", settings: { message: "groups", call: "chosen", give: "friends" } });
  ctx._p2pGroups = [{ group_id: "g1", members: [ME, ANN] }];
  await handle({ type: "dm_new", id: 11, content: dmEnvelope(DAN, "I joined your group this morning") });
  await settle();
  assert.equal(store.conversation(DAN).length, 1, "a DM the server let through under Groups is kept, whatever this page's group list says");
  assert.deepEqual(store.contactRequestList(), [], "and is not made a request");

  // "Anyone": a stranger's DM is a message.
  const EVE = "a7".repeat(32);
  await handle({ type: "reach_settings", settings: { message: "anyone", call: "chosen", give: "friends" } });
  await handle({ type: "dm_new", id: 13, content: dmEnvelope(EVE, "hello from Eve") });
  await settle();
  assert.equal(store.conversation(EVE).length, 1, "anyone lets it through");
});

// ── 10c-ii: a tick per friend for Messages, Calls and Gifts ─────────────

// Every mix of ticks, as {message, call, give}.
const TICK_MIXES = [];
for (const message of [false, true]) for (const call of [false, true]) for (const give of [false, true]) TICK_MIXES.push({ message, call, give });
const minus = (a, b) => a.filter((w) => !b.includes(w)).sort();

test("10c-ii: the ticks and the pass they give", () => {
  // A friend with no saved choice: Message and Give, not Call, the same as a new pass (step A).
  assert.deepEqual(reach.REACH_TICK_DEFAULTS, { message: true, call: false, give: true });
  for (const none of [null, undefined, ""]) {
    assert.deepEqual(reach.reachTicksFromMay(none), { message: true, call: false, give: true }, "no pass: the defaults");
  }
  assert.deepEqual(reach.reachMayFromTicks(reach.REACH_TICK_DEFAULTS), fp.FRIEND_PASS_DEFAULT_MAY, "the defaults give the default may");
  assert.deepEqual(reach.reachMayFromTicks({}), fp.FRIEND_PASS_DEFAULT_MAY, "and so does no choice at all");
  assert.deepEqual(reach.reachMayFromTicks(null), fp.FRIEND_PASS_DEFAULT_MAY);
  assert.deepEqual(reach.reachMayFromTicks(reach.reachTicksFromMay(null)), fp.FRIEND_PASS_DEFAULT_MAY);

  for (const t of TICK_MIXES) {
    const words = reach.reachMayFromTicks(t);
    assert.equal(fp.friendPassMay(words), words.join(","), `${JSON.stringify(t)}: a valid pass, in canonical order`);
    assert.deepEqual(reach.reachTicksFromMay(words.join(",")), t, `${JSON.stringify(t)}: the pass reads back as the same ticks`);
  }

  // Unticking Message drops message, invite and voice_message and nothing else.
  for (const t of TICK_MIXES.filter((x) => x.message && (x.call || x.give))) {
    const before = reach.reachMayFromTicks(t);
    const after = reach.reachMayFromTicks({ ...t, message: false });
    assert.deepEqual(minus(before, after), ["invite", "message", "voice_message"], `${JSON.stringify(t)}: unticking Message drops exactly those`);
    assert.deepEqual(minus(after, before), [], "and adds nothing");
  }
  // Ticking Call adds call and nothing else.
  for (const t of TICK_MIXES.filter((x) => !x.call && (x.message || x.give))) {
    const before = reach.reachMayFromTicks(t);
    const after = reach.reachMayFromTicks({ ...t, call: true });
    assert.deepEqual(minus(after, before), ["call"], `${JSON.stringify(t)}: ticking Call adds only call`);
    assert.deepEqual(minus(before, after), [], "and takes nothing away");
  }
  assert.deepEqual(reach.reachMayFromTicks({ message: true, call: true, give: true }), ["call", "give", "invite", "message", "voice_message"]);

  // All three unticked: still a valid pass, `invite` alone (the format refuses an empty may).
  const none = reach.reachMayFromTicks({ message: false, call: false, give: false });
  assert.deepEqual(none, ["invite"], "invite alone");
  assert.equal(fp.friendPassMay(none), "invite", "which the pass format accepts");
  assert.equal(fp.friendPassMay([]), null, "(an empty may it refuses)");
  assert.deepEqual(reach.reachTicksFromMay("invite"), { message: false, call: false, give: false }, "and it reads back as nothing ticked");
  // The edges of the filler: it is there only when nothing else is.
  assert.deepEqual(reach.reachMayFromTicks({ message: false, call: true, give: false }), ["call"]);
  assert.deepEqual(reach.reachMayFromTicks({ message: false, call: false, give: true }), ["give"]);
});

test("10c-ii: the lines above the list, and each row's help sentence", () => {
  assert.equal(reach.REACH_TICKS_NOTE, "These ticks count for a row set to People I choose.");
  const use = reach.reachTicksInUse;
  // The four rows (voice messages since 2026-12-08): the desktop app's own cases in src/net/reach.rs.
  const S = (message, voice_message, call, give) => ({ message, voice_message, call, give });
  // None set to People I choose.
  assert.equal(use(S("friends", "friends", "friends", "friends")), "Not in use now: no row is set to People I choose.");
  assert.equal(use(S("nobody", "nobody", "anyone", "groups")), "Not in use now: no row is set to People I choose.");
  // One: the spec's own example, which is also the safe defaults.
  assert.equal(use(S("friends", "friends", "chosen", "friends")),
    "In use now: Calls. Messages, Voice messages and Gifts are set to Friends, so every friend gets through for those.");
  assert.equal(use(null), use(S("friends", "friends", "chosen", "friends")), "the defaults read as the spec's example");
  assert.equal(use(S("anyone", "friends", "chosen", "friends")),
    "In use now: Calls. Messages are set to Anyone, so anyone gets through for those. Voice messages and Gifts are set to Friends, so every friend gets through for those.");
  assert.equal(use(S("groups", "groups", "chosen", "groups")),
    "In use now: Calls. Messages, Voice messages and Gifts are set to Friends and people in my groups, so every friend and everyone in your groups gets through for those.");
  assert.equal(use(S("nobody", "friends", "chosen", "anyone")),
    "In use now: Calls. Messages are set to Nobody, so no one gets through for those. Voice messages are set to Friends, so every friend gets through for those. Gifts are set to Anyone, so anyone gets through for those.");
  // Two and three.
  assert.equal(use(S("chosen", "nobody", "nobody", "chosen")),
    "In use now: Messages and Gifts. Voice messages and Calls are set to Nobody, so no one gets through for those.");
  assert.equal(use(S("chosen", "chosen", "chosen", "friends")),
    "In use now: Messages, Voice messages and Calls. Gifts are set to Friends, so every friend gets through for those.");
  // All four.
  assert.equal(use(S("chosen", "chosen", "chosen", "chosen")), "In use now: Messages, Voice messages, Calls and Gifts.");

  // Every one of the 625 mixes: each row named once, a chosen one under "In use now", any
  // other beside its audience's name. ("Voice messages" holds "messages", never "Messages".)
  const A = reach.REACH_AUDIENCES;
  // Who gets through a row on each audience: the sentence's end after the row's name.
  const others = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "i18n", "en.json"), "utf8")).reach.others;
  const through = Object.fromEntries(A.map((a) => [a, others[a].replace("{{rows}}", "")]));
  for (const m of A) for (const v of A) for (const c of A) for (const t of A) {
    const s = S(m, v, c, t);
    const line = use(s);
    const ways = reach.REACH_KINDS.filter((k) => k !== "name"); // no tick is about the name
    assert.ok(!line.includes(reach.REACH_KIND_LABELS.name));
    const chosen = ways.filter((k) => s[k] === "chosen");
    if (!chosen.length) { assert.equal(line, reach.REACH_TICKS_UNUSED); continue; }
    const head = line.slice(0, line.indexOf("."));
    for (const k of ways) {
      const label = reach.REACH_KIND_LABELS[k];
      assert.equal(line.split(label).length - 1, 1, `${JSON.stringify(s)}: ${label} named once in "${line}"`);
      assert.equal(head.includes(label), s[k] === "chosen", `${JSON.stringify(s)}: ${label} is in use exactly when chosen`);
    }
    for (const a of new Set(ways.map((k) => s[k]).filter((x) => x !== "chosen"))) {
      assert.ok(line.includes(through[a]), `${JSON.stringify(s)}: says what ${a} lets through`);
    }
  }

  // The rows' help under People I choose names the new list, for all three kinds.
  assert.equal(reach.reachExplain("call", "chosen"), 'Only the friends you tick for Call on your "People I choose" list can call you.');
  assert.equal(reach.reachExplain("give", "chosen"), 'Only the friends you tick for Give on your "People I choose" list can hold something out to you in the game.');
  assert.equal(reach.reachExplain("message", "chosen"),
    'Only the friends you tick for Message on your "People I choose" list can message you. Anyone else can send a contact request that shows you only their name.');
  for (const k of reach.REACH_KINDS) for (const a of reach.REACH_AUDIENCES) {
    assert.ok(!reach.reachExplain(k, a).includes("People who may call me"), "the old list's name is gone");
  }
});

test("10c-ii: a tick re-issues the pass with the new may, then withdraws the old serial", async () => {
  const { sock, store, handle, fn } = await loadChat();
  const OLD = "00112233445566778899aabbccddeeff";
  store.recordPassSent(ANN, OLD, "give,invite,message,voice_message");
  assert.deepEqual(fn("friendTicks")(ANN), { message: true, call: false, give: true }, "a new friend: the defaults");
  const sentPass = () => {
    const put = sock.sent.find((m) => m.type === "dm_put" && m.to === ANN);
    assert.ok(put, "a new pass goes to Ann");
    const inner = JSON.parse(opened(put).plain);
    assert.equal(inner.text, CTL_FRIEND_CERT);
    return { pass: fp.friendPassParse(inner.cert), at: sock.sent.indexOf(put) };
  };
  // Each tick's pass is answered as a relay that stored it answers (10l), so the old one is withdrawn.
  const tick = async (kind, on) => {
    sock.sent.length = 0;
    const sent = await fn("setFriendTick")(ANN, kind, on);
    await answerPuts({ sock, handle });
    return sent;
  };

  // Call ticked: everything she had, plus call; the old serial withdrawn after the new pass went.
  assert.equal(await tick("call", true), true);
  const first = sentPass();
  assert.equal(first.pass.may, "call,give,invite,message,voice_message");
  assert.notEqual(first.pass.serial, OLD, "a new serial");
  const revoked = sock.sent.findIndex((m) => m.type === "cert_revoke" && m.serial === OLD);
  assert.ok(revoked > first.at, "the old serial is withdrawn, after the new pass went");
  assert.deepEqual(undated(store.certsSent[ANN]), [{ serial: first.pass.serial, may: first.pass.may }], "the new pass is the record");
  assert.deepEqual(fn("friendTicks")(ANN), { message: true, call: true, give: true });

  // Message unticked: message, invite and voice_message go, nothing else.
  assert.equal(await tick("message", false), true);
  const second = sentPass();
  assert.equal(second.pass.may, "call,give");
  assert.deepEqual(minus(first.pass.may.split(","), second.pass.may.split(",")), ["invite", "message", "voice_message"]);
  assert.ok(sock.sent.some((m) => m.type === "cert_revoke" && m.serial === first.pass.serial));

  // Down to nothing ticked: a valid pass that carries invite alone.
  assert.equal(await tick("give", false), true);
  assert.equal(sentPass().pass.may, "call");
  assert.equal(await tick("call", false), true);
  const empty = sentPass();
  assert.ok(empty.pass, "still a pass the format accepts");
  assert.equal(empty.pass.may, "invite");
  assert.deepEqual(fn("friendTicks")(ANN), { message: false, call: false, give: false });
  assert.ok(store.certSentTo(ANN), "unticking does not end the friendship");

  // A tick that already stands sends nothing; nothing for someone with no pass, or an unknown kind.
  assert.equal(await tick("call", false), true);
  assert.deepEqual(sock.sent, [], "nothing to change, nothing sent");
  assert.equal(await fn("setFriendTick")(CY, "call", true), false, "only for someone I gave a pass");
  assert.equal(await fn("setFriendTick")(ANN, "voice", true), false, "only the three kinds");

  // Another device of mine still listing a withdrawn serial drops it when the relay confirms.
  store.recordPassSent(ANN, first.pass.serial, first.pass.may);
  await handle({ type: "cert_revoked", to: ME, serial: first.pass.serial });
  assert.deepEqual(store.certsSent[ANN].map((p) => p.serial), [empty.pass.serial]);
});

test("10c-ii: Unfollow and Block clear the choice; a friendship begun again starts from the defaults", async () => {
  const { ctx, sock, store, fn, handle } = await loadChat();
  const answer = () => answerPuts({ sock, handle }); // the relay took the pass (10l)
  const befriend = vm.runInContext(`(k) => {
    myFollowers.add(k); myFollowing.add(k);
    hosDmStore.setFollower(k, true); hosDmStore.setFollowing(k, true);
  }`, ctx);
  const passTo = (peer) => {
    const put = [...sock.sent].reverse().find((m) => m.type === "dm_put" && m.to === peer && JSON.parse(opened(m).plain).text === CTL_FRIEND_CERT);
    return put ? fp.friendPassParse(JSON.parse(opened(put).plain).cert) : null;
  };
  const chosenKeys = () => fn("safetyModel")().chosen.map((c) => c.key);
  const custom = async () => {
    await answer();
    assert.equal(await fn("setFriendTick")(ANN, "call", true), true);
    await answer();
    assert.equal(await fn("setFriendTick")(ANN, "give", false), true);
    await answer();
    assert.deepEqual(fn("friendTicks")(ANN), { message: true, call: true, give: false }, "a choice of my own");
  };

  // Unfollow.
  befriend(ANN);
  store.recordPassSent(ANN, "aa".repeat(16), "give,invite,message,voice_message");
  await custom();
  const chosenSerial = store.certsSent[ANN][0].serial;
  sock.sent.length = 0;
  await fn("setFollowLocal")(ANN, false);
  assert.ok(sock.sent.some((m) => m.type === "cert_revoke" && m.serial === chosenSerial), "Unfollow withdraws the pass that held the choice");
  assert.equal(store.passMayTo(ANN), null, "no pass to her stands");
  assert.ok(!chosenKeys().includes(ANN), "she leaves the People I choose list");
  assert.deepEqual(fn("friendTicks")(ANN), reach.REACH_TICK_DEFAULTS, "and her choice is cleared");
  // Following again (she still follows me): the new pass carries the defaults, not the old choice.
  sock.sent.length = 0;
  await fn("setFollowLocal")(ANN, true);
  await settle();
  assert.equal(passTo(ANN).may, "give,invite,message,voice_message", "a friendship begun again starts from the defaults");
  assert.deepEqual(fn("friendTicks")(ANN), { message: true, call: false, give: true });

  // Block.
  await custom();
  const blockedSerial = store.certsSent[ANN][0].serial;
  sock.sent.length = 0;
  assert.equal(await fn("blockKey")(ANN), true);
  await settle();
  assert.ok(sock.sent.some((m) => m.type === "cert_revoke" && m.serial === blockedSerial), "Block withdraws the pass that held the choice");
  assert.equal(store.passMayTo(ANN), null);
  assert.ok(!chosenKeys().includes(ANN), "she leaves the list");
  assert.deepEqual(fn("friendTicks")(ANN), reach.REACH_TICK_DEFAULTS, "and her choice is cleared");
  assert.equal(await fn("unblockKey")(ANN), true);
  await settle();
  assert.equal(store.certSentTo(ANN), false, "Unblock gives no pass by itself");
  sock.sent.length = 0;
  await fn("setFollowLocal")(ANN, true);
  await settle();
  assert.equal(passTo(ANN).may, "give,invite,message,voice_message", "following again after Unblock starts from the defaults");
});

test("10c-ii: Settings > Safety > People I choose, each friend once with three ticks", async () => {
  const { ctx, sock, store, handle, fn } = await loadChat();
  // A Safety card that keeps its HTML and answers for the tick boxes drawn in it, so the
  // page's own handlers can be pressed.
  const card = { innerHTML: "", boxes: [] };
  card.querySelector = () => null;
  card.querySelectorAll = (sel) => {
    if (sel !== "input[data-tick-key]") return [];
    card.boxes = [...card.innerHTML.matchAll(/<input type="checkbox" data-tick-key="([^"]+)" data-tick-kind="([^"]+)"[^>]*>/g)]
      .map((m) => ({ dataset: { tickKey: m[1], tickKind: m[2] }, checked: / checked\b/.test(m[0]), disabled: / disabled\b/.test(m[0]), onchange: null }));
    return card.boxes;
  };
  const overlay = { classList: { contains: () => true, add() {}, remove() {} } };
  ctx.document = new Proxy({}, {
    get(_t, prop) {
      if (prop === "getElementById") return (id) => (id === "safety-overlay" ? overlay : id === "safety-card" ? card : null);
      return anything();
    },
  });
  const box = (key, kind) => card.boxes.find((b) => b.dataset.tickKey === key && b.dataset.tickKind === kind);

  await handle({ type: "reach_settings", settings: { message: "friends", voice_message: "friends", call: "chosen", give: "friends" } });
  chose(store, ANN, "call,give,invite,message,voice_message");
  chose(store, CY, "invite");
  store.recordPassSent(ANN, "aa".repeat(16), "call,give,invite,message,voice_message");
  store.recordPassSent(BEN, "bb".repeat(16), "give,invite,message,voice_message");
  store.recordPassSent(CY, "cc".repeat(16), "invite");
  const m = fn("safetyModel")();
  assert.deepEqual(m.chosen.map((c) => [c.name, c.ticks]), [
    ["Ann", { message: true, call: true, give: true }],
    ["Ben", { message: true, call: false, give: true }],
    ["Cy", { message: false, call: false, give: false }],
  ], "each friend I gave a pass, by name, with the ticks I chose (the defaults for Ben, who has no choice)");
  assert.equal(m.ticksInUse, "In use now: Calls. Messages, Voice messages and Gifts are set to Friends, so every friend gets through for those.");

  fn("renderSafetyPanel")();
  const page = card.innerHTML;
  assert.ok(page.includes(">People I choose</h3>"), "the list is called People I choose");
  assert.ok(!page.includes("People who may call me"), "the old name is gone");
  const note = page.indexOf(reach.REACH_TICKS_NOTE);
  const inUse = page.indexOf(m.ticksInUse);
  const firstFriend = page.indexOf("data-chosen-key=");
  assert.ok(note >= 0 && inUse > note && firstFriend > inUse, "the line about the ticks, then which rows use them, then the friends");
  for (const key of [ANN, BEN, CY]) {
    assert.equal(page.split(`data-chosen-key="${key}"`).length - 1, 1, "each friend once");
    assert.deepEqual(card.boxes.filter((b) => b.dataset.tickKey === key).map((b) => b.dataset.tickKind), ["message", "call", "give"],
      "with three ticks (no voice tick: the Message tick carries voice messages, as on the desktop)");
  }
  assert.ok(page.includes(`aria-label="Ben: Message"`) && page.includes("<span>Call</span>") && page.includes("<span>Give</span>"), "labelled Message, Call and Give");
  assert.deepEqual([box(BEN, "message").checked, box(BEN, "call").checked, box(BEN, "give").checked], [true, false, true], "drawn as the pass has them");
  assert.deepEqual([box(CY, "message").checked, box(CY, "call").checked, box(CY, "give").checked], [false, false, false]);

  // Ticking Call for Ben, through the page's own box.
  const benCall = box(BEN, "call");
  assert.equal(typeof benCall.onchange, "function", "each tick is wired");
  sock.sent.length = 0;
  benCall.checked = true;
  benCall.onchange();
  assert.ok(card.innerHTML.includes("(updating their pass)"), "while his pass is minted the page says so");
  assert.ok(box(BEN, "message").disabled && box(BEN, "give").disabled && !box(ANN, "call").disabled, "and holds his ticks still, only his");
  await settle();
  const put = sock.sent.find((x) => x.type === "dm_put" && x.to === BEN);
  assert.ok(put, "a new pass goes to Ben");
  assert.equal(fp.friendPassParse(JSON.parse(opened(put).plain).cert).may, "call,give,invite,message,voice_message");
  // Until the server answers, his pass is still being updated (10l).
  assert.ok(card.innerHTML.includes("(updating their pass)"), "still updating until the server answers");
  await answerPuts({ sock, handle });
  assert.ok(sock.sent.some((x) => x.type === "cert_revoke" && x.serial === "bb".repeat(16)), "and the old one is withdrawn");
  assert.ok(box(BEN, "call").checked && !box(BEN, "call").disabled, "drawn again, ticked");
  assert.ok(!card.innerHTML.includes("(updating their pass)"));

  // The line follows the rows.
  await handle({ type: "reach_settings", settings: { message: "chosen", voice_message: "chosen", call: "chosen", give: "nobody" } });
  assert.ok(card.innerHTML.includes("In use now: Messages, Voice messages and Calls. Gifts are set to Nobody, so no one gets through for those."));
  await handle({ type: "reach_settings", settings: { message: "friends", voice_message: "friends", call: "anyone", give: "friends" } });
  assert.ok(card.innerHTML.includes(reach.REACH_TICKS_UNUSED));

  // No friends yet.
  for (const k of [ANN, BEN, CY]) store.withdrawPassesTo(k);
  fn("renderSafetyPanel")();
  assert.ok(card.innerHTML.includes("Friends appear here once you have some.") && !card.innerHTML.includes("data-chosen-key"));
});

// ── The batch review's fixes (2026-10-10) ────────────────────────────────

// Each row's help sentence: the desktop app's words are the source of truth. Since 2026-12-15
// they live in data/i18n/en.json (`reach.meaning.<kind>.<audience>`, which src/net/reach.rs
// `Audience::meaning` reads), so they are read out of it here, and a change on either side that
// the other does not follow fails at once.
test("each row's help sentence is the desktop app's, read out of en.json", () => {
  const words = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "i18n", "en.json"), "utf8"));
  const meaning = words.reach && words.reach.meaning;
  assert.ok(meaning, "en.json has reach.meaning");
  const seen = new Set();
  for (const [k, row] of Object.entries(meaning)) {
    for (const [a, said] of Object.entries(row)) {
      assert.ok(reach.reachTakes(k, a), `${k}/${a} is a kind and an audience the web knows`);
      seen.add(k + "/" + a);
      assert.equal(reach.reachExplain(k, a), said, `${k} under ${a}: the desktop app's words`);
    }
  }
  assert.equal(seen.size, 23, "one sentence for each kind and audience: four kinds with five, and the name in the world with three");
  assert.equal(reach.reachExplain("message", "everyone"), "", "nothing for an audience it does not know");
});

// The notice has no button since 2026-12-20; a refused contact request changes the words of every
// earlier notice for that person (the desktop app replaces its one notice the same way).
test("a refused contact request turns every earlier notice for that person to not taking requests", async () => {
  const { sock, appended, handle } = await loadChat();
  await handle({ type: "reach_refused", kind: "message", to: CY });
  const notice = appended.find((el) => el.className === "message system reach-refused");
  assert.ok(notice, "a notice for Cy");
  assert.equal(textOf(notice).trim(), wordFilled("chat.reach.refused", { name: "Cy" }), "nothing of mine was behind it: it says his next message sends a request");
  await handle({ type: "reach_refused", kind: "message", to: CY, request: true });
  assert.equal(textOf(notice).trim(), wordFilled("chat.reach.not_taking_requests", { name: "Cy" }), "the earlier notice says he is not taking requests");
  assert.ok(!sock.sent.some((m) => m.contact_request === true), "and no request went");
});

// A DM self-copy from another of my devices (from me, to `to`), sealed to my DM key.
function selfEnvelope(to, text, cert, ts = 1760000005000) {
  const sig = b64(`hum/dm/v2\n${ME}\n${to}\n${ts}\n${text}`);
  const inner = JSON.stringify({ v: 2, from: ME, to, ts, text, sig, cert });
  return JSON.stringify({ v: 2, ek_ct_b64: b64(MY_KYBER), nonce_b64: "AAAA", ct_b64: b64(inner) });
}

// 10n N4 (2026-10-10) replaced the rule this test used to hold. Until 10n an echo of my own pass
// from another device was taken as that device's word on the choice: it replaced this device's
// record and withdrew every pass that said otherwise. Since 10n the choice travels in its own note
// (choice-web.test.js) and an echo is only a pass: recorded as standing unless it grants beyond my
// choice for them (then withdrawn at once) or this device is already withdrawing it (10m R5); it
// never changes the choice and never withdraws another pass. Seen red 2026-10-10 against web/ as
// at 91ac73d78 (HOS_WEB_DIR): "an echo within my choice stands beside the pass already there"
// (the old rule withdrew the old pass for it).
test("10n N4: an echo of my own pass is only a pass: it stands unless beyond my choice, and changes nothing else", async () => {
  const { sock, store, handle, fn } = await loadChat();
  const OLD = "00112233445566778899aabbccddeeff";
  const LESS = "ffeeddccbbaa99887766554433221100";
  const MORE = "0f0e0d0c0b0a09080706050403020100";
  const certOf = (serial, may) => fp.friendPassJson(AUD, serial, may, b64(fp.friendPassPreimage(AUD, ME, ANN, serial, may)));
  const revoked = () => sock.sent.filter((m) => m.type === "cert_revoke").map((m) => m.serial);
  store.recordPassSent(ANN, OLD, DEFAULT_MAY); // no choice made: the choice is the defaults

  // My other device's pass taking Give away, echoed here without its note: within the choice.
  sock.sent.length = 0;
  await handle({ type: "dm_new", id: 81, content: selfEnvelope(ANN, CTL_FRIEND_CERT, certOf(LESS, "invite,message,voice_message")) });
  await settle();
  assert.deepEqual(store.certsSent[ANN].map((p) => p.serial).sort(), [OLD, LESS].sort(), "an echo within my choice stands beside the pass already there");
  assert.deepEqual(revoked(), [], "and withdraws no other pass");
  assert.deepEqual(fn("friendTicks")(ANN), { message: true, call: false, give: true }, "nor changes the choice (the defaults)");

  // One allowing calls, which my choice does not: withdrawn at once, and only it.
  sock.sent.length = 0;
  await handle({ type: "dm_new", id: 82, content: selfEnvelope(ANN, CTL_FRIEND_CERT, certOf(MORE, WITH_CALL), 1760000005500) });
  await settle();
  assert.deepEqual(revoked(), [MORE], "an echo beyond my choice is withdrawn at once, and nothing else");
  assert.ok(!store.certsSent[ANN].some((p) => p.serial === MORE), "and never stands");
  assert.deepEqual(fn("friendTicks")(ANN), { message: true, call: false, give: true }, "the choice is still the defaults");

  // My own earlier pass, echoing back after this device took it back (10m R5): not standing again.
  store.withdrawPassesWhere(ANN, (p) => p.serial === OLD);
  sock.sent.length = 0;
  await handle({ type: "dm_new", id: 83, content: selfEnvelope(ANN, CTL_FRIEND_CERT, certOf(OLD, DEFAULT_MAY), 1760000004000) });
  await settle();
  assert.deepEqual(store.certsSent[ANN].map((p) => p.serial), [LESS], "a pass already taken back here is not standing again");
  assert.ok(!revoked().includes(LESS), "and the other is not withdrawn for it");
});

// ── 10l: a pass counts as given only once the server took it (2026-10-10) ──
// docs/design/blocking-and-safe-mode.md 10l. A re-issued pass (a tick) and a contact request's
// pass each carry a `ref`; only the relay's `dm_put_ok` for it records the pass, withdraws the
// ones it replaces and lets the self-copy go. A `dm_put_refused`, or 30 seconds with no answer,
// records nothing, withdraws nothing and keeps the ticks as chosen; the next sweep sends the same
// `may` again. Red first: each test below was run against web/ as at b46441843 (before 10l)
// through HOS_WEB_DIR and seen failing there with the assertion named in the list at the end of
// this file.

const memberUsers = () => [[ANN, "Ann"], [BEN, "Ben"], [CY, "Cy"]].map(([k, name]) => ({ public_key: k, name, role: "", kyber_public: kyberOf(k) }));
const passOf = (put) => fp.friendPassParse(JSON.parse(opened(put).plain).cert);
// The self-copies of passes and contact requests (to my own mailbox); a choice note (10n) goes
// there too, and is counted apart.
const toMe = (sock) => sock.sent.filter((m) => m.type === "dm_put" && m.to === ME);
const selfCopiesOf = (sock) => toMe(sock).filter((m) => !fp.isChoiceNoteText(JSON.parse(opened(m).plain).text));
const choiceNotesOf = (sock) => toMe(sock).filter((m) => fp.isChoiceNoteText(JSON.parse(opened(m).plain).text));
const DEFAULT_MAY = "give,invite,message,voice_message";
const WITH_CALL = "call,give,invite,message,voice_message";

test("10l: a re-issued pass is recorded, and the old one withdrawn, only after dm_put_ok", async () => {
  const { sock, store, handle, fn } = await loadChat();
  const OLD = "00112233445566778899aabbccddeeff";
  store.recordPassSent(ANN, OLD, DEFAULT_MAY);
  assert.equal(await fn("setFriendTick")(ANN, "call", true), true, "Call ticked: the new pass goes");
  await settle();
  const put = sock.sent.find((m) => m.type === "dm_put" && m.to === ANN);
  assert.ok(put, "a new pass goes to Ann");
  const pass = passOf(put);
  assert.equal(pass.may, WITH_CALL);
  assert.deepEqual(undated(store.certsSent[ANN]), [{ serial: OLD, may: DEFAULT_MAY }], "not given until the server says so: the old pass is still the record");
  assert.ok(!sock.sent.some((m) => m.type === "cert_revoke"), "and the old one is not withdrawn yet");
  assert.equal(selfCopiesOf(sock).length, 0, "nor are my other devices told");
  assert.ok(typeof put.ref === "string" && /^[A-Za-z0-9_-]{1,64}$/.test(put.ref), "the put carries a ref");
  assert.deepEqual(fn("friendTicks")(ANN), { message: true, call: true, give: true }, "the ticks show my choice meanwhile");
  assert.equal(fn("friendPassUpdating")(ANN), true, "and the page holds them still");

  await handle({ type: "dm_put_ok", ref: put.ref });
  await settle();
  assert.deepEqual(undated(store.certsSent[ANN]), [{ serial: pass.serial, may: WITH_CALL }], "given once the server took it");
  const at = sock.sent.indexOf(put);
  const revoked = sock.sent.findIndex((m) => m.type === "cert_revoke" && m.serial === OLD);
  assert.ok(revoked > at, "the old pass is withdrawn then");
  const self = selfCopiesOf(sock);
  assert.equal(self.length, 1, "and my other devices are told");
  assert.equal(opened(self[0]).sealedTo, MY_KYBER);
  assert.equal(JSON.parse(opened(self[0]).plain).cert, JSON.parse(opened(put).plain).cert, "of the pass the server took");
  assert.equal(fn("friendPassUpdating")(ANN), false);
  assert.equal(store.choiceMay(ANN), WITH_CALL, "my choice stays (10n), and the pass on record carries it");
});

test("10l: refused or unanswered, nothing is recorded or withdrawn, the ticks stay, and the next sweep sends the same may", async () => {
  const { ctx, sock, store, handle, fn } = await loadChat();
  const answerWaits = [];
  ctx.setTimeout = (cb, ms) => { if (ms === 30000) answerWaits.push(cb); return 0; };
  const OLD = "00112233445566778899aabbccddeeff";
  store.recordPassSent(ANN, OLD, DEFAULT_MAY);
  const putsToAnn = () => sock.sent.filter((m) => m.type === "dm_put" && m.to === ANN);
  const nothingChanged = (why) => {
    assert.deepEqual(undated(store.certsSent[ANN]), [{ serial: OLD, may: DEFAULT_MAY }], `${why}: nothing is recorded`);
    assert.ok(!sock.sent.some((m) => m.type === "cert_revoke"), `${why}: nothing is withdrawn`);
    assert.equal(selfCopiesOf(sock).length, 0, `${why}: my other devices are told nothing`);
    assert.deepEqual(fn("friendTicks")(ANN), { message: true, call: true, give: true }, `${why}: the ticks stay as I chose`);
    const row = fn("safetyModel")().chosen.find((c) => c.key === ANN);
    assert.ok(row && row.ticks.call === true && row.updating === false, `${why}: the Safety page draws Call ticked, not held`);
  };

  // Refused (a new account's slower refill, say).
  assert.equal(await fn("setFriendTick")(ANN, "call", true), true);
  await settle();
  const [first] = putsToAnn();
  await handle({ type: "dm_put_refused", ref: first.ref, reason: "rate" });
  await settle();
  nothingChanged("refused");

  // The next sweep (on the member list) sends the same may again.
  await handle(membersTold(ctx, memberUsers()));
  await settle();
  const second = putsToAnn()[1];
  assert.ok(second, "the next sweep sends Ann's pass again");
  assert.equal(passOf(second).may, WITH_CALL, "with the same may");
  assert.notEqual(passOf(second).serial, passOf(first).serial, "under a new serial");

  // Thirty seconds without an answer.
  assert.equal(answerWaits.length, 2);
  answerWaits[1]();
  await settle();
  nothingChanged("unanswered");
  await handle({ type: "dm_put_ok", ref: second.ref });
  await settle();
  nothingChanged("answered after the wait");

  // The next sweep again; this time the server takes it.
  await handle(membersTold(ctx, memberUsers()));
  await settle();
  const third = putsToAnn()[2];
  assert.ok(third && passOf(third).may === WITH_CALL, "sent again with the same may");
  await handle({ type: "dm_put_ok", ref: third.ref });
  await settle();
  assert.deepEqual(undated(store.certsSent[ANN]), [{ serial: passOf(third).serial, may: WITH_CALL }], "given once the server took it");
  const revoked = sock.sent.filter((m) => m.type === "cert_revoke").map((m) => m.serial).sort();
  assert.deepEqual(revoked, [OLD, passOf(second).serial].sort(), "the old pass and the unanswered one are withdrawn; the refused one never stood");
  await handle(membersTold(ctx, memberUsers()));
  await settle();
  assert.equal(putsToAnn().length, 3, "nothing more is owed");
});

test("10l: a contact request's pass, and the follow, count only once the server took it", async () => {
  const t = await loadChat();
  const { ctx, sock, store, appended, handle, fn } = t;
  const answerWaits = [];
  ctx.setTimeout = (cb, ms) => { if (ms === 30000) answerWaits.push(cb); return 0; };
  const said = () => appended.map(textOf).join("\n");
  const requestTo = (k) => sock.sent.filter((m) => m.type === "dm_put" && m.to === k && m.contact_request === true);
  const requestPass = (k) => fp.friendPassParse(reach.contactRequestParse(JSON.parse(opened(requestTo(k)[0]).plain).text).pass);

  // Taken.
  assert.equal(await fn("sendContactRequest")(ANN), true);
  const toAnn = requestTo(ANN)[0];
  assert.deepEqual(store.certsSent[ANN] || [], [], "not given until the server says so");
  assert.ok(!store.following.has(ANN), "nor do I follow them yet");
  assert.equal(selfCopiesOf(sock).length, 0, "and my other devices are not told");
  assert.ok(typeof toAnn.ref === "string" && /^[A-Za-z0-9_-]{1,64}$/.test(toAnn.ref), "the request carries a ref");
  assert.ok(!said().includes("Contact request sent."), "nor is it called sent");
  await handle({ type: "dm_put_ok", ref: toAnn.ref });
  await settle();
  assert.deepEqual(undated(store.certsSent[ANN]), [{ serial: requestPass(ANN).serial, may: DEFAULT_MAY }], "the pass it carried is given");
  assert.ok(store.following.has(ANN), "I follow them");
  assert.equal(selfCopiesOf(sock).length, 1, "my other devices are told");
  assert.ok(said().includes("Contact request sent."), "and it is called sent");

  // Refused (the burst limit).
  assert.equal(await fn("sendContactRequest")(BEN), true);
  await handle({ type: "dm_put_refused", ref: requestTo(BEN)[0].ref, reason: "rate" });
  await settle();
  assert.deepEqual(store.certsSent[BEN] || [], [], "refused: nothing is given");
  assert.ok(!store.following.has(BEN), "nor followed");
  assert.equal(selfCopiesOf(sock).length, 1, "nor told to my other devices");
  // The words both apps read since 2026-12-20 (data/i18n/en.json), as engine/put_answer.rs says them.
  assert.ok(said().includes(wordFilled("chat.reach.request_not_confirmed", { name: "Ben" })), "and it says so");
  assert.ok(!sock.sent.some((m) => m.type === "cert_revoke"), "nothing is withdrawn");

  // Unanswered.
  assert.equal(await fn("sendContactRequest")(CY), true);
  answerWaits[answerWaits.length - 1]();
  await settle();
  assert.deepEqual(store.certsSent[CY] || [], [], "unanswered: nothing is given");
  assert.ok(!store.following.has(CY), "nor followed");
  assert.ok(said().includes(wordFilled("chat.reach.request_not_confirmed", { name: "Cy" })), "and it says so");
  await handle({ type: "dm_put_ok", ref: requestTo(CY)[0].ref });
  await settle();
  assert.deepEqual(store.certsSent[CY] || [], [], "a late answer records nothing");
  assert.equal(selfCopiesOf(sock).length, 1);
  // But the server may have stored it, and then Cy holds my pass: a message from Cy that the relay
  // let through on it is not dropped as a stranger's (Messages: Friends).
  await handle({ type: "reach_settings", settings: { message: "friends", call: "chosen", give: "friends" } });
  await handle({ type: "dm_new", id: 91, content: dmEnvelope(CY, "yes, let us talk") });
  await settle();
  assert.equal(store.conversation(CY).length, 1, "Cy's reply on the pass I may have given is kept");
  // And Block withdraws that pass, though it was never counted as given.
  const cySerial = requestPass(CY).serial;
  sock.sent.length = 0;
  assert.equal(await fn("blockKey")(CY), true);
  await settle();
  assert.ok(sock.sent.some((m) => m.type === "cert_revoke" && m.serial === cySerial), "Block withdraws the pass that may be standing");
});

// Red first, 2026-10-10 (10l). The three 10l tests were run against web/ as at b46441843 (before
// 10l) through HOS_WEB_DIR and seen failing there: "not given until the server says so: the old
// pass is still the record", "refused: nothing is recorded" and "not given until the server says
// so" (each pass was recorded the moment it was sent); so did the three earlier tests given a
// 10l assertion ("not called sent before the server says so", "no self-copy before the server's
// answer", "still updating until the server answers"). Then one break at a time in a copy of the
// fixed web/:
//  chat-social.js: the sweep without its re-issue loop: "the next sweep sends Ann's pass again";
//    friendTicks reading the record instead of the choice: "the ticks show my choice meanwhile"
//    and "refused: the ticks stay as I chose"; a refusal recorded as given: "refused: nothing is
//    recorded" and "refused: nothing is given".
//  chat-dm-store.js: passTaken not withdrawing the passes still waiting: "the old pass and the
//    unanswered one are withdrawn; the refused one never stood".
//  app.js: dm_put_ok not routed: every test that answers failed (the 10l re-issue test at "given
//    once the server took it").
//  chat-privacy.js: reachAllowsFrom reading only the passes on record: "Cy's reply on the pass I
//    may have given is kept".

test("10l: a tick taken away withdraws the passes allowing it at once; the friend stays on the list", async () => {
  const { ctx, sock, store, handle, fn } = await loadChat();
  store.setFollowing(ANN, true);
  store.setFollower(ANN, true);
  const OLD = "00112233445566778899aabbccddeeff";
  chose(store, ANN, WITH_CALL);
  store.recordPassSent(ANN, OLD, WITH_CALL);
  const putsToAnn = () => sock.sent.filter((m) => m.type === "dm_put" && m.to === ANN);
  const row = () => fn("safetyModel")().chosen.find((c) => c.key === ANN);

  assert.equal(await fn("setFriendTick")(ANN, "call", false), true, "Call unticked: the new pass goes");
  await settle();
  const [put] = putsToAnn();
  assert.equal(passOf(put).may, DEFAULT_MAY, "without calls");
  assert.ok(sock.sent.some((m) => m.type === "cert_revoke" && m.serial === OLD), "the pass allowing calls is withdrawn at once, before any answer");
  assert.equal(store.certSentTo(ANN), false, "so none stands meanwhile");
  assert.ok(row() && row().ticks.call === false && row().updating === true, "Ann stays on the list, Call unticked, held still");

  await handle({ type: "dm_put_refused", ref: put.ref, reason: "rate" });
  await settle();
  assert.ok(row() && row().ticks.call === false && row().updating === false, "refused: still on the list, Call still unticked");
  assert.equal(await fn("setFriendTick")(ANN, "call", false), true, "and a tick there still answers");

  // The next sweep sends the same may again, and this time the server takes it.
  await handle(membersTold(ctx, memberUsers()));
  await settle();
  const again = putsToAnn()[1];
  assert.ok(again && passOf(again).may === DEFAULT_MAY, "the next sweep sends a pass without calls");
  await handle({ type: "dm_put_ok", ref: again.ref });
  await settle();
  assert.deepEqual(undated(store.certsSent[ANN]), [{ serial: passOf(again).serial, may: DEFAULT_MAY }], "given once the server took it");
});

// ── 10m: passes across my own devices (2026-10-10) ──────────────────────
// docs/design/blocking-and-safe-mode.md 10m. (R2, a re-issue that takes something away sending
// its self-copy at once, was withdrawn by 10n N5; its two tests became the 10n N5 test below.)
// R3: a pass withdrawn by my other device
// leaves the friend marked "changed on my other device", and this tab gives them no pass by
// itself until that device's choice arrives or the person decides here. R7: a pass refused for
// "reach" is not sent again by itself this session. R8 is the "Groups" lines of the receiving
// test above. Seen red: see the list at the end of this block.

/** A mutual follow, as the page and its store know one. */
async function befriendBoth(t, key) {
  t.store.setFollowing(key, true);
  t.store.setFollower(key, true);
  vm.runInContext("(k) => { myFollowing.add(k); myFollowers.add(k); }", t.ctx)(key);
}
/** A control DM from `from` to me, as their client seals it, carrying `cert`. */
function controlEnvelope(from, text, cert, ts = 1760000006000) {
  const sig = b64(`hum/dm/v2\n${from}\n${ME}\n${ts}\n${text}`);
  const inner = JSON.stringify({ v: 2, from, to: ME, ts, text, sig, cert });
  return JSON.stringify({ v: 2, ek_ct_b64: b64(MY_KYBER), nonce_b64: "AAAA", ct_b64: b64(inner) });
}
const NO_TICKS = { message: false, call: false, give: false };

// 10n N5 (2026-10-10) withdrew 10m R2, which sent an untick's self-copy at once: the choice
// travels in its own note now, and the early self-copy was how my other devices came to record
// passes the server had refused. Every pass's self-copy waits for dm_put_ok again, an untick's
// too, and the list of refused passes whose echo was not to be adopted is gone. Seen red
// 2026-10-10 with chat-social.js sendDmControl sending a pass's self-copy at once again (10m R2's
// way, in a copy of web/ through HOS_WEB_DIR): "an untick's pass sends no self-copy before the
// server's answer". (Against web/ as at 91ac73d78 it stops sooner: there is no choice to set.)
test("10n N5: every pass's self-copy waits for dm_put_ok, an untick's too; the choice goes first, in its note", async () => {
  const t = await loadChat();
  const { ctx, sock, store, handle, fn } = t;
  await befriendBoth(t, ANN);
  const OLD = "00112233445566778899aabbccddeeff";
  chose(store, ANN, WITH_CALL);
  store.recordPassSent(ANN, OLD, WITH_CALL);
  const putsToAnn = () => sock.sent.filter((m) => m.type === "dm_put" && m.to === ANN);

  assert.equal(await fn("setFriendTick")(ANN, "call", false), true, "Call unticked");
  await settle();
  const [put] = putsToAnn();
  assert.equal(passOf(put).may, DEFAULT_MAY, "the new pass goes, without calls");
  assert.equal(selfCopiesOf(sock).length, 0, "an untick's pass sends no self-copy before the server's answer");
  const [note] = choiceNotesOf(sock);
  assert.ok(note, "my other devices hear the choice in its note instead");
  assert.equal(opened(note).sealedTo, MY_KYBER, "sealed to me");
  assert.equal(JSON.parse(opened(note).plain).text, fp.choiceNoteText(ANN, DEFAULT_MAY));
  const revoke = sock.sent.find((m) => m.type === "cert_revoke" && m.serial === OLD);
  assert.ok(revoke, "the pass allowing calls is withdrawn at once");
  assert.ok(sock.sent.indexOf(note) < sock.sent.indexOf(revoke) && sock.sent.indexOf(revoke) < sock.sent.indexOf(put),
    "the note, then the withdrawal, then the new pass");

  await handle({ type: "dm_put_ok", ref: put.ref });
  await settle();
  const self = selfCopiesOf(sock);
  assert.equal(self.length, 1, "the self-copy goes once the server took the pass");
  assert.equal(JSON.parse(opened(self[0]).plain).cert, JSON.parse(opened(put).plain).cert, "a copy of that pass");
  assert.deepEqual(undated(store.certsSent[ANN]), [{ serial: passOf(put).serial, may: DEFAULT_MAY }], "and it is recorded then");

  // Refused: its self-copy never goes, nothing is recorded, and the next sweep sends my choice again.
  sock.sent.length = 0;
  assert.equal(await fn("setFriendTick")(ANN, "call", true), true);
  await settle();
  const [added] = putsToAnn();
  await handle({ type: "dm_put_refused", ref: added.ref, reason: "rate" });
  await settle();
  assert.equal(selfCopiesOf(sock).length, 0, "a refused pass's self-copy never goes");
  assert.equal(store.passesRefusedEchoed, undefined, "and there is no list of refused echoes to keep");
  assert.equal(store.choiceMay(ANN), WITH_CALL, "my choice stays");
  await handle(membersTold(ctx, memberUsers()));
  await settle();
  const again = putsToAnn()[1];
  assert.ok(again && passOf(again).may === WITH_CALL, "the next sweep sends a pass carrying it");
});

test("10m R3: a pass my other device withdrew is not replaced with the defaults", async () => {
  const t = await loadChat();
  const { ctx, sock, store, handle, fn } = t;
  await befriendBoth(t, BEN);
  const OLD = "00112233445566778899aabbccddeeff";
  store.recordPassSent(BEN, OLD, DEFAULT_MAY);
  const putsToBen = () => sock.sent.filter((m) => m.type === "dm_put" && m.to === BEN && JSON.parse(opened(m).plain).text === CTL_FRIEND_CERT);
  const row = () => fn("safetyModel")().chosen.find((c) => c.key === BEN);

  // The review's case: the desktop app unticks Give for Ben, withdrawing this pass at once; its
  // new pass is refused, so all this tab hears is the relay confirming the withdrawal.
  await handle({ type: "cert_revoked", to: ME, serial: OLD });
  await settle();
  assert.equal(store.certSentTo(BEN), false, "the withdrawn pass leaves the record");
  await handle(membersTold(ctx, memberUsers()));
  await settle();
  assert.deepEqual(putsToBen(), [], "this tab sends Ben no pass: not one with give, not one at all");
  assert.ok(store.passChangedOnOtherDevice(BEN), "Ben is marked: changed on my other device");
  // His follow arriving again sends none either.
  await handle({ type: "dm_new", id: 70, content: dmEnvelope(BEN, CTL_FOLLOW, 1760000001000) });
  await settle();
  assert.deepEqual(putsToBen(), [], "nor does his follow");
  const r = row();
  assert.ok(r, "Ben stays on People I choose");
  assert.equal(r.updating, true, "drawn as updating his pass");
  assert.equal(r.held, false, "with his ticks free to change");
  assert.deepEqual(r.ticks, NO_TICKS, "and none drawn as given");
  assert.ok(fn("safetyPanelHtml")(fn("safetyModel")()).includes("(updating their pass)"));

  // Kept across a reload.
  await settle();
  assert.ok(await store.init(ME, "localhost"));
  assert.ok(store.passChangedOnOtherDevice(BEN), "the mark is kept across a reload");
  await handle(membersTold(ctx, memberUsers()));
  await settle();
  assert.deepEqual(putsToBen(), [], "and still no pass goes");

  // The desktop's choice reaches this tab in its note (10n N6): the mark clears and his ticks are
  // that choice. (Until 10n the echo of its pass carried the choice; now it is only a pass.)
  const may = "invite,message,voice_message";
  await handle({ type: "dm_new", id: 74, content: selfEnvelope(ME, fp.choiceNoteText(BEN, may), undefined, 1760000005000) });
  await settle();
  assert.equal(store.passChangedOnOtherDevice(BEN), false, "its choice note clears the mark");
  assert.deepEqual(fn("friendTicks")(BEN), { message: true, call: false, give: false }, "Give stays away");
  assert.equal(row().updating, false);
  // Its pass, echoed: it carries the choice, so it stands, and nothing more is owed.
  const NEW = "ffeeddccbbaa99887766554433221100";
  const cert = fp.friendPassJson(AUD, NEW, may, b64(fp.friendPassPreimage(AUD, ME, BEN, NEW, may)));
  await handle({ type: "dm_new", id: 71, content: selfEnvelope(BEN, CTL_FRIEND_CERT, cert, 1760000006000) });
  await settle();
  assert.deepEqual(undated(store.certsSent[BEN]), [{ serial: NEW, may }], "its pass stands");
  await handle(membersTold(ctx, memberUsers()));
  await settle();
  assert.deepEqual(putsToBen(), [], "and nothing more is owed");
});

test("10m R3: the mark clears when the person ticks, follows or accepts on this device; my own withdrawal marks no one", async () => {
  const t = await loadChat();
  const { sock, store, handle, fn } = t;
  for (const k of [ANN, BEN, CY]) await befriendBoth(t, k);
  const passTo = (peer) => {
    const put = [...sock.sent].reverse().find((m) => m.type === "dm_put" && m.to === peer && JSON.parse(opened(m).plain).text === CTL_FRIEND_CERT);
    return put ? passOf(put) : null;
  };
  const withdrawnElsewhere = async (peer, serial) => {
    store.recordPassSent(peer, serial, DEFAULT_MAY);
    await handle({ type: "cert_revoked", to: ME, serial });
    await settle();
  };

  // A tick: the pass carries exactly what is ticked, and the mark goes.
  await withdrawnElsewhere(CY, "c1".repeat(16));
  assert.equal(await fn("setFriendTick")(CY, "message", true), true, "a tick for a marked friend sends a pass");
  await settle();
  assert.equal(passTo(CY) && passTo(CY).may, "invite,message,voice_message", "Message only: not the defaults' Give");
  assert.equal(store.passChangedOnOtherDevice(CY), false, "and clears the mark");

  // A follow made here.
  await withdrawnElsewhere(ANN, "a1".repeat(16));
  await fn("setFollowLocal")(ANN, true);
  await settle();
  assert.ok(passTo(ANN), "following again here sends a pass");
  assert.equal(store.passChangedOnOtherDevice(ANN), false);

  // Accepting a request from them here.
  await withdrawnElsewhere(BEN, "b1".repeat(16));
  await handle({ type: "dm_new", id: 72, content: requestEnvelope(BEN, "Ben", passFrom(BEN), 1760000002000) });
  await settle();
  const [req] = store.contactRequestList();
  assert.ok(req && req.key === BEN, "Ben's request is listed");
  assert.equal(await fn("acceptContactRequest")(req.id), true);
  await settle();
  assert.ok(passTo(BEN), "accepting sends a pass");
  assert.equal(store.passChangedOnOtherDevice(BEN), false);

  // A withdrawal this device made itself (Unfollow) marks no one when the relay confirms it.
  await answerPuts(t);
  const mine = store.certsSent[ANN][0].serial;
  await fn("setFollowLocal")(ANN, false);
  await handle({ type: "cert_revoked", to: ME, serial: mine });
  await settle();
  assert.equal(store.passChangedOnOtherDevice(ANN), false, "my own Unfollow marks no one");
  assert.ok(!fn("safetyModel")().chosen.some((c) => c.key === ANN), "and she leaves the list");
});

// Since 2026-12-20 the contact request goes by itself only after the person's own Follow or
// message; a pass the member-list sweep sends is neither, so none goes here.
test("10m R7: a pass refused for reach is not sent again by itself; the notice shows once, and no request goes", async () => {
  const t = await loadChat();
  const { ctx, sock, store, appended, handle, fn } = t;
  await befriendBoth(t, ANN);
  await befriendBoth(t, BEN);
  // The offer comes at most once a minute per person: let the minutes pass between member lists.
  let shift = 0;
  const RealDate = Date;
  ctx.Date = class extends RealDate { static now() { return RealDate.now() + shift; } };
  const putsTo = (peer) => sock.sent.filter((m) => m.type === "dm_put" && m.to === peer && JSON.parse(opened(m).plain).text === CTL_FRIEND_CERT);
  const offersFor = (name) => appended.filter((el) => el.className === "message system reach-refused" && textOf(el).includes(`Not delivered to ${name}.`)).length;
  // Ann's and Ben's settings say Friends and neither has given me a pass: the relay refuses each
  // pass by their setting, saying `reach_refused` and then `dm_put_refused` with reason "reach".
  const answered = new Set();
  const relayRefusesByReach = async () => {
    for (const m of [...sock.sent]) {
      if (m.type !== "dm_put" || typeof m.ref !== "string" || answered.has(m.ref)) continue;
      answered.add(m.ref);
      await handle({ type: "reach_refused", kind: "message", to: m.to });
      await handle({ type: "dm_put_refused", ref: m.ref, reason: "reach" });
    }
    await settle();
  };
  const memberList = async () => {
    shift += 61000;
    await handle(membersTold(ctx, memberUsers()));
    await settle();
    await relayRefusesByReach();
  };

  await memberList();
  assert.equal(putsTo(ANN).length, 1, "the first member list sends Ann a pass");
  assert.equal(offersFor("Ann"), 1, "refused: the offer shows");
  await memberList();
  await memberList();
  assert.equal(putsTo(ANN).length, 1, "it is not sent again by itself");
  assert.equal(offersFor("Ann"), 1, "and the offer shows once, not on every member list");
  assert.ok(!sock.sent.some((m) => m.contact_request === true), "the sweep's pass sends no contact request by itself");

  // Her pass reaches me: mine goes on the next member list, presenting hers.
  const hers = passFrom(ANN);
  await handle({ type: "dm_new", id: 61, content: controlEnvelope(ANN, CTL_FRIEND_CERT, hers) });
  await settle();
  assert.equal(store.certFor(ANN), hers, "her pass is kept");
  shift += 61000;
  await handle(membersTold(ctx, memberUsers()));
  await settle();
  assert.equal(putsTo(ANN).length, 2, "then mine goes again");
  assert.equal(putsTo(ANN)[1].friend_cert, hers, "presenting hers");

  // Following again here lets it go too.
  assert.equal(putsTo(BEN).length, 1);
  await fn("setFollowLocal")(BEN, true);
  await settle();
  assert.equal(putsTo(BEN).length, 2, "following again here sends Ben's pass again");
});

// Red first, 2026-10-10 (10m). Each test above was run against web/ as at bf8c4c582 (before 10m)
// through HOS_WEB_DIR and seen failing there:
//  R2 (withdrawn since by 10n N5, its tests replaced): "its self-copy goes at once, with the
//    pass" (it was held until dm_put_ok); "my own echo of a pass the server refused is not
//    counted as given" (adoptEchoedPass took it, and the sweep stopped sending her the pass).
//  R3: "this tab sends Ben no pass: not one with give, not one at all" (the sweep gave him the
//    defaults, Give included); "a tick for a marked friend sends a pass" (he had left the list).
//  R7: "it is not sent again by itself" (every member list sent it, and the offer came back).
//  R8: "a DM the server let through under Groups is kept, whatever this page's group list says"
//    (in the receiving test above; the page's stale group list turned it into a request).

// 10m R3, the desktop app's rule (src/net/dm_store.rs withdrawal_confirmed): a pass this tab still
// has on its way to Ben was minted without my other device's choice, so when that device's
// withdrawal leaves him no standing pass, it goes too and Ben is marked. Seen red 2026-10-10
// against the merged web half before this (a pass on its way kept Ben unmarked): "Ben is marked
// though a pass of mine was on its way".
test("10m R3: a pass of mine still on its way goes too when my other device withdrew his", async () => {
  const t = await loadChat();
  const { ctx, sock, store, handle } = t;
  await befriendBoth(t, BEN);
  const OLD = "00112233445566778899aabbccddeeff";
  const ONWAY = "0f0e0d0c0b0a09080706050403020100";
  store.recordPassSent(BEN, OLD, DEFAULT_MAY);
  store.passSending(BEN, ONWAY, WITH_CALL);
  sock.sent.length = 0;
  await handle({ type: "cert_revoked", to: ME, serial: OLD });
  await settle();
  assert.ok(store.passChangedOnOtherDevice(BEN), "Ben is marked though a pass of mine was on its way");
  assert.equal((store.passesUnsure[BEN] || []).length, 0, "and that pass is no longer waiting");
  assert.ok(sock.sent.some((m) => m.type === "cert_revoke" && m.serial === ONWAY), "it is withdrawn at once");
  await handle(membersTold(ctx, memberUsers()));
  await settle();
  assert.ok(!sock.sent.some((m) => m.type === "dm_put" && m.to === BEN), "and no pass goes to him by itself");
});

// ── 10. Ship homes 5b: a household permit is the desktop app's alone (2026-10-12) ──
// docs/design/ship-homes-increment-5b-plan.md 3.12. The desktop app gives a friend a permit for its
// giver's plot as a sealed DM whose text is [[hum:permit:v1]] and then the permit's JSON (native
// net::household note_text). The website has no game and holds no permits, so chat-social.js
// ingestDmControl swallows the note first, live and from the mailbox, before the reach screen and
// the store. The assertion messages below say what went wrong when one fails. Each half has a
// control at its end (a friend's plain DM is stored and notified, a stranger's is a request), so
// the checks can be seen to fail. Seen red: see "Red first, 2026-10-12" at the top of this file.

/** A permit note's text, the shape the desktop app sends (crates/humanity-systems/src/construction/shared.rs Permit). */
function permitNoteText(marker, issuer, plot, serial) {
  return marker + JSON.stringify({
    issuer, aud: "relay.example", plot, grantee: "did:hum:7Wq2nXhVbA1kPz9cR3tYfE", may: "build", serial,
    expiry: 1767225600, sig: b64(`hum/permit/v4\nrelay.example\n${plot}`),
  });
}

test("10: a permit note is never stored, listed, notified or made a contact request", async () => {
  const rust = fs.readFileSync(path.join(ROOT, "src", "net", "dm_pq.rs"), "utf8");
  const m = rust.match(/pub const CTL_PERMIT:\s*&str\s*=\s*"([^"]+)";/);
  assert.ok(m, "src/net/dm_pq.rs still declares CTL_PERMIT");
  const t = await loadChat();
  const { ctx, sock, store, appended, notified, handle, fn } = t;
  const marker = vm.runInContext("CTL_PERMIT", ctx);
  assert.equal(marker, m[1], "the web's permit marker is not the desktop app's");
  assert.equal(marker, "[[hum:permit:v1]]");

  await handle({ type: "reach_settings", settings: { message: "friends", call: "chosen", give: "friends" } });
  store.recordPassSent(ANN, "aa".repeat(16), DEFAULT_MAY); // Ann is a friend
  const dmList = () => vm.runInContext("dmConversations", ctx);
  const everything = () => [
    ...appended.map(textOf), ...notified.map((a) => a.join(" ")), JSON.stringify(store.contactRequests),
    JSON.stringify(dmList()), fn("contactRequestsSidebarHtml")(),
  ].join("\n");

  // Live, from a friend.
  await handle({ type: "dm_new", id: 1, content: dmEnvelope(ANN, permitNoteText(marker, ANN, "p1", "11".repeat(16)), 1760000100000) });
  await settle();
  assert.deepEqual(store.conversation(ANN), [], "the permit note is stored as a DM");
  assert.deepEqual(store.summaries(), [], "the permit note is listed among the conversations");
  assert.deepEqual(dmList(), [], "the permit note is listed in the DMs tab");
  assert.deepEqual(notified, [], "the permit note is notified");
  assert.deepEqual(store.contactRequestList(), [], "a friend's permit note is listed under Requests");

  // From the mailbox: a friend's, my own desktop app's self-copy of one I gave Ann, and a friend's
  // plain DM after them (the control: the page was read).
  await handle({ type: "dm_batch", ref: fn("sendDmFetch")(store.highWater), messages: [
    { id: 2, content: dmEnvelope(ANN, permitNoteText(marker, ANN, "p2", "22".repeat(16)), 1760000200000) },
    { id: 3, content: selfEnvelope(ANN, permitNoteText(marker, ME, "p3", "33".repeat(16)), undefined, 1760000300000) },
    { id: 4, content: dmEnvelope(ANN, "hi from Ann", 1760000400000) },
  ], done: true });
  await settle();
  assert.deepEqual(store.conversation(ANN).map((x) => x.text), ["hi from Ann"], "a permit note from the mailbox is stored as a DM");
  assert.deepEqual(store.summaries().map((s) => [s.peer, s.lastText]), [[ANN, "hi from Ann"]], "a permit note from the mailbox is listed");
  assert.deepEqual(dmList().map((c) => [c.partner_key, c.last_message]), [[ANN, "hi from Ann"]], "a permit note from the mailbox is listed in the DMs tab");
  assert.deepEqual(notified, [], "a permit note from the mailbox is notified");

  // From strangers (my settings let only friends message me): never a contact request, live or
  // from the mailbox.
  await handle({ type: "dm_new", id: 5, content: dmEnvelope(CY, permitNoteText(marker, CY, "p4", "44".repeat(16)), 1760000500000) });
  await settle();
  await handle({ type: "dm_batch", ref: fn("sendDmFetch")(store.highWater), messages: [
    { id: 6, content: dmEnvelope(BEN, permitNoteText(marker, BEN, "p5", "55".repeat(16)), 1760000600000) },
  ], done: true });
  await settle();
  assert.deepEqual(store.contactRequestList(), [], "a stranger's permit note is listed under Requests");
  assert.deepEqual(store.conversation(CY), [], "a stranger's permit note is stored as a DM");
  assert.deepEqual(store.conversation(BEN), [], "a stranger's permit note from the mailbox is stored as a DM");
  assert.ok(!everything().includes(marker), "a permit note is shown somewhere");
  assert.ok(!everything().includes("hum/permit"), "a permit's words are shown somewhere");
  assert.deepEqual(sock.sent.filter((x) => x.type === "dm_put"), [], "a permit note made the page send something");

  // The controls: a friend's plain DM is stored and notified; a stranger's is listed by name.
  await handle({ type: "dm_new", id: 7, content: dmEnvelope(ANN, "and again", 1760000700000) });
  await handle({ type: "dm_new", id: 8, content: dmEnvelope(CY, "a stranger's words", 1760000800000) });
  await settle();
  assert.equal(store.conversation(ANN).length, 2, "the control: a friend's plain DM is kept");
  assert.deepEqual(notified.filter((a) => a[0] === "Ann").map((a) => a[1]), ["and again"], "the control: and notified");
  assert.deepEqual(store.contactRequestList().map((r) => [r.key, r.name, r.hasPass]), [[CY, "Cy", false]], "the control: a stranger's plain DM is listed under Requests");
});

// Voice messages (2026-12-08, gap C4): a voice message also meets my voice-message row, as the
// desktop app's engine/reach.rs voice_messages_meet_their_own_row. One the row refuses is dropped,
// never stored, whatever flag the sender's app put on it; someone my message row lets in is not
// listed as a request for it (they can write to me already); a stranger my message row refuses
// too is listed, name only; under Nobody nothing is listed. A `reach_refused` for a voice message
// says so in its own words, once a minute per person, sending no contact request, and a refused
// text after it draws the message notice.
// Seen red 2026-12-08 against a copy of web/ (HOS_WEB_DIR) whose chat-privacy.js had the voice
// check taken out of reachScreenDm: "a friend's voice message under Nobody is not stored" failed;
// and with the voice_message branch taken out of onReachRefused: "a refused voice message has its
// own notice" failed.
test("voice messages meet their own row; a refused voice message has its own notice", async () => {
  const { sock, store, appended, handle, fn } = await loadChat();
  assert.equal(typeof word("voice_note.refused"), "string", "the refused words are in data/i18n/en.json");
  store.recordPassSent(ANN, "aa".repeat(16), "give,invite,message,voice_message"); // Ann is a friend
  const voice = fn("pqBuildVoiceMarker")({ url: "/uploads/v.bin", k: "k", n: "n", size: 4000 }, 2500);
  assert.equal(fn("pqFileMarkerVoiceMs")(voice), 2500, "the marker is a voice message's");
  const set = (message, voice_message) => handle({ type: "reach_settings", settings: { message, call: "chosen", give: "friends", voice_message } });
  let id = 900;
  const arrive = async (from, text) => {
    id += 1;
    await handle({ type: "dm_new", id, content: dmEnvelope(from, text, 1760000000000 + id) });
    await settle();
  };
  const listed = () => store.contactRequestList().map((r) => r.key);

  await set("friends", "nobody");
  await arrive(ANN, voice);
  assert.deepEqual(store.conversation(ANN), [], "a friend's voice message under Nobody is not stored");
  assert.deepEqual(listed(), [], "and a friend is never listed as a request for it");
  await arrive(ANN, "typed words");
  assert.equal(store.conversation(ANN).length, 1, "their typed words still come in");

  await set("friends", "friends");
  await arrive(ANN, voice);
  assert.equal(store.conversation(ANN).length, 2, "under Friends a friend's voice message comes in");
  await arrive(CY, voice);
  assert.deepEqual(store.conversation(CY), [], "a stranger's does not");
  assert.deepEqual(listed(), [CY], "and the stranger is listed, name only");

  await set("anyone", "friends");
  await arrive(BEN, voice);
  assert.deepEqual(store.conversation(BEN), [], "messages from anyone, voice from friends: refused");
  assert.ok(!listed().includes(BEN), "not listed: they can write to me already");
  await arrive(BEN, "hello");
  assert.equal(store.conversation(BEN).length, 1, "and their typed words come in");

  const DAN = "f6".repeat(32);
  await set("nobody", "nobody");
  await arrive(DAN, voice);
  assert.deepEqual(store.conversation(DAN), [], "under Nobody a stranger's voice message is not stored");
  assert.ok(!listed().includes(DAN), "under Nobody nothing is listed");

  appended.length = 0;
  const said = () => appended.filter((el) => textOf(el).includes(word("voice_note.refused")));
  await handle({ type: "reach_refused", kind: "voice_message", to: ANN });
  assert.equal(said().length, 1, "a refused voice message has its own notice");
  assert.ok(!findButton(said()[0], "Send request"), "with no button");
  assert.ok(!sock.sent.some((m) => m.contact_request === true), "and no contact request goes for it");
  await handle({ type: "reach_refused", kind: "voice_message", to: ANN });
  assert.equal(said().length, 1, "once a minute per person");
  await handle({ type: "reach_refused", kind: "message", to: ANN });
  const notice = appended.find((el) => el.className === "message system reach-refused");
  assert.ok(notice && textOf(notice).includes("Not delivered to Ann."), "a refused text after it draws the message notice");
});

// ── The pair: somebody on the website and somebody in the desktop app (BUG-748) ──
//
// scripts/tests/fixtures/contact-request-pair-v1.json holds one contact request each way, sealed and
// signed by each app's own code: `web` (written here with HOS_WRITE_PAIR=1) and `app` (written by
// src/engine/reach.rs write_the_apps_request, run on purpose). Each app's test follows the other's
// person, has its own request go, and only then takes theirs in: the two asked at the same moment.
// The desktop's half is src/engine/reach.rs asking_across_the_two_apps_makes_friends.
const { loadNoble, keysOf } = require("../lib/chat-pq-page.js");
const PAIR = path.join(__dirname, "fixtures", "contact-request-pair-v1.json");
const pair = () => JSON.parse(fs.readFileSync(PAIR, "utf8"));

test("somebody on the website and somebody in the app who ask each other at once are friends", async () => {
  const fx = pair();
  const app = await keysOf(fx.app.seed);
  const page = () => loadChat({ real: { seed: fx.web.seed, server: fx.server, people: [[app.key, "Abe_App", app.kyber]] } });
  const t = await page();
  const { sock, store, handle, fn } = t;
  await fn("setFollowLocal")(app.key, true);
  await refusedBy(t, app.key);
  const [mine] = requestsTo(sock, app.key);
  assert.ok(mine, "my request goes to them");
  if (process.env.HOS_WRITE_PAIR) {
    fx.web.key = fn("myKey");
    fx.web.content = mine.content;
    fs.writeFileSync(PAIR, JSON.stringify(fx, null, 2) + "\n");
  }
  await answerPuts(t);
  await handle({ type: "dm_new", id: 1, content: fx.app.content });
  await settle();
  assert.deepEqual([store.contactRequestList().length, store.isFriendPeer(app.key), !!store.certFor(app.key)], [0, true, true]);

  // Listed first, then followed; and blocked, where nothing may change.
  const later = await page();
  await later.handle({ type: "dm_new", id: 1, content: fx.app.content });
  await settle();
  assert.deepEqual([later.store.contactRequestList().length, later.store.isFriendPeer(app.key)], [1, false]);
  await later.fn("setFollowLocal")(app.key, true);
  await settle();
  assert.deepEqual([later.store.contactRequestList().length, later.store.isFriendPeer(app.key)], [0, true]);
  const shut = await page();
  await shut.fn("blockKey")(app.key);
  await shut.handle({ type: "dm_new", id: 1, content: fx.app.content });
  await settle();
  assert.deepEqual([shut.store.contactRequestList().length, shut.store.isFriendPeer(app.key), !!shut.store.certFor(app.key)], [0, false, false]);
});
