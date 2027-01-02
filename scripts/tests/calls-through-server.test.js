// Calls and voice rooms go through the server, in the web chat client (step E, 2026-10-09,
// docs/design/blocking-and-safe-mode.md 10f, with 7.1 to 7.4 for why).
//
// Run: node --test scripts/tests/calls-through-server.test.js   (in `just rig-tests`)
//
// Why it matters: a direct WebRTC connection shows each person in a call or voice room everyone
// else's network address (a rough location and the internet provider), and every call asked
// Google's address lookup (STUN) too. Now a room or an accepted call asks the relay for
// `call_credentials` over the signed-in chat socket, waits for the reply, and builds its peer
// connection from exactly the reply's urls, username and credential with iceTransportPolicy
// 'relay', so the others see only the server's address. No credentials: the page says 10f's
// sentence and connects nothing, never falling back to a direct connection. The P2P group mesh and
// the contact-card channels, which also connected people directly, are not opened; a link between
// your own devices (data sync) still is.
//
// The page scripts run as they do in the browser, in one shared global scope (node:vm), with the
// DOM replaced by a stub that keeps what is written to it, and settle() waiting until the page is
// idle, as in block-web.test.js: the real events.js, friend-pass.js, reach.js, block.js, app.js,
// chat-groups-p2p.js, chat-voice-rooms.js, chat-voice-calls.js, chat-voice-webrtc.js,
// chat-voice-streaming.js, chat-privacy.js and chat-p2p.js, in index.html's order (so every
// wrapper the later voice scripts put around the room and call functions is in the path). The
// peer connection, the microphone, the timers and the network are stand-ins that record what they
// were asked. HOS_WEB_DIR points the test at another copy of web/ (used to see each test red).
//
// What it proves (10f's client items, the web half):
//  1. No Google STUN host anywhere under web/, and no call or room fetches /api/turn-credentials.
//  2. Joining a voice room sends the join, then `call_credentials` for that room, and asks for the
//     microphone and builds peer connections only after the reply, each with exactly the reply's
//     urls, username and credential and iceTransportPolicy 'relay' (one request for the room).
//  3. Accepting a call (and the caller's side when the accept arrives) sends `call_credentials`
//     for that call, and the call's peer connection is built from the reply the same way.
//  4. No credentials (no reply in time, or a reply missing a field): 10f's sentence in the call
//     bar's status line and in the chat, no peer connection, no microphone; the room is left and the
//     call is hung up, and a later offer for that room connects nothing either.
//  5. The group mesh is not opened (a refresh of an open group with an online member sends no
//     direct-connection offer and builds no peer connection), nor a contact-card channel, while a
//     link to my own other device still opens, with the server's own STUN list.
//  6. Credentials came but the forwarder gave a connection no address by the end of gathering (its
//     port not open yet, 10f, or the network blocks calls): the room is left or the call hung up,
//     nothing retried, and since 2026-12-08 the line says the call could not get through
//     (calls.unreachable_line: the network or the relay), not 10f's sentence, which blames the
//     server's setup although its credentials came; a connection that did get an address is left
//     alone.
// 13. Calls over a web connection (2026-12-08, TURN over TLS on port 443): routeOfStats reads from
//     the browser's own statistics how a connected call reaches the relay; over TLS or TCP the call
//     bar's route line shows calls.route_tls_line and the chat says it once per call or room; over
//     UDP nothing is said, and the next call starts without the line.
//  1-6 are the Private mode, everyone's default. Since 2026-10-22 (10p) a person may choose how
//  their calls connect (/shared/call-connection.js, words from /data/net/call_connection.json):
//  7. The module: three modes, an unknown one Private, the protected setup always Private, and the
//     settings each mode builds a connection with.
//  8. Direct: a room's and a call's connections are built from the same credentials with
//     iceTransportPolicy 'all', so this device's own addresses are offered too.
//  9. Direct, also asking a public service: the one picked (else the first listed) is added after
//     the relay's; Direct alone never names one.
// 10. Direct and no credentials: the Direct line once (never 10f's sentence), the room is not left,
//     its connections are built device to device and an offer is answered, and gathering that ends
//     with no relayed address tears nothing down.
// 11. The protected setup: relay only whatever this device chose.
// 12. Settings > Safety: the three choices in the data file's words with each summary shown, the
//     choice kept on this device, the service picker in the third mode, and under the protected
//     setup only Private can be picked.
//
// Red first, 2026-10-22, each with HOS_WEB_DIR at a copy of web/ holding the mutation named:
//  callRtcConfig building relay only whatever the mode: 8 "the relay's credentials, every kind of
//  address offered", 9 "the service picked: cloudflare", 10 "a connection to Ann";
//  callConnectionMode passing false for the protected setup: 11 "relay only under the protected
//  setup"; joinVoiceRoom leaving the room without credentials in every mode: 10 "the Direct line,
//  in the chat"; drawCallConnection never disabling the other choices: 12 "only Private".
//
// Red first, 2026-10-09: each run with HOS_WEB_DIR at a copy of web/ holding the mutation named,
// and seen failing with the assertion named (each passing again on the real web/):
//  1: HEAD's web/ (before step E): "no Google STUN host under web/" (chat-voice-rooms.js); the same
//     with its two Google lines taken out: "chat-voice-rooms.js does not fetch
//     /api/turn-credentials"; a fetch of it added at load to chat-p2p.js (ownDeviceRtcConfig()):
//     "no call or room fetches /api/turn-credentials".
//  2: HEAD's web/: "the join, then this room's call_credentials, in that order" (no request went
//     out). connectToRoomPeer building `new RTCPeerConnection({ iceServers: [] })` instead of
//     relayOnlyRtcConfig(creds): "built from exactly the reply, relay only"; relayOnlyRtcConfig
//     without its iceTransportPolicy line: the same assertion, here and in test 3.
//  3: acceptIncomingCall without its callCredentialsFor line: "accept, then this call's
//     call_credentials"; setupPeerConnection not awaiting credentials (building at once): "no peer
//     connection before the reply".
//  4: joinVoiceRoom without its `if (!creds)` line: "the sentence, in the chat"; joinVoiceRoom
//     asking for the microphone before the credentials: "no microphone" (and "no microphone before
//     the reply" in test 2); requestCallCredentials's timer not set: "the sentence, in the chat"
//     (nothing ended the wait); callCredentialsFromReply not checking `credential`: "a reply
//     without a credential is no credentials".
//  5: HEAD's web/: "no direct-connection offer to a group member" (the mesh offered to the member
//     whose key sorts below mine); initDataChannel without its mayLinkDirectly line, with the old
//     mesh call put back in _p2pRefresh: the same assertion (with the mesh put back but that line
//     kept, the test passes: initDataChannel refuses on its own); mayAnswerDirectOffer also true
//     for a contact: "a contact's offer is not answered, nor a group member's".
//  6: the room's end-of-gathering check taken out: "one that got none: the sentence"; the call's:
//     "the sentence"; the room's candidate count taken out: "a connection that got an address from
//     the forwarder goes on".
//
// Red first, 2026-12-08, the same way:
//  6: roomCannotConnect and callCannotConnect ignoring `unreachable` (always 10f's sentence): "one
//     that got none: the could-not-get-through line" (the room's, the first assertion to meet it).
// 13: routeOfStats reading the remote candidate instead of the local one: "Chromium's report: tls"
//     ('udp' !== 'tls'); noteCallRoute never calling `show`: "the call bar's route line" (the line stayed
//     hidden); resetCallState not clearing it: "the next call starts without the line" (false !== true).

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const { MEMBER_SCRIPTS } = require("./members-web.js");

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, "..", "..", "web");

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

// An element that keeps what is written to it (text, classes, children, style) and absorbs the rest.
function fakeElement(tag) {
  const classes = new Set();
  const own = {
    tag, children: [], style: {}, dataset: {}, className: "", textContent: "", innerHTML: "", value: "",
    classList: {
      add: (...c) => c.forEach((x) => classes.add(x)),
      remove: (...c) => c.forEach((x) => classes.delete(x)),
      toggle: (c, force) => { const on = force === undefined ? !classes.has(c) : !!force; if (on) classes.add(c); else classes.delete(c); return on; },
      contains: (c) => classes.has(c),
    },
  };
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

// The document: one kept element per id; no element matches a selector.
function fakeDocument() {
  const byId = new Map();
  return new Proxy({}, {
    get(_t, prop) {
      if (prop === "createElement") return fakeElement;
      if (prop === "getElementById") return (id) => { if (!byId.has(id)) byId.set(id, fakeElement(id)); return byId.get(id); };
      if (prop === "querySelectorAll") return () => [];
      if (prop === "querySelector") return () => null;
      if (prop === "hidden") return false;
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

function fakeSocket() {
  return { readyState: 1, sent: [], send(s) { this.sent.push(JSON.parse(s)); }, close() {} };
}

const ME = "a1".repeat(32);
const ANN = "b2".repeat(32);
const BEN = "c3".repeat(32);
const CONTACT = "d4".repeat(32);
const CALLER = "f6".repeat(32);
const GROUP_MATE = "07".repeat(32); // sorts below ME, so the old mesh had me offer to them
const ROOM = "7";
const TURN_URL = "turn:calls.example.org:3478?transport=udp";
const STUN_URL = "stun:calls.example.org:3478";
const OWN_STUN = "stun:ours.example.org:3478";
const SENTENCE = "Calls go through the server to keep your address private; this server is not set up for that yet.";

// The page's asynchronous work settles in microtasks and setImmediate turns (no WebCrypto is
// loaded here, but the counter is kept from block-web.test.js so a page that starts using it is
// still waited for): wait until it has been idle for a dozen turns rather than a fixed count.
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

// The words and the public services both apps read (10p).
const CALL_WORDS_FILE = process.env.HOS_DATA_DIR
  ? path.join(process.env.HOS_DATA_DIR, "net", "call_connection.json")
  : path.join(__dirname, "..", "..", "data", "net", "call_connection.json");

// opts.mode / opts.publicStun: this device's kept call connection setting (10p), set before the
// page loads; opts.protectedOn: the protected setup on.
function loadChat(opts = {}) {
  const pcs = [];
  const fetches = [];
  const media = { asked: 0 };
  const timers = [];
  const intervals = [];
  const appended = [];
  // Every peer connection the page builds, with the settings it was built with.
  function FakePeerConnection(config) {
    pcs.push(this);
    this.config = JSON.parse(JSON.stringify(config === undefined ? null : config));
    this.connectionState = "new";
    this.iceGatheringState = "new";
    this.remote = null;
    this.addTrack = () => {};
    this.getSenders = () => [];
    this.createOffer = async () => ({ type: "offer", sdp: "v=0 test-offer" });
    this.createAnswer = async () => ({ type: "answer", sdp: "v=0 test-answer" });
    this.setLocalDescription = async () => {};
    this.setRemoteDescription = async (d) => { this.remote = d; };
    this.addIceCandidate = async () => {};
    this.createDataChannel = () => ({ readyState: "connecting", send() {} });
    this.getStats = async () => new Map();
    this.setConfiguration = () => {};
    this.close = () => { this.connectionState = "closed"; };
  }
  const track = { kind: "audio", enabled: true, stop() {}, getSettings: () => ({}) };
  const mediaDevices = {
    getUserMedia: async () => { media.asked++; return { getTracks: () => [track], getAudioTracks: () => [track], getVideoTracks: () => [] }; },
    enumerateDevices: async () => [],
    addEventListener() {},
  };
  const ctx = {
    console: { log() {}, warn() {}, error() {}, info() {}, debug() {} },
    document: fakeDocument(),
    navigator: new Proxy({}, { get: (_t, p) => (p === "mediaDevices" ? mediaDevices : anything()), has: () => true }),
    location: { hash: "", host: "localhost", hostname: "localhost", protocol: "https:", pathname: "/chat", search: "", reload() {} },
    localStorage: fakeStorage(),
    sessionStorage: fakeStorage(),
    // No network but the server's own STUN list (a link between my own devices may use it) and
    // the call connection words (10p), read from the real data file.
    fetch: (url) => {
      fetches.push(String(url));
      if (String(url).startsWith("/api/turn-credentials")) {
        return Promise.resolve({ ok: true, json: async () => ({ iceServers: [{ urls: OWN_STUN }], ttl: 3600 }) });
      }
      if (String(url).startsWith("/data/net/call_connection.json")) {
        return Promise.resolve({ ok: true, json: async () => JSON.parse(fs.readFileSync(CALL_WORDS_FILE, "utf8")) });
      }
      return Promise.reject(new Error("no network in tests"));
    },
    // Timers are kept, not run: a test fires the ones it means to (the credentials wait).
    setTimeout: (fn, ms) => { timers.push({ fn, ms: Number(ms) || 0, live: true }); return timers.length; },
    clearTimeout: (id) => { const t = timers[id - 1]; if (t) t.live = false; },
    setInterval: (fn, ms) => { intervals.push({ fn, ms: Number(ms) || 0 }); return 100000 + intervals.length; },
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
    crypto: { subtle: countedSubtle, getRandomValues: (a) => globalThis.crypto.getRandomValues(a), randomUUID: () => globalThis.crypto.randomUUID() },
    btoa: globalThis.btoa,
    atob: globalThis.atob,
    TextEncoder,
    TextDecoder,
    URLSearchParams,
    URL,
  };
  ctx.window = ctx;
  ctx.self = ctx;
  if (opts.mode) ctx.localStorage.setItem("hos_call_connection", opts.mode);
  if (opts.publicStun) ctx.localStorage.setItem("hos_call_public_stun", opts.publicStun);
  vm.createContext(ctx);
  const run = (rel) => vm.runInContext(fs.readFileSync(path.join(WEB, rel), "utf8"), ctx, { filename: rel });
  // In index.html's order. The words first (a copy of web/ from before them has none).
  if (fs.existsSync(path.join(WEB, "shared", "i18n-en.js"))) {
    run("shared/i18n-en.js");
    run("shared/i18n.js");
  }
  run("shared/safe-markup.js"); // as the pages load it first in their <head> (hosOn.attr, hosArg; BUG-331)
  run("shared/events.js");
  run("shared/friend-pass.js");
  run("shared/reach.js");
  run("shared/block.js");
  run("shared/file-transfer.js");
  // How this person's calls connect (10p); a copy of web/ from before it has none.
  if (fs.existsSync(path.join(WEB, "shared", "call-connection.js"))) run("shared/call-connection.js");
  run("shared/chat-access.js"); // who can read and post (2026-11-02), as web/chat/index.html loads it before app.js
  run("shared/chat-commands.js"); // what a typed command is (2026-12-21), as web/chat/index.html loads it before app.js
  run("shared/message-links.js"); // what in a message is a link (2026-12-22), before app.js the same way
  run("shared/names.js"); // the name rules (2026-12-22), the same way
  run("shared/key-store.js");
  for (const rel of MEMBER_SCRIPTS) run(rel); // who is on the server (2026-12-24), before app.js the same way
  run("shared/keys-once.js");
  run("chat/app.js");
  run("chat/chat-my-name.js"); // who I am here, and what a command does
  // Page pieces from scripts this test does not load (chat-ui.js, icons.js, hold-confirm.js).
  for (const name of ["updateStats", "renderServerList", "renderGroupList", "hosIcon", "shortKey", "holdConfirm", "playNotificationChime"]) {
    if (typeof ctx[name] !== "function") ctx[name] = () => "";
  }
  run("chat/chat-groups-p2p.js");
  run("chat/chat-voice-sound.js");
  run("chat/chat-voice-rooms.js");
  run("chat/chat-voice-calls.js");
  run("chat/chat-voice-webrtc.js");
  run("chat/chat-voice-streaming.js");
  run("chat/chat-privacy.js");
  // Device-to-device big files (2026-10-11) answer a dc_offer only for a transfer of theirs: loaded
  // so this test holds them to that (the offers here are no file's).
  run("chat/chat-file-transfer.js");
  run("chat/chat-p2p.js");
  // What is written into the message area (system lines).
  ctx.appendMessage = (el) => { appended.push(el); };
  // The protected setup (chat-protected.js, not loaded here).
  if (opts.protectedOn) ctx.protectedIsOn = () => true;
  const sock = fakeSocket();
  vm.runInContext("(s, me) => { ws = s; myKey = me; myName = 'Me_1'; }", ctx)(sock, ME);
  const handle = async (msg) => { await vm.runInContext("handleMessage", ctx)(msg); await settle(); };
  const fn = (name) => vm.runInContext(name, ctx);
  // Run the kept timers of one delay (the credentials wait), as if that much time had passed.
  const fire = async (ms) => {
    for (const t of timers.filter((x) => x.live && x.ms === ms)) { t.live = false; t.fn(); }
    await settle();
  };
  const waitMs = vm.runInContext("typeof CALL_CREDENTIALS_WAIT_MS === 'number' ? CALL_CREDENTIALS_WAIT_MS : 8000", ctx);
  const status = () => ctx.document.getElementById("ringing-status");
  const said = () => appended.map((e) => String(e.textContent || ""));
  return { ctx, sock, pcs, fetches, media, intervals, handle, fn, fire, waitMs, status, said };
}

// What the relay sends back for a room or a call (10f's reply).
function reply(scope, extra = {}) {
  return { type: "call_credentials", ...scope, urls: [TURN_URL, STUN_URL], username: "1760000000:abc123", credential: "c2VjcmV0LW1hYw==", ttl: 3600, ...extra };
}

// The settings 10f says a room's or call's peer connection is built with.
const RELAY_ONLY = {
  iceServers: [{ urls: [TURN_URL, STUN_URL], username: "1760000000:abc123", credential: "c2VjcmV0LW1hYw==" }],
  iceTransportPolicy: "relay",
};

const ofType = (sock, type) => sock.sent.filter((m) => m.type === type);
const kinds = (sock) => sock.sent.map((m) => m.type + (m.action ? ":" + m.action : "") + (m.signal_type ? ":" + m.signal_type : ""));

function walk(dir) {
  const out = [];
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) out.push(...walk(p));
    else out.push(p);
  }
  return out;
}

test("no Google STUN host anywhere under web/, and no call or room fetches /api/turn-credentials", { timeout: 20000 }, () => {
  const google = /stun\d*\.l\.google\.com|stun:[^\s'"`]*google/i;
  const found = walk(WEB).filter((f) => google.test(fs.readFileSync(f, "latin1")));
  assert.deepStrictEqual(found.map((f) => path.relative(path.join(WEB, ".."), f).replace(/\\/g, "/")), [],
    "no Google STUN host under web/");
  // The voice scripts never name the endpoint (a link between my own devices, in chat-p2p.js, may).
  const voice = fs.readdirSync(path.join(WEB, "chat")).filter((n) => /^chat-voice-.*\.js$/.test(n));
  assert.ok(voice.length >= 4, "the voice scripts were found");
  for (const n of voice) {
    assert.ok(!fs.readFileSync(path.join(WEB, "chat", n), "utf8").includes("/api/turn-credentials"), n + " does not fetch /api/turn-credentials");
  }
  // And loading the page fetches nothing for calls.
  const { fetches } = loadChat();
  assert.deepStrictEqual(fetches.filter((u) => u.includes("turn-credentials")), [], "no call or room fetches /api/turn-credentials");
});

test("joining a voice room asks for its credentials, then connects through the server only", { timeout: 20000 }, async () => {
  const { ctx, sock, pcs, fetches, media, handle, fn } = loadChat();
  ctx._voiceChannels = [{ id: 7, name: "Lounge", participants: [{ public_key: ANN, display_name: "Ann" }] }];

  fn("joinVoiceRoom")(7); // not awaited: it waits for the reply below
  await settle();
  assert.deepStrictEqual(kinds(sock), ["voice_room:join", "call_credentials"], "the join, then this room's call_credentials, in that order");
  assert.deepStrictEqual(ofType(sock, "call_credentials")[0], { type: "call_credentials", room: ROOM }, "exactly 10f's request");
  assert.strictEqual(pcs.length, 0, "no peer connection before the reply");
  assert.strictEqual(media.asked, 0, "no microphone before the reply");

  await handle(reply({ room: ROOM }));
  assert.strictEqual(media.asked, 1, "the microphone once the credentials came");

  // The relay's roster: Ann and me. The page offers to Ann.
  await handle({ type: "voice_channel_list", channels: [{ id: 7, name: "Lounge", participants: [{ public_key: ME, display_name: "Me_1" }, { public_key: ANN, display_name: "Ann" }] }] });
  assert.strictEqual(pcs.length, 1, "one peer connection, to Ann");
  assert.deepStrictEqual(pcs[0].config, RELAY_ONLY, "built from exactly the reply, relay only");
  assert.strictEqual(sock.sent.filter((m) => m.type === "voice_room_signal" && m.signal_type === "offer" && m.to === ANN).length, 1, "the offer to Ann went out");

  // Ben joins and offers to me: answered over a connection built the same way, no second request.
  await handle({ type: "voice_room_signal", from: BEN, to: ME, room_id: ROOM, signal_type: "offer", data: { type: "offer", sdp: "v=0 ben" } });
  assert.strictEqual(pcs.length, 2, "one more peer connection, to Ben");
  assert.deepStrictEqual(pcs[1].config, RELAY_ONLY, "Ben's built the same way");
  assert.strictEqual(sock.sent.filter((m) => m.type === "voice_room_signal" && m.signal_type === "answer" && m.to === BEN).length, 1, "Ben's offer is answered");
  assert.strictEqual(ofType(sock, "call_credentials").length, 1, "one request for the room");
  assert.deepStrictEqual(fetches.filter((u) => u.includes("turn-credentials")), [], "no /api/turn-credentials fetch");
});

test("accepting a call asks for its credentials, then connects through the server only; so does the caller", { timeout: 20000 }, async () => {
  const { ctx, sock, pcs, fetches, media, handle, fn } = loadChat();

  // Called: ring, Accept, then the caller's offer.
  await handle({ type: "voice_call", from: CALLER, from_name: "Caller", to: ME, action: "ring" });
  fn("acceptIncomingCall")();
  await settle();
  assert.deepStrictEqual(kinds(sock), ["voice_call:accept", "call_credentials"], "accept, then this call's call_credentials");
  assert.deepStrictEqual(ofType(sock, "call_credentials")[0], { type: "call_credentials", call: CALLER }, "exactly 10f's request");
  await handle({ type: "webrtc_signal", from: CALLER, to: ME, signal_type: "offer", data: { type: "offer", sdp: "v=0 caller" } });
  assert.strictEqual(pcs.length, 0, "no peer connection before the reply");
  assert.strictEqual(sock.sent.filter((m) => m.signal_type === "answer").length, 0, "no answer before the reply");

  await handle(reply({ call: CALLER }));
  assert.strictEqual(pcs.length, 1, "the call's peer connection");
  assert.deepStrictEqual(pcs[0].config, RELAY_ONLY, "built from exactly the reply, relay only");
  assert.strictEqual(media.asked, 1, "the microphone once");
  assert.strictEqual(sock.sent.filter((m) => m.type === "webrtc_signal" && m.signal_type === "answer" && m.to === CALLER).length, 1, "the offer is answered");
  fn("hangupCall")();
  await settle();

  // Calling: ring Ann; her accept arrives; the page asks, then offers.
  sock.sent.length = 0;
  fn("startCall")(ANN, "Ann");
  await handle({ type: "voice_call", from: ANN, from_name: "Ann", to: ME, action: "accept" });
  assert.deepStrictEqual(kinds(sock), ["voice_call:ring", "call_credentials"], "ring, then (on her accept) this call's call_credentials");
  assert.deepStrictEqual(ofType(sock, "call_credentials")[0], { type: "call_credentials", call: ANN });
  assert.strictEqual(pcs.length, 1, "no new peer connection before the reply");
  await handle(reply({ call: ANN }));
  assert.strictEqual(pcs.length, 2, "the call's peer connection");
  assert.deepStrictEqual(pcs[1].config, RELAY_ONLY, "built from exactly the reply, relay only");
  assert.strictEqual(sock.sent.filter((m) => m.type === "webrtc_signal" && m.signal_type === "offer" && m.to === ANN).length, 1, "the offer went out");
  assert.strictEqual(vm.runInContext("callState", ctx), "in-call");
  assert.deepStrictEqual(fetches.filter((u) => u.includes("turn-credentials")), [], "no /api/turn-credentials fetch");
});

test("no credentials: the sentence, no peer connection, no microphone, and nothing direct", { timeout: 20000 }, async () => {
  // A voice room: no reply comes.
  {
    const { ctx, sock, pcs, media, handle, fn, fire, waitMs, status, said } = loadChat();
    fn("joinVoiceRoom")(ROOM); // not awaited: it waits for the credentials
    await settle();
    await fire(waitMs);
    assert.ok(said().some((t) => t.includes(SENTENCE)), "the sentence, in the chat");
    assert.strictEqual(status().textContent, SENTENCE, "and in the call bar's status line");
    assert.ok(status().classList.contains("active"), "which is shown");
    assert.strictEqual(pcs.length, 0, "no peer connection");
    assert.strictEqual(media.asked, 0, "no microphone");
    assert.deepStrictEqual(kinds(sock), ["voice_room:join", "call_credentials", "voice_room:leave"], "the room is left again");
    assert.strictEqual(ctx._currentRoomId, null);
    // Someone still in the room offers: nothing connects, nothing is asked.
    await handle({ type: "voice_room_signal", from: ANN, to: ME, room_id: ROOM, signal_type: "offer", data: { type: "offer", sdp: "v=0 ann" } });
    assert.strictEqual(pcs.length, 0, "a later offer for the room connects nothing");
    assert.strictEqual(media.asked, 0, "nor asks for the microphone");
  }
  // A call I accepted: no reply comes.
  {
    const { ctx, sock, pcs, media, handle, fn, fire, waitMs, status, said } = loadChat();
    await handle({ type: "voice_call", from: CALLER, from_name: "Caller", to: ME, action: "ring" });
    fn("acceptIncomingCall")();
    await handle({ type: "webrtc_signal", from: CALLER, to: ME, signal_type: "offer", data: { type: "offer", sdp: "v=0 caller" } });
    await fire(waitMs);
    assert.ok(said().some((t) => t.includes(SENTENCE)), "the sentence, in the chat");
    assert.strictEqual(status().textContent, SENTENCE, "and in the call bar's status line");
    assert.strictEqual(pcs.length, 0, "no peer connection");
    assert.strictEqual(media.asked, 0, "no microphone");
    assert.deepStrictEqual(sock.sent.filter((m) => m.type === "voice_call").map((m) => m.action), ["accept", "hangup"], "the call is hung up");
    assert.strictEqual(vm.runInContext("callState", ctx), "idle");
  }
  // A call I made: the reply has no credential in it.
  {
    const { pcs, media, handle, fn, status } = loadChat();
    fn("startCall")(ANN, "Ann");
    await handle({ type: "voice_call", from: ANN, from_name: "Ann", to: ME, action: "accept" });
    await handle(reply({ call: ANN }, { credential: undefined }));
    assert.strictEqual(status().textContent, SENTENCE, "a reply without a credential is no credentials");
    assert.strictEqual(pcs.length, 0, "no peer connection");
    assert.strictEqual(media.asked, 0, "no microphone");
  }
});

test("the group mesh is not opened, nor a contact's channel; a link to my own other device is", { timeout: 20000 }, async () => {
  const { ctx, sock, pcs, intervals, handle, fn } = loadChat();
  // Signed in enough to open a P2P group.
  ctx.pqSignMessage = async () => new Uint8Array(4);
  vm.runInContext("myDilithiumSecret = new Uint8Array(4);", ctx);

  // Open a group; its first load finds no key (no network here) and stops before the members.
  const before = intervals.length;
  fn("openP2pGroup")("g1", "Garden");
  await settle();
  const poll = intervals.slice(before).find((t) => t.ms === 4000);
  assert.ok(poll, "the group's 4-second poll is set");
  // Now the group has its key and roster, with a member online whose key sorts below mine (the
  // old mesh had me offer to them), and the poll runs: the step that opened the mesh.
  Object.assign(ctx.activeP2pGroup, {
    myFp: "fp-me", rekeyChecked: true, epoch: 1, epochKey: new Uint8Array(32),
    fpToName: { "fp-me": "Me_1", "fp-mate": "Mate" }, fpToKey: { "fp-me": ME, "fp-mate": GROUP_MATE },
  });
  await Promise.resolve(poll.fn()).catch(() => {}); // it then fails to decrypt (no modules here); that is not the point
  await settle();
  assert.deepStrictEqual(sock.sent.filter((m) => m.signal_type === "dc_offer"), [], "no direct-connection offer to a group member");
  assert.strictEqual(pcs.length, 0, "and no peer connection");

  // A contact added from their card: nothing is opened to them, and their offer is not answered.
  vm.runInContext("(k) => { p2pContacts[k] = { name: 'Contact', kyber_pub: null, added_at: 1, dc_status: 'idle' }; }", ctx)(CONTACT);
  await fn("initDataChannel")(CONTACT);
  await settle();
  assert.deepStrictEqual(sock.sent, [], "nothing is opened to a contact");
  const dcOffer = (from) => ({ type: "webrtc_signal", from, to: ME, signal_type: "dc_offer", data: JSON.stringify({ type: "offer", sdp: "v=0 x" }) });
  await handle(dcOffer(CONTACT));
  await handle(dcOffer(GROUP_MATE));
  assert.deepStrictEqual(sock.sent.filter((m) => m.signal_type === "dc_answer"), [], "a contact's offer is not answered, nor a group member's");
  assert.strictEqual(pcs.length, 0);

  // My own other device: the link opens, with the server's own STUN list (not relay only).
  await fn("initDataChannel")(ME);
  await settle();
  assert.strictEqual(sock.sent.filter((m) => m.signal_type === "dc_offer" && m.to === ME).length, 1, "the offer to my own device goes out");
  assert.strictEqual(pcs.length, 1);
  assert.deepStrictEqual(pcs[0].config, { iceServers: [{ urls: OWN_STUN }] }, "with the server's own STUN list");
});

// The could-not-get-through line (2026-12-08), as both apps read it.
const EN = JSON.parse(fs.readFileSync(process.env.HOS_DATA_DIR ? path.join(process.env.HOS_DATA_DIR, "i18n", "en.json") : path.join(__dirname, "..", "..", "data", "i18n", "en.json"), "utf8"));
const UNREACHABLE = EN.calls.unreachable_line;
const ROUTE_TLS = EN.calls.route_tls_line;

test("credentials but no address from the forwarder (its port closed, or the network blocks calls): the could-not-get-through line, and the room or call stops", { timeout: 20000 }, async () => {
  const gatheringEnds = (pc) => { pc.iceGatheringState = "complete"; pc.onicegatheringstatechange(); };
  const relayCandidate = { candidate: { toJSON: () => ({ candidate: "candidate:1 1 udp 2 203.0.113.5 50000 typ relay", sdpMid: "0" }) } };
  // A voice room: Ann's connection gathers nothing; Ben's gathered an address and is left alone.
  {
    const { ctx, sock, pcs, handle, fn, status } = loadChat();
    fn("joinVoiceRoom")(ROOM); // not awaited: it waits for the reply below
    await settle();
    await handle(reply({ room: ROOM }));
    await handle({ type: "voice_channel_list", channels: [{ id: 7, name: "Lounge", participants: [{ public_key: ME }, { public_key: BEN }, { public_key: ANN }] }] });
    assert.strictEqual(pcs.length, 2);
    const ben = pcs.find((p) => vm.runInContext("(k) => window._roomPeerConnections[k]", ctx)(BEN) === p);
    const ann = pcs.find((p) => p !== ben);
    ben.onicecandidate(relayCandidate);
    gatheringEnds(ben);
    await settle();
    assert.notStrictEqual(status().textContent, UNREACHABLE, "a connection that got an address from the forwarder goes on");
    assert.strictEqual(ctx._currentRoomId, ROOM);
    gatheringEnds(ann);
    await settle();
    assert.strictEqual(status().textContent, UNREACHABLE, "one that got none: the could-not-get-through line");
    assert.notStrictEqual(UNREACHABLE, SENTENCE, "not 10f's sentence: the server's credentials came");
    assert.strictEqual(sock.sent.filter((m) => m.type === "voice_room" && m.action === "leave").length, 1, "and the room is left");
    assert.ok(pcs.every((p) => p.connectionState === "closed"), "its connections closed, none retried");
    assert.strictEqual(pcs.length, 2, "no other connection made");
  }
  // A call: the same.
  {
    const { ctx, sock, pcs, handle, fn, status } = loadChat();
    fn("startCall")(ANN, "Ann");
    await handle({ type: "voice_call", from: ANN, from_name: "Ann", to: ME, action: "accept" });
    await handle(reply({ call: ANN }));
    assert.strictEqual(pcs.length, 1);
    gatheringEnds(pcs[0]);
    await settle();
    assert.strictEqual(status().textContent, UNREACHABLE, "the could-not-get-through line");
    assert.deepStrictEqual(sock.sent.filter((m) => m.type === "voice_call").map((m) => m.action), ["ring", "hangup"], "the call is hung up");
    assert.strictEqual(vm.runInContext("callState", ctx), "idle");
    assert.strictEqual(pcs.length, 1, "no other connection made");
  }
});

// ── Each person chooses how their calls connect (10p, 2026-10-22) ──

// The words and the public services, as both apps read them.
const CALL_WORDS = JSON.parse(fs.readFileSync(CALL_WORDS_FILE, "utf8"));
const DIRECT_LINE = CALL_WORDS.direct_without_server;
// The settings a Direct mode builds a connection with: the relay's credentials (its turn: and its
// own stun: address), every kind of address offered ('all').
const DIRECT = {
  iceServers: [{ urls: [TURN_URL, STUN_URL], username: "1760000000:abc123", credential: "c2VjcmV0LW1hYw==" }],
  iceTransportPolicy: "all",
};

test("the call connection module: three modes, Private by default, the protected setup always Private", { timeout: 20000 }, () => {
  const C = require(path.join(WEB, "shared", "call-connection.js"));
  assert.deepStrictEqual(C.MODES, ["private", "direct", "direct_public_stun"]);
  assert.deepStrictEqual(CALL_WORDS.modes.map((m) => m.id), C.MODES, "the data file describes the same modes, in order");
  const store = fakeStorage();
  assert.strictEqual(C.readMode(store), "private", "nothing kept: Private");
  store.setItem(C.MODE_KEY, "by_carrier_pigeon");
  assert.strictEqual(C.readMode(store), "private", "an unknown mode is Private");
  assert.ok(C.writeMode(store, "direct") && C.readMode(store) === "direct");
  for (const m of C.MODES) assert.strictEqual(C.effective(m, true), "private", "the protected setup: " + m);
  const creds = { urls: [TURN_URL, STUN_URL], username: "u", credential: "c" };
  assert.deepStrictEqual(C.rtcConfig("private", creds), { iceServers: [{ urls: [TURN_URL, STUN_URL], username: "u", credential: "c" }], iceTransportPolicy: "relay" });
  assert.strictEqual(C.rtcConfig("private", null), null, "Private without credentials connects nothing");
  assert.deepStrictEqual(C.rtcConfig("direct", null), { iceServers: [], iceTransportPolicy: "all" }, "Direct without credentials: device to device");
  const pub = "stun:stun.example.org:3478";
  assert.strictEqual(C.rtcConfig("direct", creds, pub).iceServers.length, 1, "Direct asks no public service");
  assert.deepStrictEqual(C.rtcConfig("direct_public_stun", creds, pub).iceServers[1], { urls: pub }, "the third mode adds it");
  assert.strictEqual(C.publicStunOf(CALL_WORDS, "cloudflare").id, "cloudflare");
  assert.strictEqual(C.publicStunOf(CALL_WORDS, "").id, CALL_WORDS.public_stun[0].id, "the first when none was picked");
  assert.ok(C.isRelayCandidate({ type: "relay" }) && !C.isRelayCandidate({ type: "host" }));
  assert.ok(C.isRelayCandidate({ candidate: "candidate:1 1 udp 2 203.0.113.5 50000 typ relay raddr 0.0.0.0 rport 0" }));
  assert.ok(!C.isRelayCandidate({ candidate: "candidate:1 1 udp 2 192.168.1.4 50000 typ host" }));
});

test("Direct: a room's and a call's connections offer this device's addresses too, still with the relay", { timeout: 20000 }, async () => {
  // A room.
  {
    const { ctx, sock, pcs, handle, fn } = loadChat({ mode: "direct" });
    ctx._voiceChannels = [{ id: 7, name: "Lounge", participants: [{ public_key: ANN, display_name: "Ann" }] }];
    fn("joinVoiceRoom")(7);
    await settle();
    assert.deepStrictEqual(kinds(sock), ["voice_room:join", "call_credentials"], "credentials are still asked for");
    await handle(reply({ room: ROOM }));
    await handle({ type: "voice_channel_list", channels: [{ id: 7, name: "Lounge", participants: [{ public_key: ME }, { public_key: ANN }] }] });
    assert.strictEqual(pcs.length, 1);
    assert.deepStrictEqual(pcs[0].config, DIRECT, "the relay's credentials, every kind of address offered");
  }
  // A call.
  {
    const { pcs, handle, fn } = loadChat({ mode: "direct" });
    fn("startCall")(ANN, "Ann");
    await handle({ type: "voice_call", from: ANN, from_name: "Ann", to: ME, action: "accept" });
    await handle(reply({ call: ANN }));
    assert.strictEqual(pcs.length, 1);
    assert.deepStrictEqual(pcs[0].config, DIRECT, "the call's too");
  }
});

test("Direct, also asking a public service: the one picked is added, and only in that mode", { timeout: 20000 }, async () => {
  for (const [pick, want] of [["cloudflare", "cloudflare"], ["", CALL_WORDS.public_stun[0].id]]) {
    const { pcs, handle, fn } = loadChat({ mode: "direct_public_stun", publicStun: pick });
    fn("startCall")(ANN, "Ann");
    await handle({ type: "voice_call", from: ANN, from_name: "Ann", to: ME, action: "accept" });
    await handle(reply({ call: ANN }));
    assert.strictEqual(pcs.length, 1);
    const url = CALL_WORDS.public_stun.find((s) => s.id === want).url;
    assert.deepStrictEqual(pcs[0].config, { iceServers: DIRECT.iceServers.concat([{ urls: url }]), iceTransportPolicy: "all" }, "the service picked: " + (pick || "none, so the first"));
  }
  // Direct alone never names a public service.
  const { pcs, handle, fn } = loadChat({ mode: "direct", publicStun: "cloudflare" });
  fn("startCall")(ANN, "Ann");
  await handle({ type: "voice_call", from: ANN, from_name: "Ann", to: ME, action: "accept" });
  await handle(reply({ call: ANN }));
  assert.deepStrictEqual(pcs[0].config, DIRECT, "Direct asks no public service");
});

test("Direct and the server cannot relay: device to device, said once, never 10f's sentence", { timeout: 20000 }, async () => {
  const { ctx, sock, pcs, media, handle, fn, fire, waitMs, said } = loadChat({ mode: "direct" });
  fn("joinVoiceRoom")(ROOM);
  await settle();
  await fire(waitMs); // no credentials come
  assert.ok(said().some((t) => t.includes(DIRECT_LINE)), "the Direct line, in the chat");
  assert.ok(!said().some((t) => t.includes(SENTENCE)), "not 10f's sentence");
  assert.strictEqual(ctx._currentRoomId, ROOM, "the room is not left");
  assert.ok(!kinds(sock).includes("voice_room:leave"));
  assert.strictEqual(media.asked, 1, "the microphone is asked for");
  await handle({ type: "voice_channel_list", channels: [{ id: 7, name: "Lounge", participants: [{ public_key: ME }, { public_key: ANN }] }] });
  assert.strictEqual(pcs.length, 1, "a connection to Ann");
  assert.deepStrictEqual(pcs[0].config, { iceServers: [], iceTransportPolicy: "all" }, "device to device only");
  // Ben's offer is answered the same way, and the line is not said again.
  await handle({ type: "voice_room_signal", from: BEN, to: ME, room_id: ROOM, signal_type: "offer", data: { type: "offer", sdp: "v=0 ben" } });
  assert.strictEqual(sock.sent.filter((m) => m.type === "voice_room_signal" && m.signal_type === "answer" && m.to === BEN).length, 1, "Ben's offer is answered");
  assert.strictEqual(said().filter((t) => t.includes(DIRECT_LINE)).length, 1, "said once");
  // Gathering ends with only this device's own address: nothing is torn down.
  pcs[0].onicecandidate({ candidate: { type: "host", toJSON: () => ({ candidate: "candidate:1 1 udp 2 192.168.1.4 50000 typ host", sdpMid: "0" }) } });
  pcs[0].iceGatheringState = "complete";
  pcs[0].onicegatheringstatechange();
  await settle();
  assert.strictEqual(ctx._currentRoomId, ROOM, "still in the room");
  assert.notStrictEqual(pcs[0].connectionState, "closed", "the connection goes on");
});

// Seen red 2026-12-22 before the change, in a call and in a room: the line was said to people whose
// call had just connected. In Chrome the search ends within some 10 ms of the devices finding each
// other, on either side of it, so "connecting" when it ends says nothing yet.
test("BUG-683: Direct, connected before the server's address came: nothing is said against the server", { timeout: 20000 }, async () => {
  const searchEnds = async (chat, state) => {
    const [pc] = chat.pcs;
    pc.connectionState = "connecting";
    pc.iceGatheringState = "complete";
    pc.onicegatheringstatechange();
    await settle();
    assert.ok(!chat.said().some((t) => t.includes(DIRECT_LINE)), "nothing while the devices may still find each other");
    pc.connectionState = state;
    await chat.fire(vm.runInContext("DIRECT_FOUND_WAIT_MS", chat.ctx));
  };
  for (const [state, times] of [["connected", 0], ["closed", 0], ["connecting", 1]]) {
    const call = loadChat({ mode: "direct" });
    call.fn("startCall")(ANN, "Ann");
    await call.handle({ type: "voice_call", from: ANN, from_name: "Ann", to: ME, action: "accept" });
    await call.handle(reply({ call: ANN }));
    await searchEnds(call, state);
    assert.strictEqual(call.said().filter((t) => t.includes(DIRECT_LINE)).length, times, "a call, " + state);
    const room = loadChat({ mode: "direct" });
    room.fn("joinVoiceRoom")(ROOM);
    await settle();
    await room.handle(reply({ room: ROOM }));
    await room.handle({ type: "voice_channel_list", channels: [{ id: 7, name: "Lounge", participants: [{ public_key: ME }, { public_key: ANN }] }] });
    await searchEnds(room, state);
    assert.strictEqual(room.said().filter((t) => t.includes(DIRECT_LINE)).length, times, "a room, " + state);
  }
});

test("the protected setup is always Private, whatever this device chose", { timeout: 20000 }, async () => {
  const { pcs, handle, fn } = loadChat({ mode: "direct_public_stun", protectedOn: true });
  fn("startCall")(ANN, "Ann");
  await handle({ type: "voice_call", from: ANN, from_name: "Ann", to: ME, action: "accept" });
  await handle(reply({ call: ANN }));
  assert.strictEqual(pcs.length, 1);
  assert.deepStrictEqual(pcs[0].config, RELAY_ONLY, "relay only under the protected setup");
});

test("Settings > Safety: the three choices in the data file's words, kept on this device", { timeout: 20000 }, async () => {
  const { ctx, fn } = loadChat();
  // Every element under `el`.
  const all = (el, out = []) => { out.push(el); for (const c of el.children || []) all(c, out); return out; };
  const draw = () => { const box = ctx.document.createElement("div"); fn("drawCallConnection")(box); return all(box); };
  draw(); // the first draw fetches the words
  await settle();
  let els = draw();
  const radios = els.filter((e) => e.type === "radio");
  assert.deepStrictEqual(radios.map((r) => r.value), ["private", "direct", "direct_public_stun"], "three choices");
  assert.deepStrictEqual(radios.map((r) => !!r.checked), [true, false, false], "Private by default");
  const texts = els.map((e) => String(e.textContent || ""));
  for (const m of CALL_WORDS.modes) {
    assert.ok(texts.includes(m.label), "the label of " + m.id);
    assert.ok(texts.includes(m.summary), "and its summary, saying who sees the address: " + m.id);
  }
  assert.ok(!els.some((e) => e.dataset && e.dataset.callPublicStun), "no service picker outside the third mode");
  // Choosing Direct, also asking a public service: kept, and the service picker appears.
  const third = radios[2];
  third.checked = true;
  third.onchange();
  assert.strictEqual(ctx.localStorage.getItem("hos_call_connection"), "direct_public_stun", "kept on this device");
  els = draw();
  const picker = els.find((e) => e.dataset && e.dataset.callPublicStun);
  assert.ok(picker, "the service picker");
  assert.deepStrictEqual(picker.children.map((o) => o.textContent), CALL_WORDS.public_stun.map((s) => s.name), "each service by name");
  picker.value = "cloudflare";
  picker.onchange();
  assert.strictEqual(ctx.localStorage.getItem("hos_call_public_stun"), "cloudflare");
  // The protected setup: only Private can be picked, and it says why.
  ctx.protectedIsOn = () => true;
  els = draw();
  const locked = els.filter((e) => e.type === "radio");
  assert.deepStrictEqual(locked.map((r) => !!r.disabled), [false, true, true], "only Private");
  assert.deepStrictEqual(locked.map((r) => !!r.checked), [true, false, false], "and it is what applies");
  assert.ok(els.some((e) => e.textContent === CALL_WORDS.protected_line), "the protected setup's line");
});

// ── Calls over a web connection (2026-12-08, TURN over TLS on port 443) ──

// A getStats() report as the browser gives it for a call through the relay, the local candidate's
// transport to the relay being `protocol`: Chromium's shape (the transport names the pair in use),
// or Firefox's (the pair marked `selected`, no transport entry).
function statsReport(protocol, shape = "chromium") {
  const entries = [
    ["P1", { id: "P1", type: "candidate-pair", localCandidateId: "L1", remoteCandidateId: "R1", state: "succeeded", nominated: true, selected: shape === "firefox" }],
    ["L1", { id: "L1", type: "local-candidate", candidateType: "relay", relayProtocol: protocol, protocol: "udp" }],
    ["R1", { id: "R1", type: "remote-candidate", candidateType: "relay", relayProtocol: "udp", protocol: "udp" }],
  ];
  if (shape === "chromium") entries.push(["T1", { id: "T1", type: "transport", selectedCandidatePairId: "P1", dtlsState: "connected" }]);
  return new Map(entries);
}

test("calls over a web connection: read from the browser's statistics, said in the call bar and once in the chat", { timeout: 20000 }, async () => {
  const C = require(path.join(WEB, "shared", "call-connection.js"));
  assert.strictEqual(C.routeOfStats(statsReport("tls")), "tls", "Chromium's report: tls");
  assert.strictEqual(C.routeOfStats(statsReport("tcp", "firefox")), "tcp", "Firefox's report: tcp");
  assert.strictEqual(C.routeOfStats(statsReport("udp")), "udp");
  const direct = statsReport("udp");
  direct.get("L1").candidateType = "host";
  assert.strictEqual(C.routeOfStats(direct), null, "not through a relay: no route to name");
  assert.strictEqual(C.routeOfStats(new Map()), null, "an empty report says nothing");
  assert.ok(C.overWebConnection("tls") && C.overWebConnection("tcp") && !C.overWebConnection("udp") && !C.overWebConnection(null));

  // A call that connects over TLS: the bar's line and one chat line; the next call starts without it.
  const { ctx, pcs, handle, fn, said } = loadChat();
  const routeLine = () => ctx.document.getElementById("call-route-line");
  fn("startCall")(ANN, "Ann");
  await handle({ type: "voice_call", from: ANN, from_name: "Ann", to: ME, action: "accept" });
  await handle(reply({ call: ANN }));
  assert.strictEqual(pcs.length, 1);
  pcs[0].getStats = async () => statsReport("tls");
  pcs[0].connectionState = "connected";
  pcs[0].onconnectionstatechange();
  await settle();
  assert.strictEqual(routeLine().textContent, ROUTE_TLS, "the call bar's route line");
  assert.strictEqual(routeLine().hidden, false, "shown");
  pcs[0].onconnectionstatechange(); // a second 'connected' (ICE restarts) says nothing more
  await settle();
  assert.strictEqual(said().filter((t) => t.includes(ROUTE_TLS)).length, 1, "said once in the chat");
  fn("hangupCall")();
  await settle();
  assert.strictEqual(routeLine().hidden, true, "the next call starts without the line");

  // A call over UDP: nothing said.
  const udp = loadChat();
  udp.fn("startCall")(ANN, "Ann");
  await udp.handle({ type: "voice_call", from: ANN, from_name: "Ann", to: ME, action: "accept" });
  await udp.handle(reply({ call: ANN }));
  udp.pcs[0].getStats = async () => statsReport("udp");
  udp.pcs[0].connectionState = "connected";
  udp.pcs[0].onconnectionstatechange();
  await settle();
  assert.notStrictEqual(udp.ctx.document.getElementById("call-route-line").hidden, false, "over UDP no line");
  assert.ok(!udp.said().some((t) => t.includes(ROUTE_TLS)), "and nothing in the chat");

  // A voice room whose connection is over TCP: said once for the room.
  const room = loadChat();
  room.fn("joinVoiceRoom")(ROOM);
  await settle();
  await room.handle(reply({ room: ROOM }));
  await room.handle({ type: "voice_channel_list", channels: [{ id: 7, name: "Lounge", participants: [{ public_key: ME }, { public_key: BEN }, { public_key: ANN }] }] });
  assert.strictEqual(room.pcs.length, 2);
  for (const pc of room.pcs) {
    pc.getStats = async () => statsReport("tcp");
    pc.connectionState = "connected";
    pc.onconnectionstatechange();
  }
  await settle();
  assert.strictEqual(room.said().filter((t) => t.includes(ROUTE_TLS)).length, 1, "said once for the room");
});
