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
    hidden: id === "call-muted-line",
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

function loadCalls() {
  const els = new Map();
  const timers = [];
  const pcs = [];
  const mic = { waiting: [], opened: [] };
  const sock = { readyState: 1, sent: [], send(s) { this.sent.push(JSON.parse(s)); } };
  function FakePeerConnection() {
    this.senders = [];
    this.closed = false;
    this.connectionState = "new";
    this.iceGatheringState = "new";
    this.addTrack = (t) => { this.senders.push({ track: t }); };
    this.getSenders = () => this.senders;
    this.setRemoteDescription = async () => {};
    this.setLocalDescription = async () => {};
    this.createAnswer = async () => ({ type: "answer", sdp: "v=0 answer" });
    this.createOffer = async () => ({ type: "offer", sdp: "v=0 offer" });
    this.addIceCandidate = async () => {};
    this.close = () => { this.closed = true; };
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
    setTimeout: (fn) => { timers.push({ fn, cleared: false }); return timers.length; },
    clearTimeout: (id) => { if (timers[id - 1]) timers[id - 1].cleared = true; },
    setInterval: () => 1,
    clearInterval: () => {},
    WebSocket: { OPEN: 1 },
    RTCPeerConnection: FakePeerConnection,
    RTCSessionDescription: function (d) { return d; },
    RTCIceCandidate: function (c) { return c; },
    Audio: function () { return { play: () => null, remove() {} }; },
    i18n: { t: (k, v) => String(k.split(".").reduce((o, q) => (o ? o[q] : undefined), EN) || k).replace(/\{\{(\w+)\}\}/g, (_, n) => (v || {})[n]) },
    said: [],
  };
  ctx.window = ctx;
  ctx.HosCallConnection = { isRelayCandidate: () => true };
  vm.createContext(ctx);
  // What app.js and chat-voice-rooms.js give the calls script.
  vm.runInContext(
    `
    var ws = null;
    var myKey = ${JSON.stringify(ME)};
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
    `,
    ctx,
  );
  ctx.ws = sock;
  vm.runInContext("ws = window.ws", ctx);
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
  return { ctx, sock, timers, pcs, mic, get, handle, settle, el };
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
