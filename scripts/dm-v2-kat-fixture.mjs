#!/usr/bin/env node
/**
 * dm-v2-kat-fixture.mjs: writes the WEBSITE'S answers (`web_*`) into
 * scripts/tests/fixtures/dm-v2-kat.json, today's sealed-sender v2 DM pinned byte for byte from fixed
 * randomness (2026-11-29, the forward-secrecy work's conformance step).
 *
 * The fixture's inputs and the desktop's answers are written first, by the Rust side:
 *   node scripts/lib-tests.js --crate humanity-engine write_the_rust_kat --ignored
 *   node scripts/dm-v2-kat-fixture.mjs
 *
 * Before writing, every answer the two apps share (the signed words, the signature, the padded
 * length, each copy's encapsulation, nonce and body length) must already agree with what the Rust
 * side wrote, and the website must seal the desktop's inner payload to the desktop's body: a
 * mismatch is a disagreement between the apps, so nothing is written. Rewrite only for an intended
 * change of the format. Nothing is installed or fetched (scripts/lib/dm-v2-kat.js).
 */
import { readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join } from 'node:path';

const require = createRequire(import.meta.url);
const { REPO } = require('./lib/chat-pq-page.js');
const { webCase, sealRustInner } = require('./lib/dm-v2-kat.js');

const FIXTURE = join(REPO, 'scripts', 'tests', 'fixtures', 'dm-v2-kat.json');

function fail(msg) {
  console.error(`dm-v2-kat-fixture: FAIL: ${msg}`);
  process.exit(1);
}

/** Keys sorted at every level, as the Rust writer's serde_json writes them, so the two writers agree. */
function sorted(v) {
  if (Array.isArray(v)) return v.map(sorted);
  if (v && typeof v === 'object') return Object.fromEntries(Object.keys(v).sort().map((k) => [k, sorted(v[k])]));
  return v;
}

let fx;
try { fx = JSON.parse(readFileSync(FIXTURE, 'utf8')); } catch (e) { fail(`${FIXTURE} does not read (${e.message}); write the Rust side first`); }
if (!Array.isArray(fx.cases) || !fx.cases.length) fail('the fixture has no cases; write the Rust side first');

for (let i = 0; i < fx.cases.length; i++) {
  const c = fx.cases[i];
  const { answers } = await webCase(fx, i);
  for (const k of ['preimage_len', 'preimage_blake3', 'sig_blake3', 'inner_len']) {
    if (answers[k] !== c[k]) fail(`${c.name}: ${k} is ${answers[k]} on the website, ${c[k]} on the desktop`);
  }
  c.web_inner_blake3 = answers.web_inner_blake3;
  for (let n = 0; n < 2; n++) {
    const got = answers.copies[n];
    const want = c.copies[n];
    for (const k of ['ek_ct_blake3', 'nonce_hex', 'body_len']) {
      if (got[k] !== want[k]) fail(`${c.name}, ${want.to} copy: ${k} is ${got[k]} on the website, ${want[k]} on the desktop`);
    }
    want.web_body_blake3 = got.web_body_blake3;
    want.web_envelope_len = got.web_envelope_len;
    want.web_envelope_blake3 = got.web_envelope_blake3;
  }
}
const cross = await sealRustInner(fx);
if (cross.body_blake3 !== fx.cases[0].copies[0].rust_body_blake3) fail('the website seals the desktop\'s inner payload to another body');

writeFileSync(FIXTURE, JSON.stringify(sorted(fx), null, 2) + '\n');
console.log(`dm-v2-kat-fixture: wrote the website's answers for ${fx.cases.length} cases into ${FIXTURE}`);
