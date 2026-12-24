// The load test's own checks (scripts/load-test.js, scripts/lib/raw-ws.js): it cannot be aimed at
// a server, it reads the relay's frames for what they are however they arrive, and what it calls
// trouble is trouble. No relay is started.
//
// Run: node --test scripts/tests/load-test.test.js   (in `just rig-tests`)

"use strict";

const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const LT = require("../load-test.js");
const RAW = require("../lib/raw-ws.js");

// Seen red 2026-12-23 with the refusal taken out of parseOptions: "wss://united-humanity.us must be
// refused" (it answered "unknown option", which is an accident and not a rule).
test("nothing on the command line can name a server", () => {
  for (const args of [["wss://united-humanity.us"], ["https://public.guide/ws"], ["united-humanity.us"], ["--server", "public.guide"], ["--host", "203.0.113.7"], ["--url=wss://x.example"], ["--port", "443"], ["--allow-remote"], ["25", "--address", "server1.example"]]) {
    assert.throws(() => LT.parseOptions(args), /takes no server.*127\.0\.0\.1/s, `${args.join(" ")} must be refused`);
  }
  assert.deepEqual(LT.parseOptions(["25,50", "--rate", "5", "--world", "0.5"]).steps, [25, 50], "and a real command line is read");
  assert.throws(() => LT.parseOptions(["--rate"]), /--rate takes a number/);
});

// Seen red 2026-12-23 with raw-ws.js connecting to a `to` from its options.
test("the client under it opens this computer and nothing else", () => {
  assert.equal(RAW.LOOPBACK, "127.0.0.1");
  const code = fs.readFileSync(path.join(__dirname, "..", "lib", "raw-ws.js"), "utf8").replace(/^\s*\/\/.*$/gm, "");
  const opened = [...code.matchAll(/net\.(connect|createConnection)\(([^)]*)\)/g)].map((m) => m[2]);
  assert.equal(opened.length, 1, "one place opens a connection");
  assert.match(opened[0], /host: LOOPBACK\b/, "and it says which computer itself");
  for (const f of ["scripts/load-test.js", "scripts/lib/raw-ws.js"]) {
    const text = fs.readFileSync(path.join(__dirname, "..", "..", f), "utf8").replace(/^\s*\/\/.*$/gm, "");
    assert.ok(!/new WebSocket|fetch\(|https\.|tls\./.test(text), `${f} has no other way out`);
  }
});

const frame = (text) => {
  const body = Buffer.from(text);
  const head = body.length < 126 ? Buffer.from([0x81, body.length]) : body.length < 65536 ? Buffer.from([0x81, 126, body.length >> 8, body.length & 255]) : (() => { const h = Buffer.alloc(10); h[0] = 0x81; h[1] = 127; h.writeBigUInt64BE(BigInt(body.length), 2); return h; })();
  return Buffer.concat([head, body]);
};
const system = (message) => JSON.stringify({ type: "system", message });
const moves = (rows) => system(`__game__:${JSON.stringify({ type: "game_moves", moves: rows })}`);
const row = (id, at) => [id, 53.457, 1.7, -40, 0, 0.707, 0, 0.707, 1.23, 0, -4.86, at];

// Seen red 2026-12-23 with `keepHead` dropping a cut header: a split of 1 byte lost every frame.
test("frames are read whole however the bytes are cut", () => {
  const texts = [system("hi"), moves([row(7, 12.5), row(8, 3.25)]), JSON.stringify({ type: "full_user_list", users: ["x".repeat(70000)] }), JSON.stringify({ type: "chat", content: "[[" })];
  const all = Buffer.concat(texts.map(frame));
  for (const cut of [1, 2, 3, 7, 64, 100, 4096, all.length]) {
    const got = [];
    const r = new RAW.FrameReader((op, buf, start, end, length) => got.push([LT.kindOf(buf, start, end), length]), (buf, start, end) => !buf.latin1Slice(start, end).startsWith('{"type":"full_user_list"'));
    for (let i = 0; i < all.length; i += cut) {
      const piece = Buffer.from(all.subarray(i, i + cut));
      r.push(piece, piece.length);
    }
    assert.deepEqual(got, [["system", texts[0].length], ["game_moves", texts[1].length], ["full_user_list", texts[2].length], ["chat", texts[3].length]], `cut every ${cut} bytes`);
  }
});

// Seen red 2026-12-23 with the list's own bracket counted as a row (3 rows of 2).
test("a beat of movement: how many rows, and how old each is", () => {
  const b = Buffer.from(moves([row(7, 12.5), row(8, 3.25)]));
  assert.equal(LT.kindOf(b, 0, b.length), "game_moves");
  assert.equal(LT.rowsIn(b, 0, b.length), 2);
  assert.deepEqual(LT.stampsIn(b, 0, b.length), [12.5, 3.25]);
  assert.equal(LT.rowsIn(Buffer.from(moves([])), 0, moves([]).length), 0);
});

test("delays: the middle and the slowest, from the bins and from a list", () => {
  const bins = new Uint32Array(LT.BINS);
  for (let ms = 1; ms <= 100; ms++) bins[LT.binOf(ms)]++;
  assert.equal(LT.binPercentile(bins, 0.5), 50);
  assert.equal(LT.binPercentile(bins, 0.95), 95);
  assert.equal(LT.binPercentile(new Uint32Array(LT.BINS), 0.5), null, "none measured is not 0 ms");
  assert.equal(LT.msOf(LT.binOf(22_640)), 22_600, "past ten seconds, to a tenth");
  assert.equal(LT.percentile([5, 1, 3], 0.5), 3);
});

const calm = () => ({
  people: 10, over: null, settledIn: 10, dropped: 0, resyncs: 0, skippedMessages: 0, refused: [], memoryMb: { empty: 35, most: 90 },
  signInWaitMs: { median: 5, worst5: 20 },
  hold: { delayMs: { median: 5, worst5: 40 }, healthMs: { unanswered: 0 } },
  arrival: { healthMs: { unanswered: 0 } },
});
// Seen red 2026-12-23 with each of these lines taken out of `troubles` in turn.
test("each thing that gives way is said, and a step that held says nothing", () => {
  assert.deepEqual(LT.troubles(calm()), []);
  const wrong = [
    [{ over: "the relay stopped by itself" }, /stopped by itself/],
    [{ memoryMb: { empty: 35, most: LT.LIVE_FREE_MB + 1 } }, /^memory/],
    [{ settledIn: 7, refused: [["no room", 3]] }, /3 of 10 did not get in: 3 x "no room"/],
    [{ signInWaitMs: { median: 5, worst5: 3001 } }, /^sign-in/],
    [{ resyncs: 2, skippedMessages: 600 }, /^messages lost/],
    [{ hold: { delayMs: { median: 5, worst5: 501 }, healthMs: { unanswered: 0 } } }, /^movement/],
    [{ line: { troubles: [["503 The line is full", 4]], turns: 5 } }, /^the line: 4 x "503/],
    [{ line: { troubles: [], turns: 0 } }, /^the line: 5 people left/],
    [{ dropped: 1 }, /lost their connection/],
    [{ arrival: { healthMs: { unanswered: 1 } } }, /health/],
  ];
  for (const [change, says] of wrong) {
    const said = LT.troubles({ ...calm(), ...change });
    assert.equal(said.length, 1, JSON.stringify(change));
    assert.match(said[0], says);
  }
});

// Seen red 2026-12-23 with the file's line written as `people = 200`.
test("the world's limit is one line in the file the relay reads", () => {
  const file = fs.readFileSync(path.join(__dirname, "..", "..", "data", "server", "world_line.ron"), "utf8");
  assert.equal([...file.matchAll(/^(\s*people:) \d+,/gm)].length, 1);
  const o = LT.parseOptions(["200", "--world-people", "0", "--waiting", "2000"]);
  assert.deepEqual([o.worldPeople, o.waiting], [0, 2000]);
});

test("everyone comes from an address set aside for testing, and no two from one", () => {
  const all = Array.from({ length: 5000 }, (_, i) => LT.addressOf(i));
  assert.equal(new Set(all).size, 5000);
  assert.ok(all.every((a) => /^198\.18\.\d+\.\d+$/.test(a) && a.split(".").every((n) => Number(n) <= 255)));
});
