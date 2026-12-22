// The website's voice room follows the server's list of who is in it (2026-12-22).
//
// Run:  node --test scripts/tests/voice-room-list-web.test.js
//
// Why it matters: the server decides who may be in a voice room (src/relay/handlers/voice_access.rs)
// and takes off its list whoever may no longer be there, but the voice goes between the two
// devices, so the page itself has to hang up on them. Before this the page kept every connection it
// had made until the other device ended it.
//
// Seen red 2026-12-22 on the page as it was: "hung up on" failed (the connection stood), "a room that
// is not on my list" failed (still in it, without a microphone yet), and "a new offer" failed (the
// old connection was answered on).

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const WEB = path.join(__dirname, "..", "..", "web");

/** chat-voice-rooms.js alone, with a clock the test moves and connections it can look at. */
function room() {
  const timers = new Map();
  let now = 0;
  let id = 0;
  const pcs = [];
  class PC {
    constructor() { this.connectionState = "new"; this.closed = false; this.remoteDescription = null; pcs.push(this); }
    addTrack() {}
    close() { this.closed = true; }
    async createOffer() { return { type: "offer" }; }
    async createAnswer() { return { type: "answer" }; }
    async setLocalDescription() {}
    async setRemoteDescription(d) { this.remoteDescription = d; }
  }
  const ctx = {
    console: { log() {}, warn() {}, error() {} },
    setTimeout: (fn, ms) => { timers.set(++id, { fn, at: now + ms }); return id; },
    clearTimeout: (t) => timers.delete(t),
    setInterval: () => 0,
    clearInterval: () => {},
    localStorage: { getItem: () => null, setItem() {} },
    sessionStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    document: {
      addEventListener() {}, querySelectorAll: () => [], querySelector: () => null, getElementById: () => null,
      createElement: () => ({ dataset: {}, style: {}, appendChild() {} }), head: { appendChild() {} }, body: { appendChild() {} },
    },
    navigator: {},
    RTCPeerConnection: PC,
    RTCSessionDescription: function (d) { return d; },
    RTCIceCandidate: function (d) { return d; },
    WebSocket: { OPEN: 1 },
    ws: { readyState: 1, sent: [], send(s) { this.sent.push(JSON.parse(s)); } },
    myKey: "me",
    handleMessage: () => {},
    addSystemMessage() {},
    renderServerList() {},
    updateUserList() {},
    hosIcon: () => "",
    esc: (s) => s,
    i18n: { t: (k) => k },
  };
  ctx.window = ctx;
  ctx.addEventListener = () => {};
  vm.createContext(ctx);
  vm.runInContext(fs.readFileSync(path.join(WEB, "chat/chat-voice-rooms.js"), "utf8"), ctx, { filename: "chat-voice-rooms.js" });
  const settle = async () => { for (let i = 0; i < 40; i++) await Promise.resolve(); };
  return {
    ctx,
    pcs,
    settle,
    /** The server's list: `channels` as { id: [keys] }. */
    list: async (channels) => {
      ctx.handleMessage({
        type: "voice_channel_list",
        channels: Object.entries(channels).map(([cid, keys]) => ({ id: cid, name: cid, participants: keys.map((k) => ({ public_key: k, display_name: k })) })),
      });
      await settle();
    },
    /** Move the clock on, running what falls due. */
    wait: async (ms) => {
      now += ms;
      for (const [t, { fn, at }] of Array.from(timers)) if (at <= now && timers.delete(t)) fn();
      await settle();
    },
    /** Be in `rid` with my microphone on and a standing connection to each of `keys`. */
    inRoom: (rid, keys) => {
      ctx._currentRoomId = rid;
      ctx._roomLocalStream = { getTracks: () => [], getAudioTracks: () => [] };
      for (const k of keys) {
        const pc = new PC();
        pc.remoteDescription = { type: "answer" };
        ctx._roomPeerConnections[k] = pc;
      }
    },
  };
}

test("whoever is taken off the room's list is hung up on", async () => {
  const r = room();
  r.inRoom("crew", ["ann", "bo"]);
  const [ann, bo] = r.pcs;
  await r.list({ crew: ["me", "ann"] });
  assert.ok(!bo.closed, "not at once: a dropped connection signs in again within seconds");
  await r.wait(15000);
  assert.ok(bo.closed, "Bo, off the list for fifteen seconds, is hung up on");
  assert.deepStrictEqual(Object.keys(r.ctx._roomPeerConnections), ["ann"], "and Ann is still connected");
  assert.ok(!ann.closed);
});

test("someone back on the list in time keeps their connection", async () => {
  const r = room();
  r.inRoom("crew", ["bo"]);
  await r.list({ crew: ["me"] });
  await r.wait(6000);
  await r.list({ crew: ["me", "bo"] });
  await r.wait(60000);
  assert.ok(!r.pcs[0].closed, "Bo's connection dropped for six seconds and the voice went on");
});

test("a room that is not on my list is left, before the microphone is on too", async () => {
  for (const micOn of [true, false]) {
    const r = room();
    r.inRoom("crew", ["ann"]);
    if (!micOn) r.ctx._roomLocalStream = null;
    await r.list({ lounge: [] });
    assert.strictEqual(r.ctx._currentRoomId, null, `a room that is not on my list is left (microphone ${micOn ? "on" : "not on yet"})`);
    assert.ok(r.pcs[0].closed, "with its connections");
  }
});

/** Answer each request for a room's credentials, as the server would. */
function givesCredentials(r) {
  const send = r.ctx.ws.send;
  r.ctx.ws.send = function (s) {
    send.call(this, s);
    const m = JSON.parse(s);
    if (m.type === "call_credentials") {
      Promise.resolve().then(() => r.ctx.handleMessage({ type: "call_credentials", room: m.room, urls: ["turn:relay.example:3478"], username: "u", credential: "c", ttl: 3600 }));
    }
  };
}

test("a new offer from someone connected before starts a new connection", async () => {
  const r = room();
  r.inRoom("crew", ["bo"]);
  givesCredentials(r);
  r.ctx.handleMessage({ type: "voice_room_signal", from: "bo", to: "me", room_id: "crew", signal_type: "offer", data: { type: "offer" } });
  await r.settle();
  await r.settle();
  assert.ok(r.pcs[0].closed, "a new offer ends the connection that stood");
  assert.strictEqual(r.pcs.length, 2, "and starts another");
  const answers = r.ctx.ws.sent.filter((m) => m.signal_type === "answer");
  assert.strictEqual(answers.length, 1, "which is answered");
});

test("a list without me says the join again, while the room is mine to be in", async () => {
  const r = room();
  r.inRoom("crew", ["ann"]);
  const joins = () => r.ctx.ws.sent.filter((m) => m.type === "voice_room" && m.action === "join").map((m) => m.room_id);
  await r.list({ crew: ["me", "ann"] });
  assert.deepStrictEqual(joins(), [], "I am on it");
  await r.list({ crew: ["ann"] });
  assert.deepStrictEqual(joins(), ["crew"], "I am not, so the join is said again");
});

// Someone whose own connection to the server was down longer than the others wait for them comes back
// to a connection the others ended. Seen red 2026-12-22 without redialRoomPeer: still one connection.
test("a connection that worked is made again when it is lost with both still in the room", async () => {
  for (const [stays, connections] of [[true, 2], [false, 1]]) {
    const r = room();
    r.inRoom("crew", []);
    givesCredentials(r);
    await r.list({ crew: ["me", "zed"] });
    await r.settle();
    assert.strictEqual(r.pcs.length, 1, "Zed is dialled");
    const pc = r.pcs[0];
    pc.connectionState = "connected";
    pc.onconnectionstatechange();
    if (!stays) await r.list({ crew: ["me"] });
    pc.connectionState = "disconnected";
    pc.onconnectionstatechange();
    await r.wait(5000);
    assert.ok(pc.closed, "the lost connection is closed");
    await r.wait(0);
    await r.settle();
    assert.strictEqual(r.pcs.length, connections, stays ? "and Zed, still in the room, is dialled again" : "Zed left: nobody is dialled");
  }
});
