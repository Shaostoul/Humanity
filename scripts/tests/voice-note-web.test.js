// Voice messages in the website chat (2026-12-08, docs/design/voice-messages.md):
// web/chat/chat-voice-notes.js, the twin of the desktop app's src/gui/pages/chat/voice_note.rs,
// and the marker and the put flag in web/chat/crypto.js.
//
// Run: node --test scripts/tests/voice-note-web.test.js
//
// What it proves:
//  1. The rules: the built-in copy is data/chat/voice_messages.json's numbers, and a rules file the
//     desktop's parse_rules refuses is refused here too. What a minute costs at each level is the
//     desktop's figure (about 95 KB and 125 KB).
//  2. The marker: crypto.js builds scripts/tests/fixtures/file-marker-voice.json's marker byte for
//     byte from its meta, and reads every marker there as the length (or the file card) it says.
//  3. The put flag: a DM whose text is a voice marker goes with `voice_message: true` on the put to
//     the other person and never on my own copy; typed words and an ordinary file's marker never
//     carry it.
//  4. The Voice button shows only in a direct message or a group (never a room or the scratch pad).
//  5. Hold, slide, tap and the keyboard, as the desktop's `press`, with fake timers and a fake
//     MediaRecorder serving a REAL Chrome recording (scripts/tests/fixtures/voice-note-chrome.webm):
//     held past tap_ms and let go, it sends the browser's own packets rewrapped as Ogg (1,500 ms);
//     let go sooner, it records on without holding (the click that press ends with is not a second
//     tap) until Voice again, Send or Cancel; slid further than slide_cancel_points, letting go
//     throws it away, and sliding back sends again; Enter or Space (a click with no press) records
//     without holding. The microphone is asked for with echo cancelling, noise suppression and one
//     channel, MediaRecorder for `audio/webm;codecs=opus` at the chosen level's bitrate.
//  6. The rules people meet: too short, too big (its size and the limit in words), waiting for the
//     file before it, the longest reached (sent, and said), the conversation left or a call started
//     (thrown away, nothing sent); a browser that cannot record WebM Opus says so and never asks
//     for the microphone; the microphone refused or missing each has its words.
//  7. The player: nothing is fetched until Play; Play opens it once and plays it with an <audio>
//     element when the browser plays Ogg Opus, else through WebCodecs and WebAudio (the decoded
//     sound exactly as long as the file says), else says this browser cannot play it and fetches
//     nothing; one plays at a time; a click along the bar jumps there; a file bigger than any voice
//     message may be, or a damaged one, is never played. A voice message not accepted asks first.
//  8. Settings > Files in messages: the level row names each level with what a minute costs, and
//     the choice is kept on this device and used for the next recording.
//
// HOS_WEB_DIR points it at another copy of web/ (used to see each test red).
//
// Seen red 2026-12-08, one break at a time in a copy of web/ named by HOS_WEB_DIR:
//  - chat-voice-notes.js with SWALLOW_CLICK_MS 0 (the click a short press ends with taken as a
//    second tap): "a short press records without holding" failed ("it records on without holding").
//  - the slide check never setting slidAway: "slid away and let go: thrown away; slid back: sent"
//    failed ("the bar says letting go cancels").
//  - canRecord not asking isTypeSupported: "a browser that cannot record WebM Opus says so" failed
//    ('{"noWebm":true}: the microphone was not asked for').
//  - offeredHere also taking 'scratch': "the Voice button shows only in a DM or a group" failed
//    ('"scratch"').
//  - crypto.js without the voice_message line in pqBuildDmPuts: "the put to the other person says
//    voice_message for a voice marker only" failed ("the put to the other person says
//    voice_message").
//  - drawPlayer opening the file as it is drawn: both player tests failed ("nothing is fetched
//    until Play", "played from the start").
//  - the BUILT_IN copy's tap_ms 300: "the built-in rules are the data file's" failed ("the built-in
//    copy is data/chat/voice_messages.json").

"use strict";

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const ROOT = path.join(__dirname, "..", "..");
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, "web");
const V = require(path.join(WEB, "chat", "chat-voice-notes.js"));
const O = require(path.join(WEB, "shared", "ogg-opus.js"));
const RULES = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "chat", "voice_messages.json"), "utf8"));
const MARKERS = JSON.parse(fs.readFileSync(path.join(__dirname, "fixtures", "file-marker-voice.json"), "utf8"));
const CHROME = fs.readFileSync(path.join(__dirname, "fixtures", "voice-note-chrome.webm"));
const WEB_OGG = fs.readFileSync(path.join(__dirname, "fixtures", "voice-note-web.opus"));

/** After a hold ends, the click its press ends with is swallowed for this long (chat-voice-notes.js). */
const SWALLOW = 600;
const settle = async (n = 6) => { for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r)); };
const same = (a, b) => Buffer.from(a).equals(Buffer.from(b));

// ── 1. The rules ────────────────────────────────────────────────────────

test("the built-in rules are the data file's, and a broken rules file is refused", () => {
  const { about, ...numbers } = RULES;
  assert.ok(about, "the data file says what each number is for");
  assert.deepEqual(JSON.parse(JSON.stringify(V.BUILT_IN)), numbers, "the built-in copy is data/chat/voice_messages.json");
  assert.ok(V.rulesFrom(RULES), "the data file reads");
  const broken = (change) => V.rulesFrom(Object.assign(JSON.parse(JSON.stringify(RULES)), change));
  assert.equal(broken({ levels: [] }), null, "no levels");
  assert.equal(broken({ default_level: "loud" }), null, "a default it does not list");
  assert.equal(broken({ min_ms: 300000 }), null, "a shortest as long as the longest");
  assert.equal(broken({ tap_ms: 0 }), null);
  assert.equal(broken({ slide_cancel_points: 0 }), null);
  assert.equal(broken({ levels: [{ id: "big", bitrate_bps: 64000, label_key: "a", hint_key: "b" }], default_level: "big" }), null, "a level a voice message cannot be");
  assert.equal(broken({ max_bytes_per_second: 1500 }), null, "a level the size cap would refuse");
  assert.equal(V.maxBytes(RULES), 300 * 3400);
  assert.deepEqual(RULES.levels.map(V.kbPerMinute), [95, 125], "about 95 KB and 125 KB a minute, as the desktop says");
  assert.equal(V.levelOf(RULES, "clearer").bitrate_bps, 16000);
  assert.equal(V.levelOf(RULES, "").id, "smaller", "the default for none chosen");
  assert.equal(V.levelOf(RULES, "nonsense").id, "smaller");
  assert.equal(V.clock(65000), "1:05");
  assert.equal(V.clock(300000), "5:00");
  assert.deepEqual([V.sizeWords(900), V.sizeWords(19034), V.sizeWords(3 * 1024 * 1024)], ["900 bytes", "19 KB", "3.0 MB"], "sizes as the desktop says them");
});

// ── 2 and 3. The marker and the put flag (crypto.js) ────────────────────

function loadCrypto() {
  const ctx = {
    console: { log() {}, warn() {}, error() {}, info() {} },
    btoa: globalThis.btoa, atob: globalThis.atob, TextEncoder, TextDecoder,
    crypto: globalThis.crypto, Uint8Array, JSON,
    hosKeyCards: { sealingKey: () => "KYBER-THEIRS", ensure: async () => "KYBER-THEIRS" },
    // Stand-ins: "sealing" names the key and carries the plaintext, "signing" returns the words.
    pqDmSeal: async (kyber, plain) => ({ ek_ct_b64: kyber, nonce_b64: "n", ct_b64: Buffer.from(plain).toString("base64") }),
    pqSignMessage: async (_sk, bytes) => new Uint8Array(bytes.slice(0, 8)),
  };
  ctx.window = ctx;
  vm.createContext(ctx);
  vm.runInContext(fs.readFileSync(path.join(WEB, "chat", "crypto.js"), "utf8"), ctx, { filename: "crypto.js" });
  vm.runInContext("myDilithiumPublicHex = 'aa'.repeat(32); myDilithiumSecret = new Uint8Array(4); myKyberPublicBase64 = 'KYBER-MINE';", ctx);
  return ctx;
}

test("the marker fixture: crypto.js builds and reads it as the desktop app does", () => {
  const c = loadCrypto();
  assert.equal(c.FILE_MARKER, MARKERS.marker);
  for (const b of MARKERS.built) {
    const { voice, ...file } = b.meta;
    assert.equal(c.pqBuildVoiceMarker(file, voice.ms), b.text, `${b.name}: the marker both apps build`);
    assert.equal(c.pqBuildFileMarker(b.meta), b.text, "the same as the meta written out whole");
    assert.equal(JSON.stringify(c.pqParseFileMarker(b.text)), b.json, "its JSON, fields in the desktop's order");
  }
  for (const r of MARKERS.read) {
    assert.equal(c.pqFileMarkerVoiceMs(r.text), r.voice_ms, `${r.name}: ${r.voice_ms === null ? "a file card" : r.voice_ms + " ms"}`);
  }
  assert.equal(c.pqFileMarkerVoiceMs("hello"), null, "words are not a voice message");
  assert.equal(c.pqFileMetaVoiceMs({ mime: "audio/ogg", voice: { ms: 1.5 } }), null, "nor half a millisecond");
  assert.equal(c.VOICE_MIME, "audio/ogg");
  assert.equal(c.VOICE_FILE_NAME, "voice-message.opus");
});

test("the put to the other person says voice_message for a voice marker only, never my own copy", async () => {
  const c = loadCrypto();
  const ben = "bb".repeat(32);
  const voice = MARKERS.built[0].text;
  const file = MARKERS.read[1].text; // an Ogg file with no voice field: a file card
  const v = await c.pqBuildDmPuts(voice, ben, 1765000000000);
  assert.ok(v && v.recipientPut && v.selfPut, "a voice message builds both puts");
  assert.equal(v.recipientPut.voice_message, true, "the put to the other person says voice_message");
  assert.equal(v.selfPut.voice_message, undefined, "my own copy never does");
  assert.equal(JSON.parse(Buffer.from(JSON.parse(v.recipientPut.content).ct_b64, "base64").toString()).text, voice, "and what is sealed is the marker");
  for (const text of ["hello", file, "[[hum:file:v1]]not base64"]) {
    const p = await c.pqBuildDmPuts(text, ben, 1765000000001);
    assert.equal("voice_message" in p.recipientPut, false, `no flag on ${JSON.stringify(text.slice(0, 24))}`);
  }
});

// ── 4. Where the Voice button shows ─────────────────────────────────────

test("the Voice button shows only in a DM or a group", () => {
  for (const [where, want] of [["dm:" + "bb".repeat(32), true], ["group:g1", true], ["scratch", false], ["", false], ["global", false]]) {
    assert.equal(V.offeredHere(where), want, JSON.stringify(where));
  }
  // refreshButton, through the page's own conversation (chat-messages.js privateConversationNow).
  const btn = { hidden: true };
  const saved = { document: globalThis.document, pcn: globalThis.privateConversationNow };
  try {
    globalThis.document = { getElementById: (id) => (id === "voice-btn" ? btn : null) };
    for (const [where, shown] of [["dm:ab", true], ["global-room", false], ["group:x", true], ["scratch", false]]) {
      globalThis.privateConversationNow = () => (where === "global-room" ? "" : where);
      V.refreshButton();
      assert.equal(btn.hidden, !shown, `${where}: ${shown ? "shown" : "hidden"}`);
    }
  } finally {
    globalThis.document = saved.document;
    globalThis.privateConversationNow = saved.pcn;
  }
});

// ── 5 and 6. The recorder ───────────────────────────────────────────────

/** A recorder with stand-ins for the page: a clock the test moves, a fake microphone and MediaRecorder. */
function rig(opts = {}) {
  const t = { now: 1000, timers: new Map(), id: 0 };
  const log = { media: [], recorders: [], sent: [], notices: [], views: [], tracksStopped: 0 };
  class FakeRecorder {
    static isTypeSupported(type) { return opts.noWebm ? false : type === "audio/webm;codecs=opus"; }
    constructor(stream, o) { this.stream = stream; this.options = o; this.state = "inactive"; log.recorders.push(this); }
    start() { this.state = "recording"; }
    stop() {
      this.state = "inactive";
      setImmediate(() => {
        if (this.ondataavailable) this.ondataavailable({ data: new Blob([opts.recording || CHROME], { type: "audio/webm;codecs=opus" }) });
        if (this.onstop) this.onstop();
      });
    }
  }
  const env = {
    now: () => t.now,
    setInterval: (fn, ms) => { const id = ++t.id; t.timers.set(id, { fn, ms }); return id; },
    clearInterval: (id) => t.timers.delete(id),
    where: "dm:" + "bb".repeat(32),
    conversationNow: () => env.where,
    call: false,
    callActive: () => env.call,
    getUserMedia: async (c) => {
      log.media.push(c);
      if (opts.micError) { const e = new Error("no"); e.name = opts.micError; throw e; }
      return { getTracks: () => [{ stop: () => { log.tracksStopped++; } }] };
    },
    MediaRecorder: opts.noRecorder ? null : FakeRecorder,
    AudioContext: null,
    Blob,
    rules: () => opts.rules || RULES,
    level: () => opts.level || "smaller",
    limit: 6 * 1024 * 1024,
    attachmentLimit: () => env.limit,
    busy: false,
    uploadBusy: () => env.busy,
    sendVoice: async (target, bytes, ms) => { log.sent.push({ target, bytes, ms }); return null; },
    notice: (w) => log.notices.push(w),
    render: (v) => log.views.push(v),
  };
  const rec = V.createRecorder(env);
  const lastView = () => log.views[log.views.length - 1] || { recording: null, line: null };
  const advance = async (ms) => {
    t.now += ms;
    for (const { fn } of [...t.timers.values()]) fn();
    await settle();
  };
  return { rec, env, log, t, lastView, advance, at: (x, y) => ({ x, y, button: 0 }) };
}

/** The packets of an Ogg file, to compare with the Chrome recording's. */
const packetsOf = (ogg) => O.readOggOpus(ogg).packets;
const chromePackets = O.readWebmOpus(CHROME).packets;

test("held past tap_ms and let go: the browser's own packets go, rewrapped as Ogg, 1,500 ms", async () => {
  const r = rig();
  r.rec.pointerDown(r.at(10, 10));
  await settle();
  assert.equal(r.rec.state(), "hold");
  assert.deepEqual(r.log.media, [{ audio: { echoCancellation: true, noiseSuppression: true, channelCount: 1 } }], "the microphone with its own echo cancelling and noise suppression, one channel");
  assert.deepEqual(r.log.recorders[0].options, { mimeType: "audio/webm;codecs=opus", audioBitsPerSecond: 12000 }, "WebM Opus at the Smaller level");
  assert.equal(r.lastView().recording.mode, "hold");
  await r.advance(1600);
  assert.equal(r.lastView().recording.elapsedMs, 1600, "the bar counts how long");
  r.rec.pointerMove(r.at(40, 30)); // within 72 points
  r.rec.pointerUp();
  r.rec.click(); // the click the press ends with
  await settle();
  assert.equal(r.log.sent.length, 1, "sent once");
  const s = r.log.sent[0];
  assert.equal(s.target, "dm:" + "bb".repeat(32), "to the conversation it was made in");
  assert.equal(s.ms, 1500, "1.5 s, as recorded");
  const p = packetsOf(s.bytes);
  assert.ok(p.length === chromePackets.length && p.every((x, i) => same(x, chromePackets[i])), "the browser's packets, never re-encoded");
  assert.ok(same(packetsOf(WEB_OGG)[0], p[0]), "the same packets as the web fixture's");
  assert.equal(r.log.tracksStopped, 1, "the microphone let go");
  assert.equal(r.rec.state(), "idle");
});

test("a short press records without holding: Voice again sends it; Enter or Space does the same; Send and Cancel in the bar", async () => {
  const r = rig();
  r.rec.pointerDown(r.at(10, 10));
  await settle();
  await r.advance(200);
  r.rec.pointerUp(); // 200 ms: a tap
  r.rec.click(); // the click that press ends with: not a second tap
  await settle();
  assert.equal(r.rec.state(), "tap", "it records on without holding");
  assert.equal(r.lastView().recording.mode, "tap");
  await r.advance(1500);
  r.rec.pointerDown(r.at(10, 10)); // a press on Voice while it records: its click ends it
  r.rec.pointerUp();
  assert.equal(r.rec.state(), "tap", "the press itself changes nothing");
  await r.advance(SWALLOW + 1);
  r.rec.click();
  await settle();
  assert.equal(r.log.sent.length, 1, "Voice again sent it");

  // The keyboard: a click with no press before it.
  r.rec.click();
  await settle();
  assert.equal(r.rec.state(), "tap", "Enter or Space records without holding");
  await r.advance(1000);
  r.rec.send();
  await settle();
  assert.equal(r.log.sent.length, 2, "the bar's Send sends it");
  r.rec.click();
  await settle();
  await r.advance(1000);
  r.rec.cancel();
  await settle();
  assert.equal(r.log.sent.length, 2, "Cancel throws it away");
  assert.equal(r.rec.state(), "idle");
  assert.equal(r.lastView().line, null, "and says nothing");
});

test("slid away and let go: thrown away; slid back: sent", async () => {
  const r = rig();
  r.rec.pointerDown(r.at(100, 100));
  await settle();
  await r.advance(1000);
  r.rec.pointerMove(r.at(100 + RULES.slide_cancel_points + 1, 100));
  assert.equal(r.lastView().recording.slidAway, true, "the bar says letting go cancels");
  r.rec.pointerUp();
  await settle();
  assert.equal(r.log.sent.length, 0, "nothing sent");
  assert.equal(r.rec.state(), "idle");
  assert.equal(r.log.tracksStopped, 1, "the microphone let go");

  r.rec.pointerDown(r.at(100, 100));
  await settle();
  await r.advance(1000);
  r.rec.pointerMove(r.at(100, 300));
  r.rec.pointerMove(r.at(110, 90)); // back
  assert.equal(r.lastView().recording.slidAway, false);
  r.rec.pointerUp();
  await settle();
  assert.equal(r.log.sent.length, 1, "slid back: sent");

  // A press the browser cancels (a scroll took it): thrown away.
  r.rec.pointerDown(r.at(100, 100));
  await settle();
  await r.advance(1000);
  r.rec.pointerCancel();
  await settle();
  assert.equal(r.log.sent.length, 1);
  assert.equal(r.rec.state(), "idle");
});

test("too short, too big, waiting for the file before it, the longest reached", async () => {
  // Too short: the rules' shortest above the recording's 1.5 s.
  let r = rig({ rules: Object.assign({}, RULES, { min_ms: 2000 }) });
  r.rec.click();
  await settle();
  r.rec.send();
  await settle();
  assert.equal(r.log.sent.length, 0);
  assert.equal(r.lastView().line.words, "voice_note.too_short");

  // Too big: the person's private-file limit under the file and its seal.
  r = rig();
  r.env.limit = 2000;
  r.rec.click();
  await settle();
  r.rec.send();
  await settle();
  assert.equal(r.log.sent.length, 0, "not sent");
  assert.equal(r.lastView().line.words, "voice_note.too_large", "the words (their sizes filled in by i18n)");
  assert.equal(r.lastView().line.warn, true);
  r = rig();
  r.env.limit = WEB_OGG.length + 16; // exactly room for it and its seal
  r.rec.click();
  await settle();
  r.rec.send();
  await settle();
  assert.equal(r.log.sent.length, 1, "it and its seal fit: sent");

  // Waiting: a file is still going.
  r = rig();
  r.env.busy = true;
  r.rec.click();
  await settle();
  r.rec.send();
  await settle();
  assert.equal(r.rec.state(), "waiting");
  assert.equal(r.lastView().line.words, "voice_note.waiting");
  await r.advance(5000);
  assert.equal(r.log.sent.length, 0, "not while the file goes");
  r.env.busy = false;
  await r.advance(100);
  assert.equal(r.log.sent.length, 1, "then it goes");
  assert.equal(r.lastView().line, null, "and the waiting line with it");

  // The longest reached: stopped by itself, sent, and said.
  r = rig({ rules: Object.assign({}, RULES, { max_seconds: 1 }) });
  r.rec.click();
  await settle();
  await r.advance(999);
  assert.equal(r.rec.state(), "tap");
  await r.advance(1);
  await settle();
  assert.equal(r.log.sent.length, 1, "sent at the longest");
  assert.equal(r.lastView().line.words, "voice_note.max_reached");
});

test("leaving the conversation or a call starting throws it away; sending to a conversation left says so", async () => {
  let r = rig();
  r.rec.pointerDown(r.at(0, 0));
  await settle();
  await r.advance(1000);
  r.env.where = "group:g2";
  await r.advance(100);
  assert.equal(r.rec.state(), "idle", "another conversation opened: thrown away");
  assert.equal(r.log.tracksStopped, 1);
  r.rec.pointerUp();
  await settle();
  assert.equal(r.log.sent.length, 0);

  r = rig();
  r.rec.click();
  await settle();
  await r.advance(1000);
  r.env.call = true;
  await r.advance(100);
  assert.equal(r.rec.state(), "idle", "a call took the microphone: thrown away");
  assert.equal(r.log.sent.length, 0);
  r.rec.click();
  await settle();
  assert.equal(r.lastView().line.words, "voice_note.in_call", "and while it lasts the words say why");
  assert.equal(r.log.media.length, 1, "without asking for the microphone");

  // Waiting for a file, then the conversation left: never sent elsewhere.
  r = rig();
  r.env.busy = true;
  r.rec.click();
  await settle();
  r.rec.send();
  await settle();
  r.env.where = "dm:" + "cc".repeat(32);
  r.env.busy = false;
  await r.advance(100);
  assert.equal(r.log.sent.length, 0, "not sent to the conversation on screen now");
  assert.deepEqual(r.log.notices, ["voice_note.web_left"], "and the person is told");
});

test("a browser that cannot record WebM Opus says so and never asks for the microphone; a refused or missing microphone has its words", async () => {
  for (const o of [{ noRecorder: true }, { noWebm: true }]) {
    const r = rig(o);
    r.rec.click();
    await settle();
    assert.equal(r.log.media.length, 0, `${JSON.stringify(o)}: the microphone was not asked for`);
    assert.equal(r.lastView().line.words, "voice_note.web_cannot_record");
    assert.equal(r.rec.state(), "idle");
    assert.equal(r.log.sent.length, 0);
  }
  for (const [name, words] of [["NotAllowedError", "voice_note.web_mic_denied"], ["SecurityError", "voice_note.web_mic_denied"], ["NotFoundError", "voice_note.web_no_mic"], ["AbortError", "voice_note.no_mic"]]) {
    const r = rig({ micError: name });
    r.rec.pointerDown(r.at(0, 0));
    await settle();
    assert.equal(r.lastView().line.words, words, name);
    assert.equal(r.rec.state(), "idle");
    assert.equal(r.log.recorders.length, 0);
  }
  // Only in a DM or a group.
  const r = rig();
  r.env.where = "";
  r.rec.click();
  await settle();
  assert.equal(r.log.media.length, 0, "not in a room");
  assert.equal(r.rec.state(), "idle");
});

test("the chosen level is the bitrate asked for, kept on this device", async () => {
  const store = new Map();
  const storage = { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => store.set(k, String(v)) };
  assert.equal(V.readLevelSetting(storage, RULES), "smaller", "Smaller until one is chosen");
  assert.ok(V.writeLevelSetting(storage, "clearer"));
  assert.equal(store.get(V.LEVEL_KEY), "clearer");
  assert.equal(V.readLevelSetting(storage, RULES), "clearer");
  const r = rig({ level: V.readLevelSetting(storage, RULES) });
  r.rec.click();
  await settle();
  assert.equal(r.log.recorders[0].options.audioBitsPerSecond, 16000, "Clearer: 16 kbit/s");
  store.set(V.LEVEL_KEY, "gone");
  assert.equal(V.readLevelSetting(storage, RULES), "smaller", "a level no longer listed is the default");
});

// ── 7. The player ───────────────────────────────────────────────────────

/** A small document for the player: elements that keep their children, attributes and handlers. */
function playerDoc() {
  const made = [];
  const el = (tag) => {
    const classes = new Set();
    const e = {
      tag, children: [], attrs: {}, style: {}, textContent: "", className: "",
      classList: { add: (c) => classes.add(c), remove: (c) => classes.delete(c), contains: (c) => classes.has(c), toggle: (c, on) => { const want = on === undefined ? !classes.has(c) : !!on; if (want) classes.add(c); else classes.delete(c); return want; } },
      appendChild(c) { this.children.push(c); return c; },
      replaceChildren() { this.children = []; },
      setAttribute(k, v) { this.attrs[k] = String(v); },
      getAttribute(k) { return k in this.attrs ? this.attrs[k] : null; },
      getBoundingClientRect: () => ({ left: 100, width: 200 }),
    };
    if (tag === "audio") {
      e.currentTime = 0;
      e.plays = 0;
      e.paused = true;
      e.play = () => { e.plays++; e.paused = false; return Promise.resolve(); };
      e.pause = () => { e.paused = true; };
    }
    made.push(e);
    return e;
  };
  return { doc: { createElement: el }, made };
}
const find = (root, cls) => {
  if (String(root.className).split(/\s+/).includes(cls)) return root;
  for (const c of root.children || []) { const f = find(c, cls); if (f) return f; }
  return null;
};

function playerEnv(over = {}) {
  const { doc, made } = playerDoc();
  const urls = [];
  return Object.assign({
    doc, made, urls, Blob,
    URL: { createObjectURL: (b) => { urls.push(b); return "blob:" + urls.length; }, revokeObjectURL() {} },
    canPlayType: () => "probably",
    setInterval: () => 1,
    clearInterval: () => {},
  }, over);
}

const META = { url: "/uploads/v.enc", k: "k", n: "n", name: "voice-message.opus", mime: "audio/ogg", size: WEB_OGG.length, voice: { ms: 1500 } };

test("the player: nothing is fetched until Play; Play opens it once and plays it; one plays at a time; the bar jumps", async () => {
  const env = playerEnv();
  const opened = [];
  const open = async (max) => { opened.push(max); return new Blob([WEB_OGG]); };
  const box = env.doc.createElement("div");
  const p = V.drawPlayer(box, { meta: META, ms: 1500, sender: "Ann", open }, env);
  assert.equal(opened.length, 0, "nothing is fetched until Play");
  assert.equal(find(box, "voice-note-from").textContent, "voice_note.player_label", "who sent it");
  const play = find(box, "voice-note-play");
  assert.equal(play.textContent, "voice_note.play");
  assert.equal(play.attrs["data-tip-desc"], "voice_note.play_hint", "every control has its hint");
  assert.equal(find(box, "voice-note-track").attrs["data-tip-desc"], "voice_note.progress_hint");
  assert.equal(find(box, "voice-note-time").textContent, "0:00 / 0:01");
  play.onclick({ stopPropagation() {} });
  await settle();
  assert.deepEqual(opened, [V.maxBytes(RULES)], "Play opened it once, no bigger than a voice message may be");
  const audio = env.made.find((e) => e.tag === "audio");
  assert.ok(audio && audio.plays === 1, "an <audio> plays it");
  assert.ok(same(Buffer.from(await env.urls[0].arrayBuffer()), WEB_OGG) && env.urls[0].type === "audio/ogg", "from the file's own bytes");
  assert.equal(play.textContent, "voice_note.pause");
  // The bar: a click three quarters along jumps there.
  find(box, "voice-note-track").onclick({ clientX: 250, stopPropagation() {} });
  assert.equal(audio.currentTime, 1.125, "3/4 of 1.5 s");
  // Pause, and play again from there without fetching again.
  play.onclick({});
  assert.equal(audio.paused, true);
  play.onclick({});
  await settle();
  assert.equal(opened.length, 1, "not fetched again");
  // A second player: Play pauses the first.
  const box2 = env.doc.createElement("div");
  V.drawPlayer(box2, { meta: META, ms: 1500, sender: "Ben", open }, env);
  find(box2, "voice-note-play").onclick({});
  await settle();
  assert.equal(audio.paused, true, "one plays at a time");
  assert.equal(p.state().playing, false);
  // Played to its end: back to the start.
  const audio2 = env.made.filter((e) => e.tag === "audio")[1];
  audio2.onended();
  assert.equal(find(box2, "voice-note-play").textContent, "voice_note.play");
  assert.equal(find(box2, "voice-note-time").textContent, "0:00 / 0:01");
});

test("the player: no way to play it says so and fetches nothing; too big or damaged is never played", async () => {
  const opened = [];
  const open = async () => { opened.push(1); return new Blob([WEB_OGG]); };
  let env = playerEnv({ canPlayType: () => "" });
  let box = env.doc.createElement("div");
  V.drawPlayer(box, { meta: META, ms: 1500, sender: "Ann", open }, env);
  find(box, "voice-note-play").onclick({});
  await settle();
  assert.equal(opened.length, 0, "nothing fetched");
  assert.equal(find(box, "voice-note-status").textContent, "voice_note.web_cannot_play");

  env = playerEnv();
  box = env.doc.createElement("div");
  V.drawPlayer(box, { meta: Object.assign({}, META, { size: V.maxBytes(RULES) + 17 }), ms: 1500, sender: "Ann", open }, env);
  find(box, "voice-note-play").onclick({});
  await settle();
  assert.equal(opened.length, 0, "bigger than any voice message may be: never fetched");
  assert.equal(find(box, "voice-note-status").textContent, "voice_note.cannot_play");

  const damaged = Buffer.from(WEB_OGG);
  damaged[damaged.length - 3] ^= 0x40;
  env = playerEnv();
  box = env.doc.createElement("div");
  V.drawPlayer(box, { meta: META, ms: 1500, sender: "Ann", open: async () => new Blob([damaged]) }, env);
  find(box, "voice-note-play").onclick({});
  await settle();
  assert.equal(env.made.filter((e) => e.tag === "audio").length, 0, "a damaged file is never played");
  assert.equal(find(box, "voice-note-status").textContent, "voice_note.cannot_play");

  env = playerEnv();
  box = env.doc.createElement("div");
  V.drawPlayer(box, { meta: META, ms: 1500, sender: "Ann", open: async () => null }, env);
  find(box, "voice-note-play").onclick({});
  await settle();
  assert.equal(find(box, "voice-note-status").textContent, "voice_note.cannot_play", "one that cannot be opened says so");
});

test("the player: without Ogg in <audio>, WebCodecs decodes it and WebAudio plays exactly its length", async () => {
  const decoded = [];
  class FakeDecoder {
    constructor(h) { this.h = h; }
    configure(c) { this.config = c; }
    decode(chunk) { decoded.push(chunk); }
    async flush() {
      for (const c of decoded) {
        const n = O.packetSamples(c.data);
        this.h.output({ numberOfFrames: n, numberOfChannels: 1, copyTo: (dst) => dst.fill(0.25), close() {} });
      }
    }
    close() {}
  }
  class FakeChunk { constructor(o) { Object.assign(this, o); } }
  const played = [];
  class FakeContext {
    constructor() { this.currentTime = 0; this.destination = {}; }
    createBuffer(ch, n, rate) { const b = { ch, n, rate, copyToChannel: (pcm) => { b.pcm = pcm; } }; played.push(b); return b; }
    createBufferSource() { return { connect() {}, start(_w, from) { this.from = from; played.push({ start: from }); }, stop() {} }; }
    resume() { return Promise.resolve(); }
  }
  const env = playerEnv({ canPlayType: () => "", AudioDecoder: FakeDecoder, EncodedAudioChunk: FakeChunk, AudioContext: FakeContext });
  const box = env.doc.createElement("div");
  V.drawPlayer(box, { meta: META, ms: 1500, sender: "Ann", open: async () => new Blob([WEB_OGG]) }, env);
  find(box, "voice-note-play").onclick({});
  await settle();
  assert.equal(decoded.length, chromePackets.length, "every packet decoded");
  assert.ok(decoded.every((c, i) => same(c.data, chromePackets[i])), "the file's own packets");
  assert.deepEqual(decoded.slice(0, 3).map((c) => c.timestamp), [0, 60000, 120000], "timed in microseconds, 60 ms apart");
  const buf = played.find((b) => b.n);
  assert.equal(buf.rate, 48000);
  assert.equal(buf.n, 72000, "exactly 1.5 s at 48 kHz: the pre-skip and the padding trimmed");
  assert.ok(played.some((x) => x.start === 0), "played from the start");
});

test("a voice message not accepted asks first; Never shows the line alone", () => {
  const env = playerEnv();
  const box = env.doc.createElement("div");
  let accepted = 0;
  V.drawAsk(box, "Ann sent a file. Accept this one?", () => { accepted++; }, env);
  const ask = find(box, "voice-note-ask");
  assert.ok(ask && ask.tag === "button", "one button to let it in");
  assert.equal(ask.attrs["data-tip-desc"], "voice_note.accept");
  assert.equal(find(box, "voice-note-ask-words").textContent, "Ann sent a file. Accept this one?");
  assert.equal(find(box, "voice-note-ask-accept").textContent, "voice_note.accept");
  ask.onclick({});
  assert.equal(accepted, 1);
  const never = env.doc.createElement("div");
  V.drawAsk(never, "You chose never to take files from Ann.", null, env);
  assert.equal(find(never, "voice-note-ask"), null, "nothing to press");
  assert.equal(never.children[0].textContent, "You chose never to take files from Ann.");
});

// ── 8. Settings ─────────────────────────────────────────────────────────

test("Settings > Files in messages: the level row, each with what a minute costs, kept on this device", () => {
  const store = new Map();
  const storage = { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => store.set(k, String(v)) };
  const rows = [];
  let sel = null;
  const select = (name, label, choices, words, value) => {
    sel = { name, label, choices, words, value, attrs: {}, setAttribute(k, v) { this.attrs[k] = v; } };
    return sel;
  };
  const row = (label, control, explain) => { rows.push({ label, control, explain }); return { label }; };
  const box = { appendChild() {} };
  // The words are their keys here, but for the joiner, which has to put its two sentences together.
  global.i18n = { t: (k, v) => (k === "common.two_sentences" ? v.first + " " + v.second : k) };
  try { V.drawSettingRow(box, row, select, storage); } finally { delete global.i18n; }
  assert.equal(rows.length, 1);
  assert.equal(rows[0].label, "voice_note.level_title");
  assert.deepEqual(sel.choices, ["smaller", "clearer"], "the levels are the data file's");
  assert.deepEqual(sel.words, { smaller: "voice_note.level_smaller", clearer: "voice_note.level_clearer" });
  assert.equal(sel.value, "smaller");
  assert.equal(sel.attrs["data-tip-desc"], "voice_note.level_smaller_hint", "the chosen level's hint");
  assert.equal(rows[0].explain, "voice_note.level_intro voice_note.kb_per_minute voice_note.kb_per_minute");
  sel.value = "clearer";
  sel.onchange();
  assert.equal(store.get("hos_voice_level"), "clearer", "kept on this device");
  assert.equal(sel.attrs["data-tip-desc"], "voice_note.level_clearer_hint");
});
