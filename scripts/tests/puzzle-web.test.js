// The sign-in puzzle, the website's half (2026-11-27, docs/design/flood-defense.md):
// web/shared/puzzle.js (the rule, the solver, the background solve), web/shared/puzzle-worker.js (the
// worker the page solves in) and web/shared/relay-session.js (a page's sign-in answering a challenge
// that carries a puzzle).
//
// Run: node --test scripts/tests/puzzle-web.test.js   (in `just rig-tests`, by discovery)
//
// What it proves:
//  1. The website's rule is the relay's: the solver finds exactly the answer pinned in
//     crates/humanity-protocol/src/puzzle.rs (`KNOWN_ANSWER`, which the Rust test pins to the Rust
//     solver), so an answer from the website is one the relay accepts.
//  2. An answer is good only for its own challenge (a replay on another challenge fails), with one
//     nonce per part, each bound to its index.
//  3. The worker file loads and solves a challenge (run in a stand-in worker scope).
//  4. A page's sign-in (relay-session.js) answers a challenge that carries a puzzle with the answer
//     in `identify_response.puzzle`, one without a puzzle with none, and Cancel ends the sign-in.
//  5. The solve time: the speed here, and the cap's average on a phone ten times slower (printed).
'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const ROOT = path.resolve(__dirname, '..', '..');
const P = require(path.join(ROOT, 'web/shared/puzzle.js'));

function seed0to31() {
  let s = '';
  for (let i = 0; i < 32; i++) s += i.toString(16).padStart(2, '0');
  return s;
}

/** KNOWN_ANSWER as the Rust file pins it. */
function rustKnownAnswer() {
  const src = fs.readFileSync(path.join(ROOT, 'crates/humanity-protocol/src/puzzle.rs'), 'utf8');
  const m = src.match(/pub const KNOWN_ANSWER: \[u32; 4\] = \[([0-9, ]+)\];/);
  assert.ok(m, 'puzzle.rs pins KNOWN_ANSWER');
  return m[1].split(',').map((n) => Number(n.trim()));
}

// Red evidence (2026-11-27, puzzle.js's domain string changed to 'hum/puzzle/v2'): "actual:
// [ 175, 520, 24, 126 ], expected: [ 8, 100, 1132, 306 ]".
test('the website finds the answer the relay pins', () => {
  const p = { seed: seed0to31(), bits: 8, parts: 4 };
  assert.deepEqual(P.solve(p), rustKnownAnswer());
  assert.equal(P.check(p, rustKnownAnswer()), true);
});

test('an answer is good only for its own challenge', () => {
  const p = { seed: 'ab'.repeat(32), bits: 10, parts: 8 };
  const answer = P.solve(p);
  assert.equal(P.check(p, answer), true);
  assert.equal(P.check({ ...p, seed: 'ac'.repeat(32) }, answer), false, 'a replay on another challenge');
  assert.equal(P.check(p, answer.slice(0, 7)), false, 'one part short');
  assert.equal(P.check({ ...p, bits: 16 }, answer), false, 'checked at the bits asked');
  assert.equal(P.sane({ seed: 'zz', bits: 12, parts: 8 }), null, 'not a seed');
  assert.equal(P.sane({ seed: 'ab'.repeat(32), bits: 40, parts: 8 }), false, 'out of range');
});

/** CAP_BITS and CAP_PARTS as crates/humanity-protocol/src/puzzle.rs pins them. */
function rustCaps() {
  const src = fs.readFileSync(path.join(ROOT, 'crates/humanity-protocol/src/puzzle.rs'), 'utf8');
  const bits = src.match(/pub const CAP_BITS: u8 = (\d+);/);
  const parts = src.match(/pub const CAP_PARTS: u8 = (\d+);/);
  assert.ok(bits && parts, 'puzzle.rs pins CAP_BITS and CAP_PARTS');
  return { bits: Number(bits[1]), parts: Number(parts[1]) };
}

// The review of 2026-11-28, finding 4: the website took puzzles up to 32 bits and 64 parts while
// the relay never asks past 16 x 8, and a 32-bit part has no answer about one time in three, so a
// hostile server could keep a page busy for ever. One cap, the Rust one, and a solve that ends.
// Red evidence (2026-11-28, puzzle.js's CAP_BITS put back to 32): "AssertionError: the website's
// cap is the relay's, actual: 32, expected: 16".
test('the website takes no puzzle past the relay\'s cap, and a solve always ends', () => {
  const caps = rustCaps();
  assert.equal(P.CAP_BITS, caps.bits, "the website's cap is the relay's");
  assert.equal(P.CAP_PARTS, caps.parts);
  const seed = 'cd'.repeat(32);
  assert.ok(P.sane({ seed, bits: caps.bits, parts: caps.parts }), 'the cap itself is taken');
  assert.ok(!P.sane({ seed, bits: caps.bits + 1, parts: 8 }), 'one bit past it is refused');
  assert.ok(!P.sane({ seed, bits: 12, parts: caps.parts + 1 }), 'one part past it is refused');
  // A part with no answer within its limit gives up (here a limit of 10 tries for 16 bits: an
  // answer in them is a one-in-six-thousand chance).
  assert.throws(() => P.solve({ seed, bits: 16, parts: 1 }, null, 10), /no answer found/);
});

test('the worker loads and solves a challenge', async () => {
  const sent = [];
  let onmessage = null;
  const scope = {
    postMessage: (m) => sent.push(m),
    importScripts: (...urls) => {
      for (const u of urls) {
        const file = path.join(ROOT, 'web', u.replace(/^\//, '').replace(/\?.*$/, ''));
        vm.runInContext(fs.readFileSync(file, 'utf8'), ctx, { filename: file });
      }
    },
  };
  const ctx = vm.createContext(scope);
  scope.self = ctx;
  scope.globalThis = ctx;
  vm.runInContext(fs.readFileSync(path.join(ROOT, 'web/shared/puzzle-worker.js'), 'utf8'), ctx);
  onmessage = ctx.onmessage || scope.self.onmessage;
  assert.equal(typeof onmessage, 'function', 'the worker listens');
  const p = { seed: 'cd'.repeat(32), bits: 10, parts: 8 };
  onmessage({ data: p });
  const done = sent.find((m) => m.nonces);
  assert.ok(done, 'the worker answered: ' + JSON.stringify(sent.slice(-2)));
  assert.equal(P.check(p, Array.from(done.nonces)), true, 'its answer is good');
  assert.equal(sent.filter((m) => m.progress !== undefined).length, 8, 'progress after each part');
});

/** A stand-in WebSocket for relay-session.js. */
function fakeSocketClass(log) {
  return class FakeWS {
    constructor(url) { this.url = url; this.readyState = 0; this.sent = []; log.sockets.push(this); setTimeout(() => { this.readyState = 1; if (this.onopen) this.onopen(); }, 0); }
    send(text) { this.sent.push(JSON.parse(text)); }
    close() { this.readyState = 3; if (this.onclose) this.onclose({}); }
    addEventListener(kind, fn) { this['on' + kind] = fn; }
    frame(obj) { if (this.onmessage) this.onmessage({ data: JSON.stringify(obj) }); }
  };
}

function session(puzzle) {
  const log = { sockets: [] };
  const RS = require(path.join(ROOT, 'web/shared/relay-session.js'));
  const create = RS.createRelaySession || RS;
  const s = create({
    getIdentity: async () => ({ dilithiumPublicHex: 'ab'.repeat(16), dilithiumSecret: new Uint8Array(4) }),
    signBytes: async () => new Uint8Array([1, 2, 3]),
    WebSocket: fakeSocketClass(log),
    location: { protocol: 'https:', host: 'relay.example.org' },
    storage: { getItem: () => null, setItem: () => {} },
    puzzle,
  });
  return { s, log };
}

const tick = () => new Promise((r) => setTimeout(r, 5));

async function signInUntilChallenge(s, log) {
  s.start ? s.start() : s.connect();
  for (let i = 0; i < 40 && !(log.sockets[0] && log.sockets[0].sent.length); i++) await tick();
  return log.sockets[0];
}

// Red evidence (2026-11-27, relay-session.js's `resp.puzzle = answer` removed): "AssertionError:
// the answer rides in identify_response.puzzle, actual: false".
test('a page\'s sign-in answers a challenge that carries a puzzle', async () => {
  const { s, log } = session(P);
  const sock = await signInUntilChallenge(s, log);
  assert.ok(sock, 'the page opened a socket and said who it is');
  const nonce = 'ef'.repeat(32);
  sock.frame({ type: 'identify_challenge', nonce, puzzle: { bits: 8, parts: 8, seconds: 60 } });
  // forChallenge in Node has no worker: it solves in slices on timers.
  for (let i = 0; i < 400 && !sock.sent.some((m) => m.type === 'identify_response'); i++) await tick();
  const resp = sock.sent.find((m) => m.type === 'identify_response');
  assert.ok(resp, 'the page answered');
  assert.ok(Array.isArray(resp.puzzle), 'the answer rides in identify_response.puzzle');
  assert.equal(P.check({ seed: nonce, bits: 8, parts: 8 }, resp.puzzle), true, 'and it is right');
});

test('a challenge without a puzzle is answered with none, and Cancel ends the sign-in', async () => {
  const plain = session({ forChallenge: () => Promise.resolve(undefined) });
  const sock = await signInUntilChallenge(plain.s, plain.log);
  sock.frame({ type: 'identify_challenge', nonce: '01'.repeat(32) });
  for (let i = 0; i < 40 && !sock.sent.some((m) => m.type === 'identify_response'); i++) await tick();
  const resp = sock.sent.find((m) => m.type === 'identify_response');
  assert.ok(resp && resp.puzzle === undefined, 'no puzzle asked, none sent: ' + JSON.stringify(resp));

  const cancelled = session({ forChallenge: () => Promise.resolve(null) });
  const sock2 = await signInUntilChallenge(cancelled.s, cancelled.log);
  sock2.frame({ type: 'identify_challenge', nonce: '02'.repeat(32), puzzle: { bits: 12, parts: 8 } });
  for (let i = 0; i < 40 && cancelled.s.state.status !== 'refused'; i++) await tick();
  assert.equal(cancelled.s.state.status, 'refused', 'Cancel ends the sign-in');
  assert.ok(!sock2.sent.some((m) => m.type === 'identify_response'), 'nothing is sent after Cancel');
});

test('the solve time here, and on a phone ten times slower (printed)', () => {
  const sb = P.seedBytes('00'.repeat(32));
  const start = process.hrtime.bigint();
  let tries = 0;
  while (Number(process.hrtime.bigint() - start) < 300e6) {
    P.searchPart(sb, 0, 64, tries, 50000);
    tries += 50000;
  }
  const rate = tries / (Number(process.hrtime.bigint() - start) / 1e9);
  const cap = { seed: '00'.repeat(32), bits: 16, parts: 8 };
  const here = P.expectedTries(cap) / rate;
  console.log(`puzzle: ${Math.round(rate)} tries/s here; the 16-bit cap averages ${here.toFixed(2)} s here, ${(here * 10).toFixed(2)} s on a phone ten times slower`);
  assert.ok(rate > 100000, 'the solver runs at a useful speed');
});
