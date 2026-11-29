// dm-v2-kat: the website's half of today's DM known-answer test (2026-11-29, the forward-secrecy
// work's conformance step; docs/design/dm-forward-secrecy.md, section 16a).
//
// The website's own chat code (web/chat/pq.js and web/chat/crypto.js, in the node:vm page of
// scripts/lib/chat-pq-page.js) seals each case of scripts/tests/fixtures/dm-v2-kat.json with its
// random draws GIVEN: the ML-KEM-768 encapsulation's 32-byte `m` and the AES-GCM nonce come from
// the fixture, in the order the page asks for them, and the ML-DSA-65 signature is noble's
// deterministic variant (FIPS 204, rnd all zeros), which is what the desktop signs. Nothing else on
// the sealing path is replaced: pqBuildDmPuts, the padding, pqDmSeal, the KDF, WebCrypto's
// AES-256-GCM and the envelope's JSON run as the website serves them.
//
// Used by scripts/dm-v2-kat-fixture.mjs (writes the website's answers into the fixture) and
// scripts/tests/dm-v2-kat.test.js (checks them, and the answers both apps share).

"use strict";

const { loadNoble, keysOf, chatPage } = require("./chat-pq-page.js");

const hex = (b) => Buffer.from(b).toString("hex");
const unhex = (s) => new Uint8Array(Buffer.from(s, "hex"));
const unb64 = (s) => new Uint8Array(Buffer.from(s, "base64"));
const utf8 = (s) => new TextEncoder().encode(s);

/** BLAKE3 (32 bytes, hex) with the vendored noble bundle. */
async function b3(bytes) {
  const m = await loadNoble();
  return hex(m.blake3(bytes, { dkLen: 32 }));
}

/** A case's text: `text`, or `text_repeat` {char, count} for the long ones. */
function textOf(c) {
  return c.text_repeat ? c.text_repeat.char.repeat(c.text_repeat.count) : c.text;
}

/**
 * The page's random draws, given. Unarmed, every draw is the platform's own randomness (the page's
 * set-up). Armed with a list, each draw takes the next entry, which must have the length asked
 * for; a draw past the list throws, and disarm() throws if any entry was left: the ORDER of the
 * page's draws is part of what is pinned.
 */
function givenRandomness() {
  let queue = null;
  return {
    arm(list) { queue = list.slice(); },
    disarm() {
      const left = queue ? queue.length : 0;
      queue = null;
      if (left) throw new Error(`${left} given random draw(s) were never asked for`);
    },
    /** The next given draw of `len` bytes, or null when unarmed. */
    take(len, what) {
      if (!queue) return null;
      const next = queue.shift();
      if (!next) throw new Error(`an unexpected random draw: ${what}, ${len} bytes`);
      if (next.length !== len) throw new Error(`a draw of ${len} bytes (${what}) where ${next.length} were given`);
      return next;
    },
  };
}

/**
 * The noble module with its random choices given: ML-KEM's `m` from `rand`, and ML-DSA-65 signing
 * with noble's deterministic variant (`extraEntropy: false`). The website signs hedged (a random
 * `rnd`); hedged and deterministic signatures verify alike, and the deterministic one is the
 * desktop's, so equal signature bytes prove the two apps sign the very same words.
 */
function nobleWith(noble, rand) {
  return {
    ...noble,
    ml_kem768: {
      ...noble.ml_kem768,
      encapsulate: (pk, msg) => {
        const m = msg || rand.take(32, "ML-KEM-768 m");
        return m ? noble.ml_kem768.encapsulate(pk, m) : noble.ml_kem768.encapsulate(pk);
      },
    },
    ml_dsa65: {
      ...noble.ml_dsa65,
      sign: (msg, sk, opts) => noble.ml_dsa65.sign(msg, sk, { ...(opts || {}), extraEntropy: false }),
    },
  };
}

/** A WebCrypto object whose getRandomValues draws from `rand` while it is armed. */
function cryptoWith(rand) {
  return {
    subtle: globalThis.crypto.subtle,
    getRandomValues(arr) {
      const given = rand.take(arr.length, "getRandomValues");
      if (!given) return globalThis.crypto.getRandomValues(arr);
      arr.set(given);
      return arr;
    },
  };
}

/** The sender's chat page with its draws given by `rand`, sealing to the fixture's recipient key. */
async function senderPage(fx, rand) {
  const noble = await loadNoble();
  return chatPage(fx.sender_master_byte, {
    peerKyber: fx.recipient_kyber_b64,
    noble: nobleWith(noble, rand),
    crypto: cryptoWith(rand),
  });
}

/** One copy's envelope, as the website wrote it: the shared answers and the website's own bytes. */
async function copyOf(envelope) {
  const e = JSON.parse(envelope);
  const body = unb64(e.ct_b64);
  return {
    keys: Object.keys(e),
    ek_ct_blake3: await b3(unb64(e.ek_ct_b64)),
    nonce_hex: hex(unb64(e.nonce_b64)),
    body_len: body.length,
    web_body_blake3: await b3(body),
    web_envelope_len: utf8(envelope).length,
    web_envelope_blake3: await b3(utf8(envelope)),
  };
}

/**
 * Case `i` sealed by the website: pqBuildDmPuts to the recipient, its draws given in the order the
 * page makes them (the recipient copy's m and nonce, then the sender copy's). Returns the answers
 * both apps share and the website's own (`web_*`), plus the raw pieces for the test.
 */
async function webCase(fx, i) {
  const c = fx.cases[i];
  const rand = givenRandomness();
  const page = await senderPage(fx, rand);
  const recipient = await keysOf(fx.recipient_master_byte);
  rand.arm([unhex(c.copies[0].m_hex), unhex(c.copies[0].nonce_hex), unhex(c.copies[1].m_hex), unhex(c.copies[1].nonce_hex)]);
  const built = await page.fn("pqBuildDmPuts")(textOf(c), recipient.key, c.ts, c.cert ? { ctlCert: c.cert } : undefined);
  rand.disarm();
  if (!built) throw new Error(`${c.name}: pqBuildDmPuts built nothing`);
  const innerJson = JSON.stringify(built.inner);
  const preimage = page.fn("_dmSigPreimage")(built.inner.from, built.inner.to, built.inner.ts, built.inner.text);
  return {
    page,
    built,
    innerJson,
    answers: {
      preimage_len: utf8(preimage).length,
      preimage_blake3: await b3(utf8(preimage)),
      sig_blake3: await b3(unb64(built.inner.sig)),
      inner_len: utf8(innerJson).length,
      web_inner_blake3: await b3(utf8(innerJson)),
      copies: [await copyOf(built.recipientPut.content), await copyOf(built.selfPut.content)],
    },
  };
}

/**
 * The desktop's inner payload of case 0 (`rust_inner_json`) sealed by the website's own pqDmSeal
 * from that copy's given draws: {ek_ct_blake3, nonce_hex, body_blake3}.
 */
async function sealRustInner(fx) {
  const c = fx.cases[0];
  const rand = givenRandomness();
  const page = await senderPage(fx, rand);
  rand.arm([unhex(c.copies[0].m_hex), unhex(c.copies[0].nonce_hex)]);
  const sealed = await page.fn("pqDmSeal")(fx.recipient_kyber_b64, c.rust_inner_json);
  rand.disarm();
  if (!sealed) throw new Error("pqDmSeal sealed nothing");
  return {
    ek_ct_blake3: await b3(unb64(sealed.ek_ct_b64)),
    nonce_hex: hex(unb64(sealed.nonce_b64)),
    body_blake3: await b3(unb64(sealed.ct_b64)),
  };
}

module.exports = { textOf, webCase, sealRustInner, b3, hex, unhex, unb64, utf8 };
