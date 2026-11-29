// Today's DM format, byte for byte: the website's side (2026-11-29, the forward-secrecy work's
// conformance step, docs/design/dm-forward-secrecy.md section 16a; the operator's order of
// 2026-11-16: conformance tests first).
//
// Run: node --test scripts/tests/dm-v2-kat.test.js   (discovered by `just rig-tests`)
//
// The cross tests (pq-cross.test.js) prove each app OPENS the other's envelope; ML-KEM and the
// nonce are random, so they cannot pin bytes. These do: the website's own pqBuildDmPuts and pqDmSeal
// seal each case of scripts/tests/fixtures/dm-v2-kat.json with their random draws given
// (scripts/lib/dm-v2-kat.js), and every byte must be the pinned one:
//   - the answers both apps share: the signed words, the ML-DSA-65 signature (deterministic on both
//     here, so equal bytes prove equal words), the padded length in UTF-8 bytes, each copy's ML-KEM
//     ciphertext, shared secret, AES key, nonce and body length;
//   - the website's own bytes (`web_*`): its inner payload, bodies and envelopes, whose JSON keys
//     come in insertion order where the desktop's serde_json sorts them;
//   - the desktop's inner payload, sealed by the website's pqDmSeal from the same draws, gives the
//     desktop's body byte for byte (src/net/dm_pq_kat_tests.rs pins that body on the desktop).
// HOS_PQ_CROSS_DIR: a folder holding a changed copy of the fixture (how each test was seen red; the
// Rust test reads the same variable).

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const { REPO, loadNoble, keysOf, chatPage } = require("../lib/chat-pq-page.js");
const { textOf, webCase, sealRustInner, b3, hex, unb64, utf8 } = require("../lib/dm-v2-kat.js");

const DIR = process.env.HOS_PQ_CROSS_DIR || path.join(REPO, "scripts", "tests", "fixtures");
const FX = JSON.parse(fs.readFileSync(path.join(DIR, "dm-v2-kat.json"), "utf8"));

// Seen red 2026-11-29 with one hex digit of cases[2].copies[1].web_envelope_blake3 changed in a
// copy of the fixture: "friendship_pass_note, sender copy: web_envelope_blake3" failed; and with
// DM_PAD_BUCKETS's 16384 changed to 16380 in a copy of web/chat/crypto.js (HOS_WEB_DIR):
// "short_ascii: inner_len" failed.
test("every byte the website writes for a DM is the pinned one", async () => {
  const recipient = await keysOf(FX.recipient_master_byte);
  const sender = await keysOf(FX.sender_master_byte);
  assert.strictEqual(recipient.kyber, FX.recipient_kyber_b64, "the recipient's DM key is the one the desktop derives");
  assert.strictEqual(sender.kyber, FX.sender_kyber_b64, "the sender's DM key is the one the desktop derives");
  for (let i = 0; i < FX.cases.length; i++) {
    const c = FX.cases[i];
    const { built, answers } = await webCase(FX, i);
    assert.strictEqual(built.recipientPut.to, recipient.key, `${c.name}: the recipient's copy goes to the recipient`);
    assert.strictEqual(built.selfPut.to, sender.key, `${c.name}: the sender's copy goes to the sender's own mailbox`);
    assert.strictEqual(built.inner.text, textOf(c), `${c.name}: the text`);
    for (const k of ["preimage_len", "preimage_blake3", "sig_blake3", "inner_len", "web_inner_blake3"]) {
      assert.strictEqual(answers[k], c[k], `${c.name}: ${k}`);
    }
    for (let n = 0; n < 2; n++) {
      const got = answers.copies[n];
      const want = c.copies[n];
      assert.deepStrictEqual(got.keys, ["v", "ek_ct_b64", "nonce_b64", "ct_b64"], `${c.name}, ${want.to} copy: the envelope's fields, nobody's key`);
      for (const k of ["ek_ct_blake3", "nonce_hex", "body_len", "web_body_blake3", "web_envelope_len", "web_envelope_blake3"]) {
        assert.strictEqual(got[k], want[k], `${c.name}, ${want.to} copy: ${k}`);
      }
    }
  }
});

// Seen red 2026-11-29 with one hex digit of cases[0].copies[0].rust_body_blake3 changed in a copy
// of the fixture: "the website's pqDmSeal gives the desktop's body" failed.
test("the website seals the desktop's inner payload to the desktop's bytes", async () => {
  const c = FX.cases[0];
  assert.strictEqual(await b3(utf8(c.rust_inner_json)), c.rust_inner_blake3, "the fixture's desktop payload is the one the desktop pins");
  assert.strictEqual(utf8(c.rust_inner_json).length, c.inner_len, "and has the shared padded length");
  const got = await sealRustInner(FX);
  assert.strictEqual(got.ek_ct_blake3, c.copies[0].ek_ct_blake3, "the same encapsulation");
  assert.strictEqual(got.nonce_hex, c.copies[0].nonce_hex, "the same nonce");
  assert.strictEqual(got.body_blake3, c.copies[0].rust_body_blake3, "the website's pqDmSeal gives the desktop's body");
  // The two apps' payloads are the same object, their keys in another order.
  const { innerJson } = await webCase(FX, 0);
  const sortedKeys = (o) => Object.fromEntries(Object.keys(o).sort().map((k) => [k, o[k]]));
  assert.deepStrictEqual(sortedKeys(JSON.parse(innerJson)), sortedKeys(JSON.parse(c.rust_inner_json)), "the same fields and values");
  assert.notStrictEqual(innerJson, c.rust_inner_json, "in another key order (pinned on purpose: each app reads either)");
});

// Seen red 2026-11-29 with one hex digit of cases[1].copies[1].aes_key_hex changed in a copy of the
// fixture: "utf8_two_three_four_byte, sender copy: the AES key" failed.
test("the shared secrets and AES keys are the pinned ones, and the website's envelopes open and verify", async () => {
  const m = await loadNoble();
  const holders = [await keysOf(FX.recipient_master_byte), await keysOf(FX.sender_master_byte)];
  const pages = [await chatPage(FX.recipient_master_byte), await chatPage(FX.sender_master_byte)];
  for (let i = 0; i < FX.cases.length; i++) {
    const c = FX.cases[i];
    const { built, innerJson } = await webCase(FX, i);
    const envelopes = [built.recipientPut.content, built.selfPut.content];
    for (let n = 0; n < 2; n++) {
      const want = c.copies[n];
      const e = JSON.parse(envelopes[n]);
      const ss = m.ml_kem768.decapsulate(unb64(e.ek_ct_b64), holders[n].kyb.secretKey);
      assert.strictEqual(hex(ss), want.ss_hex, `${c.name}, ${want.to} copy: the shared secret`);
      const aesKey = m.blake3.create({ context: utf8("hum/dm-aes/v1"), dkLen: 32 }).update(ss).digest();
      assert.strictEqual(hex(aesKey), want.aes_key_hex, `${c.name}, ${want.to} copy: the AES key`);
      const opened = await pages[n].fn("pqOpenDmEnvelope")(envelopes[n]);
      assert.ok(opened, `${c.name}, ${want.to} copy: opens and its signature verifies in the website's code`);
      assert.strictEqual(opened.text, textOf(c), `${c.name}, ${want.to} copy: the text comes back`);
      assert.strictEqual(opened.cert, c.cert || null, `${c.name}, ${want.to} copy: the cert comes back`);
      assert.strictEqual(await pages[1 - n].fn("pqOpenDmEnvelope")(envelopes[n]), null, `${c.name}, ${want.to} copy: the other key does not open it`);
      const plain = await pages[n].fn("pqDmOpen")(holders[n].kyb.secretKey, e.ek_ct_b64, e.nonce_b64, e.ct_b64);
      assert.strictEqual(plain, innerJson, `${c.name}, ${want.to} copy: the body is the inner payload, whole`);
    }
  }
});
