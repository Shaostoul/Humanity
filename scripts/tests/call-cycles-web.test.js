// The website's 1:1 calls, one after another, and its Mute (BUG-458 and BUG-459, 2026-12-03).
//
// Run:  node --test scripts/tests/call-cycles-web.test.js
//
// The operator, testing the phone app against the website on 2026-12-02: after one or two calls,
// calls stopped working, and the website's Mute "seemed to do nothing". What this file holds, in
// web/chat/chat-voice-calls.js:
//
//  1. A ring's 30 s wait belongs to THAT ring. Each startCall set a timer that nothing ever
//     cleared, and all it asked when it fired was "is a ring going out?", so the timer of a call
//     made 30 s ago ended whichever ring was going out now, with "<name> didn't answer.".
//  2. Mute is the person's choice for the call, kept from the moment the call bar shows. The bar
//     shows as soon as a call is accepted, before the microphone is open (the caller's offer has
//     not come yet, and in a call that never connects it never does); Mute then returned without
//     doing or showing anything, and the microphone opened unmuted.
//  3. Mute turns off the track the call's peer connection is SENDING, whatever `localStream`
//     holds, and says so on the bar ("Your microphone is muted", as the desktop app's bar does).
//  4. A microphone that opens late, for a call that has ended, never takes the next call's
//     microphone out of `localStream` (after which Mute found nothing to mute and hanging up left
//     the microphone on).
//  5. A connection that worked and was lost does not end the call (BUG-678, 2026-12-22): one of the
//     two makes a new one, the bar says so meanwhile, and after 30 s without one the call ends.
//  6. Nor does a chat connection that was lost (BUG-679, 2026-12-22): a call that has been connected
//     goes on, says `resume` on the next one, and dials once the server says the call is open.
//
// chat-voice-calls.js runs as it does in the browser, in one global scope (node:vm), over stand-ins
// for what it leans on (the page's elements, the socket, the relay's credentials, the browser's
// RTCPeerConnection and microphone). HOS_WEB_DIR points the test at another copy of web/ (used to
// see it red against the code before the fix).

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const ROOT = path.join(__dirname, "..", "..");
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, "web");
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "i18n", "en.json"), "utf8"));

const ME = "a1".repeat(32);
const BEN = "b2".repeat(32);

/** One element of the page: what the script reads and writes of it. */
function element(id) {
  const classes = new Set();
  return {
    id,
    innerHTML: "",
    textContent: "",
    hidden: id === "call-muted-line" || id === "call-route-line", // as chat/index.html has them
    title: "",
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getAttribute(k) { return k in this.attrs ? this.attrs[k] : null; },
    removeAttribute(k) { delete this.attrs[k]; },
    classList: {
      add: (c) => classes.add(c),
      remove: (c) => classes.delete(c),
      contains: (c) => classes.has(c),
      toggle: (c, on) => { const want = on === undefined ? !classes.has(c) : !!on; if (want) classes.add(c); else classes.delete(c); return want; },
    },
    remove() {},
  };
}

/** A microphone track. */
function track(name) {
  return { kind: "audio", name, enabled: true, stopped: false, stop() { this.stopped = true; } };
}

/** A microphone stream of one track. */
function stream(name) {
  const t = track(name);
  return { name, track: t, getTracks: () => [t], getAudioTracks: () => [t] };
}

/** The page of `me`, in no call yet. */
function loadCalls(me = ME) {
  const els = new Map();
  const timers = [];
  const pcs = [];
  const mic = { waiting: [], opened: [] };
  const pageEvents = {};
  const sock = { readyState: 1, sent: [], send(s) { this.sent.push(JSON.parse(s)); } };
  function FakePeerConnection() {
    this.senders = [];
    this.closed = false;
    this.connectionState = "new";
    this.iceGatheringState = "new";
    this.addTrack = (t) => { this.senders.push({ track: t }); };
    this.getSenders = () => this.senders;
    this.setRemoteDescription = async () => {};
    this.setLocalDescription = async (d) => { this.signalingState = d.type === "offer" ? "have-local-offer" : "stable"; };
    this.createAnswer = async () => ({ type: "answer", sdp: "v=0 answer" });
    this.createOffer = async () => ({ type: "offer", sdp: "v=0 offer" });
    this.addIceCandidate = async () => {};
    this.close = () => { this.closed = true; };
    /** The browser says how the connection is. */
    this.now = (state) => { this.connectionState = state; this.onconnectionstatechange(); };
    pcs.push(this);
  }
  const ctx = {
    console: { log() {}, warn() {}, error() {} },
    document: {
      getElementById(id) { if (!els.has(id)) els.set(id, element(id)); return els.get(id); },
      body: { appendChild() {} },
      addEventListener() {},
      removeEventListener() {},
    },
    navigator: {
      mediaDevices: {
        // Each ask waits until the test opens it (`mic.open(i)`), so a late microphone can be played.
        getUserMedia: () => new Promise((resolve) => {
          const s = stream("mic" + (mic.opened.length + mic.waiting.length + 1));
          mic.waiting.push({ stream: s, resolve });
        }),
      },
    },
    // Timers the test fires by hand.
    setTimeout: (fn, ms) => { timers.push({ fn, ms, cleared: false }); return timers.length; },
    clearTimeout: (id) => { if (timers[id - 1]) timers[id - 1].cleared = true; },
    setInterval: () => 1,
    clearInterval: () => {},
    addEventListener: (name, fn) => { pageEvents[name] = fn; },
    WebSocket: { OPEN: 1 },
    RTCPeerConnection: FakePeerConnection,
    RTCSessionDescription: function (d) { return d; },
    RTCIceCandidate: function (c) { return c; },
    Audio: function () { return { play: () => null, remove() {} }; },
    i18n: { t: (k, v) => String(k.split(".").reduce((o, q) => (o ? o[q] : undefined), EN) || k).replace(/\{\{(\w+)\}\}/g, (_, n) => (v || {})[n]) },
    said: [],
    hos: { heard: {}, on(name, fn) { this.heard[name] = fn; } },
  };
  ctx.window = ctx;
  ctx.HosCallConnection = { isRelayCandidate: () => true };
  vm.createContext(ctx);
  // What app.js and chat-voice-rooms.js give the calls script.
  vm.runInContext(
    `
    var ws = null;
    var myKey = ${JSON.stringify(me)};
    function handleMessage() {}
    function openSocket() {}
    function addSystemMessage(t) { said.push(String(t)); }
    function esc(s) { return String(s == null ? '' : s); }
    function hosIcon() { return ''; }
    function shownName(n) { return String(n); }
    function resolveSenderName(name, key) { return name || String(key).slice(0, 8); }
    function getMicConstraints() { return true; }
    function requestCallCredentials() { return Promise.resolve({ urls: ['turn:relay.example:3478'], username: 'u', credential: 'c' }); }
    async function callRtcConfig(creds) { return creds ? { iceServers: [creds], iceTransportPolicy: 'relay' } : null; }
    function sayCallsNeedServer() { said.push('calls need the server'); }
    function sayCallsDirectOnly() {}
    function sayCallsUnreachable() { said.push('calls cannot get through'); }
    async function noteCallRoute() { return null; }
    `,
    ctx,
  );
  ctx.ws = sock;
  vm.runInContext("ws = window.ws", ctx);
  vm.runInContext(fs.readFileSync(path.join(WEB, "chat", "chat-voice-sound.js"), "utf8"), ctx, { filename: "chat-voice-sound.js" });
  vm.runInContext(fs.readFileSync(path.join(WEB, "chat", "chat-voice-calls.js"), "utf8"), ctx, { filename: "chat-voice-calls.js" });
  const get = (expr) => vm.runInContext(expr, ctx);
  const settle = async () => { for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r)); };
  /** Open the i-th microphone asked for (in the order asked). */
  mic.open = async (i) => {
    const w = mic.waiting[i];
    mic.opened.push(w.stream);
    w.resolve(w.stream);
    await settle();
  };
  const handle = async (msg) => { vm.runInContext("handleMessage", ctx)(msg); await settle(); };
  const el = (id) => ctx.document.getElementById(id);
  /** Run the waits of `ms` that are still going. */
  const pass = async (ms) => {
    const due = timers.filter((t) => t.ms === ms && !t.cleared);
    for (const t of due) { t.cleared = true; t.fn(); }
    await settle();
    return due.length;
  };
  return { ctx, sock, timers, pass, pageEvents, pcs, mic, get, handle, settle, el };
}

const voice = (action, from = BEN) => ({ type: "voice_call", from, from_name: "Ben", to: ME, action });
const signal = (signal_type, data = {}) => ({ type: "webrtc_signal", from: BEN, to: ME, signal_type, data });

// Seen red against web/ before the fix (HOS_WEB_DIR): "the second ring is still going out" ('idle').
test("BUG-458: an earlier call's 30 s ring wait never ends a later ring", async () => {
  const { ctx, sock, timers, get, handle } = loadCalls();
  // Call 1: rings out, is answered, and ends.
  ctx.startCall(BEN, "Ben");
  assert.equal(timers.length, 1, "the ring's 30 s wait");
  await handle(voice("accept"));
  assert.equal(get("callState"), "in-call");
  await handle(voice("hangup"));
  assert.equal(get("callState"), "idle");
  // Call 2 rings out. Call 1's wait runs out now (it was set 30 s before).
  ctx.startCall(BEN, "Ben");
  assert.equal(get("callState"), "ringing-out");
  sock.sent.length = 0;
  timers[0].fn();
  assert.equal(get("callState"), "ringing-out", "the second ring is still going out");
  assert.deepEqual(sock.sent, [], "and nothing told the other person to stop ringing");
  assert.ok(!ctx.said.some((t) => t.includes("didn't answer")), "nor said they did not answer: " + JSON.stringify(ctx.said));
  assert.ok(timers[0].cleared, "a ring that was answered has no wait left");
  // Its own wait still ends it.
  timers[1].fn();
  assert.equal(get("callState"), "idle", "a ring nobody answers ends after its own 30 s");
  assert.equal(sock.sent.length, 1);
  assert.equal(sock.sent[0].action, "hangup");
});

// Seen red against web/ before the fix (HOS_WEB_DIR): "Mute pressed before the microphone is open
// is kept" (isMuted stayed false, the button unchanged).
test("BUG-459: Mute is kept from the moment the call bar shows, and the microphone opens muted", async () => {
  const { ctx, mic, pcs, get, handle, el } = loadCalls();
  await handle(voice("ring"));
  ctx.acceptIncomingCall();
  assert.ok(el("call-bar").classList.contains("active"), "the call bar shows as soon as the call is accepted");
  assert.equal(get("localStream"), null, "the microphone is not open yet: the caller's offer has not come");
  ctx.toggleMute();
  assert.equal(get("isMuted"), true, "Mute pressed before the microphone is open is kept");
  assert.ok(el("mute-btn").classList.contains("muted"), "and the button shows it");
  assert.equal(el("mute-btn").getAttribute("aria-pressed"), "true");
  assert.equal(el("call-muted-line").hidden, false, "and the bar says the microphone is muted");
  assert.equal(el("call-muted-line").textContent, EN.calls.muted_line);
  // The caller's offer arrives; the microphone opens.
  await handle(signal("offer", { type: "offer", sdp: "v=0" }));
  await mic.open(0);
  const sent = pcs[0].getSenders().map((s) => s.track);
  assert.equal(sent.length, 1, "the microphone went onto the call's connection");
  assert.equal(sent[0].enabled, false, "muted from its first moment");
  ctx.toggleMute();
  assert.equal(sent[0].enabled, true, "Unmute turns it on");
  assert.ok(!el("mute-btn").classList.contains("muted"));
  assert.equal(el("call-muted-line").hidden, true);
});

// Seen red against web/ before the fix (HOS_WEB_DIR): "the track the connection sends is off".
test("BUG-459: Mute turns off the track the call's connection is sending", async () => {
  const { ctx, mic, pcs, get, handle, el } = loadCalls();
  await handle(voice("ring"));
  ctx.acceptIncomingCall();
  await handle(signal("offer", { type: "offer", sdp: "v=0" }));
  await mic.open(0);
  const sending = pcs[0].getSenders()[0].track;
  // `localStream` no longer holds the track the connection sends (the fault's shape, whatever
  // made it so).
  vm.runInContext("localStream = null", ctx);
  ctx.toggleMute();
  assert.equal(get("isMuted"), true);
  assert.equal(sending.enabled, false, "the track the connection sends is off");
  assert.ok(el("mute-btn").classList.contains("muted"));
  // Outside a call the button does nothing.
  await handle(voice("hangup"));
  ctx.toggleMute();
  assert.equal(get("isMuted"), false, "no call, nothing to mute");
});

// Seen red against web/ before the fix (HOS_WEB_DIR): "the second call keeps its own microphone"
// (localStream was null).
test("BUG-459: a microphone that opens late for an ended call leaves the next call's alone", async () => {
  const { ctx, mic, pcs, get, handle } = loadCalls();
  // Call 1: accepted, its offer came, its microphone was asked for and has not opened.
  await handle(voice("ring"));
  ctx.acceptIncomingCall();
  await handle(signal("offer", { type: "offer", sdp: "v=0" }));
  assert.equal(mic.waiting.length, 1);
  await handle(voice("hangup"));
  // Call 2, the same way; its microphone opens first.
  await handle(voice("ring"));
  ctx.acceptIncomingCall();
  await handle(signal("offer", { type: "offer", sdp: "v=0" }));
  assert.equal(mic.waiting.length, 2);
  await mic.open(1);
  const second = mic.waiting[1].stream;
  assert.equal(get("localStream"), second);
  // Call 1's microphone opens now.
  await mic.open(0);
  assert.ok(mic.waiting[0].stream.track.stopped, "the ended call's microphone is closed at once");
  assert.equal(get("localStream"), second, "the second call keeps its own microphone");
  ctx.toggleMute();
  assert.equal(second.track.enabled, false, "and Mute mutes it");
  ctx.hangupCall();
  assert.ok(second.track.stopped, "and hanging up closes it");
  assert.ok(pcs.every((p) => p.closed), "every connection made was closed");
});

test("three calls in a row each start clean", async () => {
  const { ctx, mic, pcs, get, handle, el } = loadCalls();
  for (let n = 0; n < 3; n++) {
    if (n % 2 === 0) {
      await handle(voice("ring"));
      ctx.acceptIncomingCall();
      await handle(signal("offer", { type: "offer", sdp: "v=0" }));
    } else {
      ctx.startCall(BEN, "Ben");
      await handle(voice("accept"));
    }
    await mic.open(n);
    assert.equal(get("callState"), "in-call", `call ${n + 1} is up`);
    assert.equal(get("isMuted"), false, `call ${n + 1} starts unmuted`);
    assert.ok(!el("mute-btn").classList.contains("muted"));
    assert.equal(el("call-muted-line").hidden, true);
    assert.equal(pcs.length, n + 1, "one connection a call");
    assert.equal(pcs[n].getSenders()[0].track.enabled, true);
    ctx.toggleMute();
    assert.equal(pcs[n].getSenders()[0].track.enabled, false);
    if (n === 1) ctx.hangupCall(); else await handle(voice("hangup"));
    assert.equal(get("callState"), "idle");
    assert.ok(pcs[n].closed && mic.waiting[n].stream.track.stopped, `call ${n + 1} let go of its connection and microphone`);
  }
});

/** `me` in a call with Ben, connected: they rang and I accepted. */
async function inCall(me = ME) {
  const page = loadCalls(me);
  await page.handle(voice("ring"));
  page.ctx.acceptIncomingCall();
  await page.handle(signal("offer", { type: "offer", sdp: "v=0" }));
  await page.mic.open(0);
  page.pcs[0].now("connected");
  await page.settle();
  page.sock.sent.length = 0;
  page.line = () => (page.el("call-route-line").hidden ? null : page.el("call-route-line").textContent);
  page.sentOf = (what) => page.sock.sent.filter((m) => m.signal_type === what || m.action === what).length;
  return page;
}
const LARGER = "c3".repeat(32); // than Ben's key

// Seen red against web/ before the change (HOS_WEB_DIR): "the call is still on", 'idle'.
test("BUG-678: a call whose connection is lost connects again, with the same microphone", async () => {
  const page = await inCall();
  const { ctx, pcs, mic, get, pass, settle } = page;
  const started = get("callStartTime");
  ctx.toggleMute();
  // A short drop that mends itself changes nothing.
  pcs[0].now("disconnected");
  pcs[0].connectionState = "connected";
  await pass(5000);
  assert.equal(pcs.length, 1, "a drop that mended itself is left alone");
  assert.equal(page.line(), null);
  // One that does not.
  pcs[0].now("disconnected");
  assert.equal(get("callState"), "in-call", "the call is still on");
  await pass(5000);
  assert.ok(pcs[0].closed, "the dead connection is let go");
  assert.equal(page.line(), EN.calls.connecting_again, "and the bar says the call is connecting again");
  assert.equal(await pass(0), 1, "mine is the smaller key: I dial at once");
  assert.equal(pcs.length, 2);
  assert.equal(page.sentOf("offer"), 1, "Ben is offered the new connection");
  assert.equal(mic.waiting.length, 1, "the microphone is not asked for again");
  const sending = pcs[1].getSenders()[0].track;
  assert.ok(sending === mic.waiting[0].stream.track && !sending.stopped, "the one in use goes onto it");
  assert.equal(sending.enabled, false, "still muted");
  await page.handle(signal("answer", { type: "answer", sdp: "v=0" }));
  pcs[1].now("connected");
  await settle();
  assert.equal(page.line(), null, "connected: the line goes");
  assert.equal(await pass(30000), 0, "and nothing is left waiting to end the call");
  assert.equal(get("callState"), "in-call");
  assert.equal(get("callStartTime"), started, "the call's clock ran on");
  assert.equal(page.sentOf("hangup"), 0);
});

// Seen red with both keys dialling at once: "the larger key waits for Ben", left 1.
test("BUG-678: the larger key waits for the other to dial, and takes their connection", async () => {
  const page = await inCall(LARGER);
  const { pcs, pass, get } = page;
  pcs[0].now("failed");
  await pass(0);
  assert.equal(page.sentOf("offer"), 0, "the larger key waits for Ben");
  await page.handle(signal("offer", { type: "offer", sdp: "v=0 again" }));
  assert.equal(page.sentOf("answer"), 1, "Ben dialled: he is answered");
  assert.equal(await pass(8000), 0, "and I do not dial as well");
  pcs[1].now("connected");
  assert.equal(page.line(), null);
  // Lost again, and Ben did not reach me: I dial.
  pcs[1].now("failed");
  await pass(8000);
  assert.equal(page.sentOf("offer"), 1);
  assert.equal(get("callState"), "in-call");
});

// Seen red with an offer in a call making a second connection beside the first, "ours is let go"; and
// with the keys not compared, "theirs is not answered as well", 2.
test("BUG-678: their new connection takes the place of one I had not missed yet", async () => {
  const page = await inCall();
  const { pcs, pass, get, mic } = page;
  await page.handle(signal("offer", { type: "offer", sdp: "v=0 again" }));
  assert.ok(pcs[0].closed, "ours is let go");
  assert.equal(page.sentOf("answer"), 1);
  assert.equal(mic.waiting.length, 1);
  assert.ok(!mic.waiting[0].stream.track.stopped, "the microphone goes on");
  // It comes to nothing: the call worked once, so it is given its time.
  pcs[1].now("failed");
  assert.equal(get("callState"), "in-call");
  // Both dialled at once: the smaller key's (mine) stands.
  await pass(8000);
  assert.equal(page.sentOf("offer"), 1);
  await page.handle(signal("offer", { type: "offer", sdp: "v=0 theirs" }));
  assert.equal(page.sentOf("answer"), 1, "theirs is not answered as well");
  assert.ok(!pcs[2].closed);
});

// Seen red with nothing ending the wait: still 'in-call'; and with no second try, "try 1", 'idle'.
test("BUG-678: a call that cannot connect again ends after 30 s, and says why", async () => {
  const page = await inCall();
  const { ctx, pcs, pass, get, mic } = page;
  pcs[0].now("failed");
  for (let n = 1; n < 4; n++) {
    // The network is away: no address of the server's, so nothing can connect. Tried again in a while.
    await pass(n === 1 ? 0 : 8000);
    pcs[n].iceGatheringState = "complete";
    pcs[n].onicegatheringstatechange();
    assert.equal(get("callState"), "in-call", "try " + n);
  }
  assert.equal(await pass(30000), 1, "nothing connected in 30 s: the call is over");
  assert.equal(get("callState"), "idle");
  assert.equal(page.sentOf("hangup"), 1, "Ben is told");
  assert.ok(mic.waiting[0].stream.track.stopped, "the microphone closes");
  assert.equal(ctx.said.at(-1), EN.calls.ended_disconnected.replace("{{name}}", "Ben"));
  assert.equal(page.line(), null);
  assert.equal(await pass(8000), 0, "and nobody is dialled any more");
});

// Seen red with nothing said on leaving, "leaving the page tells Ben", and with the call only cleared
// away here, "and Ben is told": 0 for each, not 1.
test("BUG-678: a call that never connected ends at once, and leaving the page hangs up", async () => {
  const page = loadCalls();
  await page.handle(voice("ring"));
  page.ctx.acceptIncomingCall();
  await page.handle(signal("offer", { type: "offer", sdp: "v=0" }));
  await page.mic.open(0);
  page.pcs[0].onicecandidate({ candidate: { toJSON: () => ({}) } });
  page.pcs[0].now("failed");
  assert.equal(page.get("callState"), "idle", "there was nothing to connect again");
  assert.equal(page.sock.sent.filter((m) => m.action === "hangup").length, 1, "and Ben is told");
  const up = await inCall();
  up.pageEvents.pagehide();
  assert.equal(up.sentOf("hangup"), 1, "leaving the page tells Ben");
  assert.equal(up.get("callState"), "idle");
});

/** The chat connection is lost. */
async function goAway(page) {
  page.get("openSocket()");
  page.sock.readyState = 3;
  page.sock.onclose();
  await page.settle();
}

/** A new chat connection, signed in. */
async function comeBack(page) {
  page.sock.readyState = 1;
  page.ctx.hos.heard["socket-identified"]();
  await page.settle();
}

test("BUG-679: a call goes on when the chat connection is lost, and says so on the next one", async () => {
  const page = await inCall();
  await goAway(page);
  assert.equal(page.get("callState"), "in-call", "the call's own connection still carries it");
  assert.ok(!page.pcs[0].closed && page.line() === null, "and nothing about it changes");
  await comeBack(page);
  assert.equal(page.sentOf("resume"), 1, "the server hears that the call is still going");
  await page.handle(voice("resume"));
  assert.equal(await page.pass(0), 0, "nothing was lost, so nobody is dialled");
  // A server that restarted took the call's own connection with it. The next one needs credentials of
  // the new server's.
  page.get("requestCallCredentials = () => { said.push('asked'); return Promise.resolve({ urls: ['turn:x:1'], username: 'new', credential: 'c' }); }");
  page.pcs[0].now("failed");
  assert.equal(await page.pass(0), 1, "mine is the smaller key: I dial at once");
  assert.deepEqual([page.ctx.said.filter((s) => s === "asked").length, page.sentOf("offer")], [1, 1], "with credentials asked for anew");
});

test("BUG-679: with the chat connection away nobody is dialled until the server has the call open", async () => {
  for (const [me, ms] of [[ME, 0], [LARGER, 8000]]) {
    const page = await inCall(me);
    await goAway(page);
    page.pcs[0].now("failed");
    assert.equal(page.line(), EN.calls.connecting_again, "the bar says it is connecting again");
    await page.pass(0);
    await page.pass(8000);
    assert.equal(page.pcs.length, 1, "no connection is made that nobody would hear of");
    await comeBack(page);
    await page.pass(0);
    assert.equal(page.pcs.length, 1, "nor before the server's word");
    await page.handle({ ...voice("resume"), from: "ff".repeat(32) });
    assert.equal(await page.pass(ms), 0, "somebody else's is not it");
    await page.handle(voice("resume"));
    assert.equal(await page.pass(ms), 1, "then this side dials, in its turn");
    assert.equal(page.sentOf("offer"), 1);
  }
});

test("BUG-679: an offer that reached nobody is made again when the other is back", async () => {
  const page = await inCall();
  page.pcs[0].now("failed");
  await page.pass(0);
  assert.equal(page.sentOf("offer"), 1, "sent while Ben's chat connection was away");
  await page.handle(voice("resume"));
  await page.pass(0);
  assert.ok(page.pcs[1].closed && page.pcs.length === 3, "a new one takes its place");
  assert.equal(page.sentOf("offer"), 2);
  // One nobody answers no longer stands in the way of theirs, though mine is the smaller key.
  page.get("{ const now = Date.now(); Date.now = () => now + 7000; }");
  await page.handle(signal("offer", { type: "offer", sdp: "v=0 theirs" }));
  assert.ok(page.pcs[2].closed && page.sentOf("answer") === 1, "theirs is answered");
});

test("BUG-679: credentials refused while connecting again are asked for once more, not the end", async () => {
  const page = await inCall();
  page.get("callCredentials = null; requestCallCredentials = () => Promise.resolve(null)");
  page.pcs[0].now("failed");
  await page.pass(0);
  assert.equal(page.get("callState"), "in-call");
  assert.deepEqual([...page.ctx.said], [], "it does not say that calls are not set up here");
  page.get("requestCallCredentials = () => Promise.resolve({ urls: ['turn:x:1'], username: 'u', credential: 'c' })");
  await page.pass(8000);
  assert.equal(page.sentOf("offer"), 1, "the next try has them");
});

test("BUG-679: a ring, and a call not connected yet, end with the chat connection as before", async () => {
  const ringing = loadCalls();
  ringing.ctx.startCall(BEN, "Ben");
  await goAway(ringing);
  assert.equal(ringing.get("callState"), "idle", "a ring");
  const early = loadCalls();
  await early.handle(voice("ring"));
  early.ctx.acceptIncomingCall();
  await goAway(early);
  assert.equal(early.get("callState"), "idle", "a call that never connected");
  await comeBack(early);
  assert.equal(early.sock.sent.filter((m) => m.action === "resume").length, 0);
});
