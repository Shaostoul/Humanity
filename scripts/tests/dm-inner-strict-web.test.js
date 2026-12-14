// A DM's envelope and its signed inner part, the website's half (BUG-517, 2026-12-13): the chat's
// own web/chat/pq.js and web/chat/crypto.js `pqOpenDmEnvelope` (over web/shared/strict-json.js),
// held to the shared fixture scripts/tests/fixtures/dm-inner-strict-v1.json, which the desktop's
// src/net/dm_pq.rs is held to by dm_pq_strict_tests.rs. Every case is a text the two apps read
// differently until BUG-517 (a `ts` written 1.0, base64 respelled, a key named twice, a byte-order
// mark, a byte that is not UTF-8...), with the one answer both now give.
//
// Run: node --test scripts/tests/dm-inner-strict-web.test.js   (in `just rig-tests`)
//
// Pure node: the page's real pq.js and crypto.js in a node:vm page (scripts/lib/chat-pq-page.js)
// with the vendored noble bundle; each inner case is really sealed to the page's own DM key, so
// the page opens it exactly as it opens mail. HOS_WEB_DIR points the test at another copy of web/
// (how it was seen red on the code before BUG-517).

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");

const REPO = path.join(__dirname, "..", "..");
const WEB = process.env.HOS_WEB_DIR || path.join(REPO, "web");
const { loadNoble, chatPage } = require(path.join(REPO, "scripts", "lib", "chat-pq-page.js"));
const SJ = require(path.join(WEB, "shared", "strict-json.js"));
const SEALED = require(path.join(REPO, "scripts", "lib", "sealed-dm.js"));
const FX = JSON.parse(fs.readFileSync(path.join(REPO, "scripts", "tests", "fixtures", "dm-inner-strict-v1.json"), "utf8"));

const enc = (s) => new TextEncoder().encode(s);
const b64 = (u8) => Buffer.from(u8).toString("base64");
const plainOf = (c) => new Uint8Array(c.plain_b64 !== undefined ? Buffer.from(c.plain_b64, "base64") : Buffer.from(c.plain, "utf8"));
const shown = (r) => (r ? { from: r.from, to: r.to, ts: r.ts, text: r.text, cert: r.cert } : null);

/** `bytes` sealed for the holder of `kyberB64`, as pq.js pqDmSeal seals text: the v2 wire envelope. */
async function sealBytes(kyberB64, bytes) {
  const noble = await loadNoble();
  const { cipherText, sharedSecret } = noble.ml_kem768.encapsulate(Buffer.from(kyberB64, "base64"));
  const keyBytes = noble.blake3.create({ context: enc("hum/dm-aes/v1"), dkLen: 32 }).update(sharedSecret).digest();
  const key = await crypto.subtle.importKey("raw", keyBytes, { name: "AES-GCM" }, false, ["encrypt"]);
  const iv = crypto.getRandomValues(new Uint8Array(12));
  const body = new Uint8Array(await crypto.subtle.encrypt({ name: "AES-GCM", iv }, key, bytes));
  return JSON.stringify({ v: 2, ek_ct_b64: b64(cipherText), nonce_b64: b64(iv), ct_b64: b64(body) });
}

let PAGE = null;
async function page() {
  if (!PAGE) PAGE = await chatPage(FX.recipient_master_byte, { webDir: WEB });
  return PAGE;
}

// Seen red 2026-12-13 on the code before BUG-517 (HOS_WEB_DIR at a copy of main's web/): 18 inner
// cases opened that the fixture refuses (see docs/BUGS.md, BUG-517, for every line).
test("every inner case, sealed to this page, opens through pqOpenDmEnvelope as the fixture says", async () => {
  const p = await page();
  const open = p.fn("pqOpenDmEnvelope");
  assert.ok(FX.inner.length >= 30, "the fixture lost cases");
  const wrong = [];
  for (const c of FX.inner) {
    const got = shown(await open(await sealBytes(p.me.kyber, plainOf(c))));
    const want = c.refused === null ? c.result : null;
    if (JSON.stringify(got) !== JSON.stringify(want)) wrong.push(`${c.name}: ${got ? "opened" : "refused"}, the fixture says ${c.refused || "accepted"}`);
  }
  assert.deepEqual(wrong, [], `${wrong.length} case(s) read otherwise`);
});

test("every envelope case opens through pqOpenDmEnvelope as the fixture says", async () => {
  const p = await page();
  const open = p.fn("pqOpenDmEnvelope");
  assert.ok(FX.envelope.length >= 12, "the fixture lost cases");
  const wrong = [];
  for (const c of FX.envelope) {
    const got = shown(await open(c.text));
    const want = c.refused === null ? c.result : null;
    if (JSON.stringify(got) !== JSON.stringify(want)) wrong.push(`${c.name}: ${got ? "opened" : "refused"}, the fixture says ${c.refused || "accepted"}`);
  }
  assert.deepEqual(wrong, [], `${wrong.length} case(s) read otherwise`);
});

test("the refusals are the desktop's, word for word", async () => {
  const noble = await loadNoble();
  const verify = async (pub, m, sig) => { try { return noble.ml_dsa65.verify(sig, m, pub); } catch (e) { return false; } };
  const p = await page();
  const dmOpen = p.fn("pqDmOpen");
  const secret = p.fn("myKyberSecret");
  for (const c of FX.inner) {
    const text = SJ.dmText(plainOf(c));
    const r = text === null ? { ok: false, reason: "utf8" } : await SJ.dmVerify(text, verify);
    assert.equal(r.ok ? null : r.reason, c.refused, c.name);
    if (r.ok) assert.deepEqual(shown(r.inner), c.result, c.name);
  }
  for (const c of FX.envelope) {
    const env = SJ.dmEnvelope(c.text);
    let word = env.ok ? null : env.reason;
    if (env.ok) {
      const plain = await dmOpen(secret, env.ek, env.nonce, env.ct);
      if (plain === null) word = "open";
      else {
        const r = await SJ.dmVerify(plain, verify);
        word = r.ok ? null : r.reason;
        if (r.ok) assert.deepEqual(shown(r.inner), c.result, c.name);
      }
    }
    assert.equal(word, c.refused, c.name);
  }
});

test("the rigs' Node twin of the desktop reader (scripts/lib/sealed-dm.js) reads every case the same", async () => {
  const noble = await loadNoble();
  const seed = new Uint8Array(32).fill(FX.recipient_master_byte);
  const kyb = noble.ml_kem768.keygen(noble.blake3.create({ context: enc("hum/kyber768/v1"), dkLen: 64 }).update(seed).digest());
  const read = (fn) => { try { return shown(fn()); } catch (e) { return null; } };
  for (const c of FX.inner) {
    const text = SJ.dmText(plainOf(c));
    const got = text === null ? null : read(() => SEALED.verifyInner(noble, text));
    assert.deepEqual(got, c.refused === null ? c.result : null, c.name);
  }
  for (const c of FX.envelope) {
    const got = read(() => SEALED.verifyInner(noble, SEALED.openV2(noble, kyb.secretKey, c.text)));
    assert.deepEqual(got, c.refused === null ? c.result : null, c.name);
  }
});

test("what the website writes reads back: a padded DM and a friendship-pass note", async () => {
  const p = await page();
  p.ctx.getPeerEcdhPublic = () => p.me.kyber;
  const built = await p.fn("pqBuildDmPuts")("Grüße 🌍", p.me.key, 1763500000000, { ctlCert: '{"pass":1}' });
  assert.ok(built, "the page built the DM");
  const opened = await p.fn("pqOpenDmEnvelope")(built.recipientPut.content);
  assert.deepEqual(shown(opened), { from: p.me.key, to: p.me.key, ts: 1763500000000, text: "Grüße 🌍", cert: '{"pass":1}' });
});

test("every DM reader on the website goes through the one strict reader", () => {
  for (const rel of ["chat/crypto.js", "shared/mine-tasks.js", "shared/org-engine.js"]) {
    const src = fs.readFileSync(path.join(WEB, rel), "utf8");
    assert.match(src, /\.dmEnvelope\(/, `${rel} reads the envelope with HosStrictJson.dmEnvelope`);
    assert.match(src, /\.dmVerify\(/, `${rel} reads the inner part with HosStrictJson.dmVerify`);
  }
});
