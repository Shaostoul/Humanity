// DM sessions v3's key schedule, recomputed on the website's side (2026-11-29; rung 2, increment 1 of
// docs/design/dm-forward-secrecy.md, its section 5.8).
//
// Run: node --test scripts/tests/dm3-key-schedule.test.js   (discovered by `just rig-tests`)
//
// The operator decided (2026-11-20) that the website will run the desktop's own Rust implementation
// compiled to WebAssembly, so no second implementation of the protocol ships. This test is not one:
// it is an independent check of the vectors (scripts/tests/fixtures/dm-v3/key-schedule-v1.json,
// written and checked by crates/humanity-dm) against the WORDS of the specification, with another
// BLAKE3 and another ML-KEM-768 (the vendored noble bundle the website serves). Every value is
// rebuilt here from the inputs and section 5.8 alone, never from the Rust code, so the vectors, the
// specification and the crate are held to one another, and a reviewer can check the vectors without
// reading Rust.
//
// HOS_DM3_VECTORS: the path of a changed copy of the vectors (how each test was seen red; the
// crate's test reads the same variable).

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const { REPO, loadNoble, keysOf } = require("../lib/chat-pq-page.js");

const FILE = process.env.HOS_DM3_VECTORS || path.join(REPO, "scripts", "tests", "fixtures", "dm-v3", "key-schedule-v1.json");
const V = JSON.parse(fs.readFileSync(FILE, "utf8"));

const enc = (s) => new TextEncoder().encode(s);
const hex = (b) => Buffer.from(b).toString("hex");
const unhex = (s) => new Uint8Array(Buffer.from(s, "hex"));
const cat = (...parts) => {
  const out = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
  let at = 0;
  for (const p of parts) { out.set(p, at); at += p.length; }
  return out;
};

// Section 5.8's notation, as its words define it.
/** u32(n): four bytes, big-endian. */
const u32 = (n) => { const b = new Uint8Array(4); new DataView(b.buffer).setUint32(0, n, false); return b; };
/** lp(x) = u32(len(x)) ‖ x. */
const lp = (x) => cat(u32(x.length), x);
/** DK(context, x): BLAKE3 derive_key with the context string, n bytes of output. */
const DK = (m, context, x, n) => m.blake3.create({ context: enc(context), dkLen: n }).update(x).digest();
/** KH(k, x): BLAKE3 keyed hash under the 32-byte key k. */
const KH = (m, k, x) => m.blake3.create({ key: k, dkLen: 32 }).update(x).digest();
/** The specification's four contexts and two chain bytes, written out from its text. */
const SPEC = {
  domains: { start: "hum/dm3/start/v1", init: "hum/dm3/init/v1", root: "hum/dm3/root/v1", msg: "hum/dm3/msg/v1" },
  chain: { message: 0x01, next: 0x02 },
  version: 3,
};

/**
 * One message on chain key `ck`: {mk, key, next}. The key is 32 bytes; there is no derived nonce
 * (the nonce of each seal under the key is the sealer's random draw, carried in the wrap: 5.8).
 */
function message(m, ck) {
  const mk = KH(m, ck, Uint8Array.of(SPEC.chain.message));
  const next = KH(m, ck, Uint8Array.of(SPEC.chain.next));
  return { mk, key: DK(m, SPEC.domains.msg, mk, 32), next };
}

/**
 * The conversation the vectors must hold, from the crate's notes: a start and three changes of
 * turn, taken by a, b, a, b, with 3, 2, 2 and 1 messages, and these turn numbers. A vectors file
 * cut short would otherwise pass every value check below with fewer values to check.
 */
const CONVERSATION = [
  { by: "a", chain: "start", epoch_s: 1, messages: 3 },
  { by: "b", epoch_s: 1, epoch_r: 1, messages: 2 },
  { by: "a", epoch_s: 2, epoch_r: 1, messages: 2 },
  { by: "b", epoch_s: 2, epoch_r: 2, messages: 1 },
];
const MESSAGE_FIELDS = ["aes_key_hex", "ck_hex", "mk_hex", "n"];

/** Checks a chain's messages against the vectors, from chain key `ck`. */
function checkMessages(m, ck, msgs, where) {
  msgs.forEach((want, n) => {
    assert.strictEqual(want.n, n, `${where}: message ${n} is numbered ${n}`);
    const got = message(m, ck);
    assert.strictEqual(hex(got.mk), want.mk_hex, `${where}, message ${n}: the message key`);
    assert.strictEqual(hex(got.key), want.aes_key_hex, `${where}, message ${n}: the AES key`);
    assert.strictEqual(hex(got.next), want.ck_hex, `${where}, message ${n}: the next chain key`);
    ck = got.next;
  });
}

// Seen red 2026-11-29 with the vectors' domains.root changed to "hum/dm3/root/v2" in a copy:
// "the root step's context" failed.
test("the vectors name the specification's contexts, chain bytes, version and KEM", () => {
  assert.strictEqual(V.domains.start, SPEC.domains.start, "the transcript's context");
  assert.strictEqual(V.domains.init, SPEC.domains.init, "the first keys' context");
  assert.strictEqual(V.domains.root, SPEC.domains.root, "the root step's context");
  assert.strictEqual(V.domains.msg, SPEC.domains.msg, "the message key's context");
  assert.deepStrictEqual(V.chain_bytes, SPEC.chain, "the chain step's two bytes");
  assert.strictEqual(V.version, SPEC.version, "version 3");
  assert.strictEqual(V.kem, "mlkem768", "ML-KEM-768 (the only KEM until X-Wing)");
});

// Seen red 2026-11-29 (after the critic's review found the value checks passing on a vectors file
// cut short) with turns[2].messages emptied in a copy: "turn 2: 2 messages" failed; with every turn
// after the start removed: "a start and three changes of turn" failed; and with the first version's
// vectors, whose messages carried a derived nonce: "turn 0, message 0: its fields" failed.
test("the vectors hold the whole conversation: four chains of 3, 2, 2 and 1 messages", () => {
  assert.strictEqual(V.turns.length, CONVERSATION.length, "a start and three changes of turn");
  CONVERSATION.forEach((want, i) => {
    const t = V.turns[i];
    assert.strictEqual(t.by, want.by, `turn ${i}: taken by ${want.by}`);
    assert.strictEqual(t.epoch_s, want.epoch_s, `turn ${i}: its turn number`);
    assert.strictEqual(t.epoch_r, want.epoch_r, `turn ${i}: the other device's turn number`);
    assert.strictEqual(t.chain, want.chain, `turn ${i}: the start's chain or a turn's`);
    assert.strictEqual(t.messages.length, want.messages, `turn ${i}: ${want.messages} messages`);
    t.messages.forEach((msg, n) => {
      assert.deepStrictEqual(Object.keys(msg).sort(), MESSAGE_FIELDS, `turn ${i}, message ${n}: its fields`);
    });
    if (i > 0) {
      for (const k of ["rpk_seed_hex", "rpk_hex", "m_hex", "ct_hex", "ss_hex", "binding_len", "binding_blake3", "rk_hex", "ck_hex"]) {
        assert.ok(t[k] !== undefined && t[k] !== "", `turn ${i}: ${k}`);
      }
    }
  });
  for (const k of ["rpk_seed_hex", "rpk_hex", "m_hex", "ct0_hex", "ss0_hex", "transcript_input_hex", "transcript_hex", "rk_hex", "ck_hex"]) {
    assert.ok(V.start[k], `the start: ${k}`);
  }
});

// Seen red 2026-11-29 with one hex digit of turns[1].ct_hex changed in a copy: "turn 1 by b: the
// ciphertext" failed.
test("every KEM value and fingerprint is real: noble makes the same keys, ciphertexts and secrets", async () => {
  const m = await loadNoble();
  for (const who of ["a", "b"]) {
    const { dil } = await keysOf(V[who].master_byte);
    assert.strictEqual(hex(m.blake3(dil.publicKey, { dkLen: 32 })), V[who].fingerprint_hex, `${who}: the fingerprint is BLAKE3 of the ML-DSA-65 key`);
  }
  const spk = m.ml_kem768.keygen(unhex(V.spk_seed_hex));
  assert.strictEqual(hex(spk.publicKey), V.spk_hex, "the prekey");
  const s = V.start;
  const startRpk = m.ml_kem768.keygen(unhex(s.rpk_seed_hex));
  assert.strictEqual(hex(startRpk.publicKey), s.rpk_hex, "the starter's first ratchet key");
  const e0 = m.ml_kem768.encapsulate(spk.publicKey, unhex(s.m_hex));
  assert.strictEqual(hex(e0.cipherText), s.ct0_hex, "the start's ciphertext");
  assert.strictEqual(hex(e0.sharedSecret), s.ss0_hex, "the start's shared secret");
  assert.strictEqual(hex(m.ml_kem768.decapsulate(e0.cipherText, spk.secretKey)), s.ss0_hex, "the recipient's device opens it to the same secret");
  let peer = startRpk;
  V.turns.slice(1).forEach((t, i) => {
    const where = `turn ${i + 1} by ${t.by}`;
    const own = m.ml_kem768.keygen(unhex(t.rpk_seed_hex));
    assert.strictEqual(hex(own.publicKey), t.rpk_hex, `${where}: the new ratchet key`);
    const e = m.ml_kem768.encapsulate(peer.publicKey, unhex(t.m_hex));
    assert.strictEqual(hex(e.cipherText), t.ct_hex, `${where}: the ciphertext`);
    assert.strictEqual(hex(e.sharedSecret), t.ss_hex, `${where}: the shared secret`);
    assert.strictEqual(hex(m.ml_kem768.decapsulate(e.cipherText, peer.secretKey)), t.ss_hex, `${where}: the other device opens it`);
    peer = own;
  });
});

// Seen red 2026-11-29 with one hex digit of start.transcript_hex changed in a copy: "the transcript"
// failed.
test("the start: its transcript, built from section 5.8's words, and the first root and chain keys", async () => {
  const m = await loadNoble();
  const s = V.start;
  const input = cat(
    Uint8Array.of(SPEC.version),
    lp(enc(V.kem)),
    unhex(V.a.fingerprint_hex),
    unhex(V.a.device_hex),
    unhex(V.b.fingerprint_hex),
    unhex(V.b.device_hex),
    u32(V.spk_id),
    lp(unhex(V.spk_hex)),
    lp(unhex(s.ct0_hex)),
    lp(unhex(s.rpk_hex)),
    unhex(V.sid_hex),
  );
  assert.strictEqual(hex(input), s.transcript_input_hex, "the transcript's input");
  const transcript = DK(m, SPEC.domains.start, input, 32);
  assert.strictEqual(hex(transcript), s.transcript_hex, "the transcript");
  const first = DK(m, SPEC.domains.init, cat(unhex(s.ss0_hex), transcript), 64);
  assert.strictEqual(hex(first.slice(0, 32)), s.rk_hex, "the first root key");
  assert.strictEqual(hex(first.slice(32)), s.ck_hex, "the starter's first chain key");
});

// Seen red 2026-11-29 with one hex digit of turns[3].messages[0].aes_key_hex changed in a copy:
// "turn 3 by b, message 0: the AES key" failed.
test("every change of turn and every message: the root steps and the chains", async () => {
  const m = await loadNoble();
  assert.strictEqual(V.turns[0].chain, "start", "the first chain is the start's");
  assert.strictEqual(V.turns[0].by, "a", "and the starter's");
  checkMessages(m, unhex(V.start.ck_hex), V.turns[0].messages, "the start's chain");
  let rk = unhex(V.start.rk_hex);
  V.turns.slice(1).forEach((t, i) => {
    const where = `turn ${i + 1} by ${t.by}`;
    assert.notStrictEqual(t.by, V.turns[i].by, `${where}: turns alternate`);
    const binding = cat(u32(t.epoch_s), u32(t.epoch_r), lp(unhex(t.ct_hex)), lp(unhex(t.rpk_hex)));
    assert.strictEqual(binding.length, t.binding_len, `${where}: the binding's length`);
    assert.strictEqual(hex(m.blake3(binding, { dkLen: 32 })), t.binding_blake3, `${where}: the binding`);
    const out = DK(m, SPEC.domains.root, cat(rk, unhex(t.ss_hex), binding), 64);
    assert.strictEqual(hex(out.slice(0, 32)), t.rk_hex, `${where}: the new root key`);
    assert.strictEqual(hex(out.slice(32)), t.ck_hex, `${where}: the new chain key`);
    checkMessages(m, out.slice(32), t.messages, where);
    rk = out.slice(0, 32);
  });
});
