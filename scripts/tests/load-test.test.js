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
const MOVE_ROW = require("../lib/move-row.js");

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
  // Every place that opens a connection, by the file it is in. Each says last which computer, so nothing before it can say another.
  const opens = { "scripts/lib/raw-ws.js": ["tls.connect", "net.connect"], "scripts/load-test.js": ["https.request", "http.request", "http.get"] };
  for (const [f, known] of Object.entries(opens)) {
    const text = fs.readFileSync(path.join(__dirname, "..", "..", f), "utf8").replace(/^\s*\/\/.*$/gm, "");
    const found = [...text.matchAll(/\b((?:net|tls|https?)\.(?:connect|createConnection|request|get))\(\{([^\n]*?)\}(?:\)|, \()/g)];
    assert.deepEqual(found.map((m) => m[1]), known, `${f} opens connections in these places`);
    assert.equal([...text.matchAll(/\b(?:net|tls|https?)\.(?:connect|createConnection|request|get)\b/g)].length, known.length, `${f} has no other way out`);
    for (const [, what, how] of found) {
      const said = [...how.matchAll(/\bhost: ([\w.]+)/g)].map((m) => m[1]).filter((w) => w !== "CROWD_HOST");
      assert.deepEqual([...new Set(said.map((w) => w.replace("RAW.", "")))], ["LOOPBACK"], `${f}: ${what} says itself that it is this computer`);
      assert.ok(!/\.\.\./.test(how.slice(how.lastIndexOf("LOOPBACK"))), `${f}: nothing after it says another`);
    }
    assert.ok(!/new WebSocket|fetch\(/.test(text), `${f} has no other way out`);
  }
});

const frame = (text) => {
  const body = Buffer.from(text);
  const head = body.length < 126 ? Buffer.from([0x81, body.length]) : body.length < 65536 ? Buffer.from([0x81, 126, body.length >> 8, body.length & 255]) : (() => { const h = Buffer.alloc(10); h[0] = 0x81; h[1] = 127; h.writeBigUInt64BE(BigInt(body.length), 2); return h; })();
  return Buffer.concat([head, body]);
};
const system = (message) => JSON.stringify({ type: "system", message });
const welcome = system(`__game__:${JSON.stringify({ type: "game_welcome", player_id: 7 })}`);

// Seen red 2026-12-23 with `keepHead` dropping a cut header: a split of 1 byte lost every frame.
test("frames are read whole however the bytes are cut", () => {
  const texts = [system("hi"), welcome, JSON.stringify({ type: "members_page", rows: ["x".repeat(70000)] }), JSON.stringify({ type: "chat", content: "[[" })];
  const all = Buffer.concat(texts.map(frame));
  for (const cut of [1, 2, 3, 7, 64, 100, 4096, all.length]) {
    const got = [];
    const r = new RAW.FrameReader((op, buf, start, end) => got.push([LT.kindOf(buf, start, end), end - start]));
    for (let i = 0; i < all.length; i += cut) {
      const piece = Buffer.from(all.subarray(i, i + cut));
      r.push(piece, piece.length);
    }
    assert.deepEqual(got, [["system", texts[0].length], ["game_welcome", texts[1].length], ["members_page", texts[2].length], ["chat", texts[3].length]], `cut every ${cut} bytes`);
  }
});

test("a beat of movement: how old each row is, past where their clock comes round", () => {
  const row = (player_id, timestamp) => MOVE_ROW.pack({ player_id, position: [53.457, 1.7, -40], velocity: [1.23, 0, -4.86], timestamp });
  const b = MOVE_ROW.message([[0, [row(7, 500), row(8, 499.9)]], [0.6, [row(9, 492.0)]]]);
  assert.deepEqual(LT.agesIn(b, 0, b.length, 500.02).map(Math.round), [20, 120, 8020]);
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
  assert.equal(LT.parseOptions(["200", "--world-people", "100000"]).worldPeople, 100_000, "no limit, as the help says it");
  const o = LT.parseOptions(["200", "--world-people", "0", "--waiting", "2000", "--line", "100"]);
  assert.deepEqual([o.worldPeople, o.waiting, o.line], [0, 2000, 100]);
});

test("everyone comes from an address set aside for testing, and no two from one unless it is asked for", () => {
  assert.deepEqual([LT.parseOptions(["300"]).oneAddress, LT.parseOptions(["300", "--one-address"]).oneAddress], [undefined, true]);
  const all = Array.from({ length: 5000 }, (_, i) => LT.addressOf(i));
  assert.equal(new Set(all).size, 5000);
  assert.ok(all.every((a) => /^198\.18\.\d+\.\d+$/.test(a) && a.split(".").every((n) => Number(n) <= 255)));
});

// 2026-12-26, --homes (section 21 there): part of the crowd at home, all round the ring, the others in the square.
// Seen red 2026-12-26 with the first so many given the homes, as they arrive: "the first half has half the homes".
test("people at home: evenly among those who arrive, and where on the ring", () => {
  assert.equal(LT.parseOptions(["1000", "--homes", "600"]).homes, 600);
  const have = Array.from({ length: 1200 }, (_, i) => LT.hasHome(i, 1000, 600));
  assert.equal(have.filter(Boolean).length, 600);
  assert.equal(have.slice(0, 500).filter(Boolean).length, 300, "the first half has half the homes");
  assert.ok(have.slice(1000).every((h) => !h), "whoever only chats has none");
  assert.equal(Array.from({ length: 10 }, (_, i) => LT.hasHome(i, 10, 0)).some(Boolean), false);
  assert.equal(LT.homesOf([{ home: false, z: 3 }]), null);
  assert.deepEqual(LT.homesOf([{ home: false, z: 9000 }, { home: true, z: -310 }, { home: true, z: 20 }, { home: true, z: 250 }]), { people: 3, fromZ: -310, toZ: 250, stretches: 2 });
});

// 2027-01-01, --all-round and --to-square (section 26 there): the homes spread over a whole ring, and everybody on their way to one square.
const RING = { ring: 0, rows: 4, cols: 256, along_m: 34, path_m: 8, cross_m: 8, margin_m: 5 };
const LETTERS = (shut) => Array.from({ length: 4 * 256 }, (_, k) => (shut(Math.floor(k / 256), k % 256) ? "c" : "h")).join("");

// Seen red 2027-01-01 with the first so many free homes taken, as the ship gives them out: "as many as there are homes in each quarter".
test("homes all round: each its own, and as many in one part of the ring as in another", () => {
  assert.throws(() => LT.parseOptions(["100", "--all-round"]), /--homes/);
  const map = { ...RING, kinds: LETTERS((row, col) => row === 1 && col < 128) };
  const homes = LT.homesAllRound([map], 224);
  assert.equal(new Set(homes.map((h) => h.plot)).size, 224, "nobody is given another's home");
  const column = (h) => ((out) => (out % 2 ? 255 - (out - 1) / 2 : out / 2))(Number(h.plot.split("-")[2]));
  assert.ok(homes.every((h) => map.kinds[h.row * 256 + column(h)] === "h" && h.plot.startsWith(`r0-${h.row}-`)), "a free home, by the name the ship gives it");
  const quarter = (list) => [0, 1, 2, 3].map((q) => list.filter((h) => Math.floor(column(h) / 64) === q).length);
  assert.deepEqual(quarter(homes), [48, 48, 64, 64], "as many as there are homes in each quarter");
  // The first half of those who come is already all round.
  assert.ok(quarter(homes.slice(0, 112)).every((n, q) => Math.abs(n - [24, 24, 32, 32][q]) <= 6), String(quarter(homes.slice(0, 112))));
  const two = LT.homesAllRound([map, { ...map, ring: 1 }], 448);
  assert.equal(two.filter((h) => h.ring === 1).length, 224, "and on each ring");
  assert.equal(LT.homesAllRound([map], 5000).length, 896, "never more than there are");
});

// Seen red 2027-01-01 with the streets counted from the even rows alone: everybody walks 6 m beside their street.
test("the way to the square keeps to the streets", () => {
  // The ship's plane begins 100 m before the map does; everybody arrives 6 m before the middle of their plot, which a home turned half
  // round has behind it.
  const rowX = [13, 47, 89, 123];
  const home = (row, z) => ({ home: true, row, at: [-100 + rowX[row] + 17 + (row % 2 ? 6 : -6), 0.5, z] });
  const at = [home(0, 900), home(1, -2000), home(2, 40), home(3, 7000), home(0, 5), home(1, 9), { home: false, row: null, at: [-30, 0, 20] }];
  const way = LT.wayToSquare(RING, at);
  assert.deepEqual(way.streets, [-91, -15, -15, 61], "rows 1 and 2 face the same street");
  assert.deepEqual([way.square, way.mainStreetZ, way.ring], [[-30, 0, 20], -4, 0]);
  assert.throws(() => LT.wayToSquare(RING, at.slice(0, 6)), /somebody in the square/);
  assert.equal(LT.parseOptions(["100", "--homes", "90", "--to-square", "18"]).toSquare, 18);
  assert.throws(() => LT.parseOptions(["100", "--homes", "90", "--to-square", "200"]), /--to-square takes a number/);
});

// 2026-12-24, --slow (docs/design/flood-defense.md section 20): a phone's line that stops.
test("a line that stops reads nothing until it goes on, and then all of it", async () => {
  let peer = null;
  const server = require("node:net").createServer((s) => {
    peer = s;
    s.once("data", () => s.write("HTTP/1.1 101 Switching Protocols\r\n\r\n"));
  });
  await new Promise((r) => server.listen(0, RAW.LOOPBACK, r));
  const got = [];
  const until = async (what) => { for (let i = 0; i < 200 && !what(); i++) await new Promise((r) => setTimeout(r, 10)); };
  let sock = null;
  await new Promise((open) => (sock = RAW.connect({ port: server.address().port, onOpen: open, onText: (buf, start, end) => got.push(buf.toString("utf8", start, end)) })));
  peer.write(frame("before"));
  await until(() => got.length === 1);
  sock.stall();
  peer.write(frame("meanwhile"));
  await new Promise((r) => setTimeout(r, 150));
  const during = [...got];
  sock.goOn();
  peer.write(frame("after"));
  await until(() => got.length === 3);
  sock.close();
  server.close();
  assert.deepEqual(during, ["before"], "nothing is read while it stops");
  assert.deepEqual(got, ["before", "meanwhile", "after"]);
});

test("what came of the lines that stopped is told by how long they did", () => {
  assert.throws(() => LT.parseOptions(["200", "--slow", "5", "--hold", "30"]), /--slow needs --hold 55 or more/);
  assert.equal(LT.parseOptions(["200", "--slow", "5"]).slow, 5);
  const calmOne = { stalls: null, resyncs: 0, missed: 0, dropped: null };
  assert.equal(LT.slowLines([calmOne]), null);
  const slow = LT.slowLines([calmOne, { stalls: [{ s: 5, presentMs: 40 }, { s: 20, presentMs: 900 }], resyncs: 1, missed: 3, dropped: null }, { stalls: [{ s: 5, presentMs: 60 }], resyncs: 0, missed: 0, dropped: "gone" }]);
  assert.deepEqual([slow.people, slow.skips, slow.missed, slow.dropped], [2, 1, 3, 1]);
  assert.deepEqual(slow.stops.map((b) => [b.s, b.back, b.presentMs.most]), [[5, 2, 60], [10, 0, null], [20, 1, 900]]);
});

// Seen red 2026-12-26 with the first line's numbers not taken off the last's: "what came before the hold is not of it".
test("the relay's times of its world are those between its first line and its last", () => {
  const line = (s, rows) => `2026-12-25T10:00:${s}.000000Z  INFO humanity: world times ${JSON.stringify(rows)}\n`;
  const log = "2026-12-25T10:00:01.0Z INFO other\n"
    + line("10", { "holds a.rs:1 alone": [100, 50, 9, [100]] })
    + line("15", { "holds a.rs:1 alone": [150, 90, 7, [130, 0, 0, 0, 0, 0, 0, 0, 0, 20]] })
    + line("20", { "holds a.rs:1 alone": [200, 150, 3, [180, 0, 0, 0, 0, 0, 0, 0, 0, 20]], "waits a.rs:1 alone": [10, 1, 1, [10]] });
  const w = LT.worldTimes(log);
  assert.equal(w.seconds, 10);
  const held = w.rows["holds a.rs:1 alone"];
  assert.equal(held.aSecond, 10, "what came before the hold is not of it");
  assert.equal(held.msASecond, 10);
  assert.equal(held.most, 7, "the longest of the hold, not of what came before");
  assert.ok(held.median < 0.01 && held.worst1 > 0.05 && held.worst1 < 0.06, `${held.median} ${held.worst1}`);
  assert.equal(w.rows["waits a.rs:1 alone"].aSecond, 1);
  assert.equal(LT.worldTimes("nothing here"), null);
});

test("the profile says whose the time is: ours, with what it called of others' code", () => {
  const sample = (...frames) => frames.map((f, i) => `  ${(4096 + i).toString(16)} ${f}`).join("\n");
  const hash = "<core::hash::sip::Hasher>::write+0x12 (/home/r/target/release/HumanityOS)";
  const walker = "<humanity_engine::relay::crowd::Crowd>::walker+0x3 (/home/r/target/release/HumanityOS)";
  const out = require("../load-test.js").whoseTime([
    sample(hash, "<std::collections::hash::map::HashMap<humanity_ship::x::Y>>::get+0x1 (/home/r/target/release/HumanityOS)", walker, "humanity_engine::relay::relay::handle_connection+0x9 (/home/r/target/release/HumanityOS)"),
    sample(hash, walker),
    sample(walker),
    sample("__tcp_transmit_skb+0x1 ([kernel.kallsyms])", "epoll_wait+0x4 (/usr/lib/x86_64-linux-gnu/libc.so.6)"),
  ].join("\n\n"));
  assert.match(out, /^4 samples/);
  assert.match(out, / 75\.0% {2}<relay::crowd::Crowd>::walker\n +50\.0% <core::hash::sip::Hasher>::write/);
  assert.match(out, / 25\.0% {2}\(none of ours/);
  assert.match(out, /innermost alone:\n 50\.0% {2}<core::hash/);
});

test("when the relay found the world full is read from its own log", () => {
  const log = "\u001b[2m2026-12-26T12:00:46.100000Z\u001b[0m INFO x: Shared world: full for now with 262 people in it, 61 of 200 see the others late\nother words\n2026-12-26T12:01:46.2Z  INFO x: Shared world: room again, 260 people in it\n";
  assert.deepEqual(LT.fullTimes(log, Date.parse("2026-12-26T12:00:00Z")), ["46 s full (262 in it, 61 of 200 late)", "106 s room again"]);
});
