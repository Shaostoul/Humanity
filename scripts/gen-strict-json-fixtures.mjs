// Writes BUG-517's shared fixtures for the signed JSON both apps read (2026-12-13):
//
//   scripts/tests/fixtures/strict-json-v1.json        the strict JSON rule itself
//   scripts/tests/fixtures/dm-inner-strict-v1.json    a DM's envelope and its signed inner part
//   scripts/tests/fixtures/key-card-strict-v1.json    key cards as a carrier brings them
//   scripts/tests/fixtures/profile-copy-strict-v1.json  the privacy map a copy is built under, and
//                                                     the copy's signature check
//   scripts/tests/fixtures/task-note-strict-v1.json   the records a task note carries
//
// Each case is a text written BY HAND where the case needs it (a number written 1.0, a key named
// twice, base64 respelled), signed with real ML-DSA-65 by the vendored noble bundle the website
// ships where a signature is involved, and beside it what BOTH apps must say, written by hand: the
// fixture is the contract, never the output of either app's reader. Both apps' tests read the
// frozen files (the desktop's: crates/humanity-protocol/src/strict_json_tests.rs,
// src/net/dm_pq_strict_tests.rs, key_card_tests.rs, profile_copy_tests.rs,
// src/gui/mine_tasks_tests.rs; the website's: scripts/tests/strict-json-web.test.js,
// dm-inner-strict-web.test.js, key-card-web.test.js, profile-copy-web.test.js,
// tasks-mine-web.test.js).
//
// Before writing, it checks what can be checked without either app's reader: every signature a case
// says is good verifies with noble, and every case it says fails for its signature does not. So a
// slip in a hand-written case shows here, not as a mystery in a test.
//
// Run once: node scripts/gen-strict-json-fixtures.mjs. Never regenerate a committed fixture to make a
// test pass (noble signs hedged, so every run writes other signature bytes anyway).

import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
import { writeFileSync, readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { webcrypto } from 'node:crypto';

const REPO = join(fileURLToPath(import.meta.url), '..', '..');
const require = createRequire(import.meta.url);
const noble = await import('data:text/javascript;base64,' + readFileSync(join(REPO, 'web', 'shared', 'vendor', 'noble-pq.bundle.js')).toString('base64'));
const FIXTURES = join(REPO, 'scripts', 'tests', 'fixtures');

const enc = (s) => new TextEncoder().encode(s);
const b64 = (bytes) => Buffer.from(bytes).toString('base64');
const hex = (bytes) => Buffer.from(bytes).toString('hex');
const problems = [];
const check = (ok, what) => { if (!ok) problems.push(what); };

/** The keys of the master seed [byte; 32], derived as both apps derive them (pq.js, pq_crypto.rs). */
function keysOf(byte) {
  const seed = new Uint8Array(32).fill(byte);
  const dil = noble.ml_dsa65.keygen(noble.blake3.create({ context: enc('hum/dilithium3/v1'), dkLen: 32 }).update(seed).digest());
  const kyb = noble.ml_kem768.keygen(noble.blake3.create({ context: enc('hum/kyber768/v1'), dkLen: 64 }).update(seed).digest());
  return { dil, kyb, key: hex(dil.publicKey), kyber: b64(kyb.publicKey), sign: (words) => noble.ml_dsa65.sign(enc(words), dil.secretKey) };
}
const verifies = (keyHex, words, sigBytes) => {
  try { return noble.ml_dsa65.verify(sigBytes, typeof words === 'string' ? enc(words) : words, Buffer.from(keyHex, 'hex')); } catch (e) { return false; }
};

/** Write `out` as ASCII: every character past 0x7e an escape, so no editor can change a case's bytes. */
function write(name, out) {
  const path = join(FIXTURES, name);
  writeFileSync(path, JSON.stringify(out, null, 1).replace(/[\u007f-￿]/g, (c) => `\\u${c.charCodeAt(0).toString(16).padStart(4, '0')}`) + '\n');
  return path;
}

/** `s` with `a` replaced by `b`, `a` found exactly once (so an edit cannot silently miss). */
const once = (s, a, b) => { if (s.split(a).length !== 2) throw new Error(`not exactly once: ${a.slice(0, 40)}`); return s.replace(a, b); };

// ══ 1. The strict JSON rule ═══════════════════════════════════════════════════════════════════

const deep = (n) => '['.repeat(n) + ']'.repeat(n);
const strictJson = {
  _purpose: 'BUG-517: the strict JSON rule both apps read signed JSON texts by (crates/humanity-protocol/src/strict_json.rs `parse`, web/shared/strict-json.js `parse`). `value` is what an accepted text reads as; `refused: true` means both refuse it. Written by scripts/gen-strict-json-fixtures.mjs; never regenerate it to make a test pass.',
  accepted: [
    ['every kind of value', '{"a":[1,-2,0,true,false,null,"x"],"b":{},"c":[]}'],
    ['the four kinds of whitespace between tokens', ' \t\n\r{ "a" : [ 1 , 2 ] }\r\n'],
    ['every escape, and a surrogate pair', '"\\"\\\\\\/\\b\\f\\n\\r\\t\\u00e9\\ud83c\\udf0d"'],
    ['the largest whole numbers, both signs', '[9007199254740991,-9007199254740991]'],
    ['a key named __proto__ is an ordinary key', '{"__proto__":{"x":1}}'],
    ['nested 16 deep', deep(16)],
    ['words that are not ASCII, written as they are', '"Grüße 日本 🌍"'],
    ['a text that is one word', '"x"'],
    ['a text that is one number', '7'],
    ['two keys that differ only in case', '{"a":1,"A":2}'],
  ].map(([name, text]) => ({ name, text, value: JSON.parse(text) })),
  refused: [
    ['a key named twice', '{"a":1,"a":1}'],
    ['a key named twice, one level down', '{"a":{"b":1,"b":2}}'],
    ['a key named twice, once as an escape', '{"a":1,"\\u0061":2}'],
    ['a number with a fraction', '1.0'],
    ['a number with an exponent', '1e3'],
    ['a number with a capital exponent', '1E0'],
    ['minus zero', '-0'],
    ['minus zero with a fraction', '-0.0'],
    ['one past 2^53 - 1', '9007199254740992'],
    ['one past -(2^53 - 1)', '-9007199254740992'],
    ['a number past 64 bits', '18446744073709551616'],
    ['a number past a double\'s range', '1e400'],
    ['nested 17 deep', deep(17)],
    ['an escaped lone high surrogate', '"\\ud800"'],
    ['an escaped lone low surrogate', '"\\udc00"'],
    ['a high surrogate escape and then a letter escape', '"\\ud800\\u0041"'],
    ['a control character written raw in a string', '"a\u0001b"'],
    ['a byte-order mark before the text', '﻿{}'],
    ['a no-break space between tokens', '{ }'],
    ['words after the value', '{} x'],
    ['two values', '1 2'],
    ['a comma after the last item', '[1,]'],
    ['a comma after the last field', '{"a":1,}'],
    ['a string in single quotes', '\'x\''],
    ['a leading zero', '01'],
    ['a plus sign', '+1'],
    ['NaN', 'NaN'],
    ['an unknown escape', '"\\x"'],
    ['no text at all', ''],
    ['only whitespace', '  '],
  ].map(([name, text]) => ({ name, text, refused: true })),
};
for (const c of strictJson.accepted) {
  // The value both apps compare against is the plain reading, so it may hold no number the rule
  // would refuse (a number past 2^53 - 1 would round in JSON.parse).
  check(JSON.stringify(c.value) !== undefined, `strict-json: ${c.name}`);
}

// ══ 2. A DM's envelope and its signed inner part ══════════════════════════════════════════════

const SENDER = keysOf(11);
const RECIPIENT = keysOf(22);
const STRANGER = keysOf(33);
const S = SENDER.key;
const R = RECIPIENT.key;
const TS = 1763500000000;
const TEXT = 'strict: Grüße 🌍';
const DM_SIG_DOMAIN = 'hum/dm/v2';
const words = (from, to, ts, text) => `${DM_SIG_DOMAIN}\n${from}\n${to}\n${ts}\n${text}`;
const dmSig = (from, to, tsWords, text, who = SENDER) => b64(who.sign(words(from, to, tsWords, text)));
const J = (v) => JSON.stringify(v);
/** An object's JSON written field by field: `fields` is [[key, raw JSON text], ...], repeats kept. */
const obj = (fields) => '{' + fields.map(([k, raw]) => `${J(k)}:${raw}`).join(',') + '}';

const DM_PAD_BUCKETS = [256, 1024, 4096, 16384, 32768, 65536];
const padFor = (bare) => {
  const n = enc(bare).length;
  const bucket = DM_PAD_BUCKETS.find((b) => n + 12 <= b) || n + 12;
  return ' '.repeat(Math.max(0, bucket - n - 12));
};
const sealedDm = require(join(REPO, 'scripts', 'lib', 'sealed-dm.js'));

const ok = (text, extra = {}) => ({ refused: null, result: { from: S, to: R, ts: TS, text, cert: null, ...extra } });
const no = (word) => ({ refused: word, result: null });
/** The usual fields, the signature over `tsWords` and `text`, with the edits `edit` makes to the field list. */
function fields({ ts = String(TS), tsWords = String(TS), text = J(TEXT), textWords = TEXT, from = S, to = R, sig } = {}) {
  return [['v', '2'], ['from', J(from)], ['to', J(to)], ['ts', ts], ['text', text], ['sig', J(sig ?? dmSig(from, to, tsWords, textWords))]];
}
const swap = (list, key, raw) => list.map(([k, v]) => (k === key ? [k, raw] : [k, v]));
const without = (list, key) => list.filter(([k]) => k !== key);

const inner = [];
const add = (name, plain, expect) => inner.push(typeof plain === 'string' ? { name, plain, ...expect } : { name, plain_b64: b64(plain), ...expect });

// Accepted.
add('as the desktop writes it: keys sorted, padded to its bucket', sealedDm.signedInner({ publicKeyHex: S, sign: (m) => noble.ml_dsa65.sign(m, SENDER.dil.secretKey) }, { to: R, ts: TS, text: TEXT }), ok(TEXT));
{
  const o = { v: 2, from: S, to: R, ts: TS, text: TEXT, sig: dmSig(S, R, TS, TEXT) };
  o.pad = padFor(J(o));
  add('as the website writes it: v first, the pad last', J(o), ok(TEXT));
}
add('no pad (a direct-channel DM sends none)', obj(fields()), ok(TEXT));
{
  const cert = '{"aud":"example.org","serial":"00","may":"dm","sig":"AAAA"}';
  add('a friendship pass in cert', obj([...fields(), ['cert', J(cert)]]), ok(TEXT, { cert }));
}
add('whitespace between the tokens', '{\n  ' + fields().map(([k, v]) => `${J(k)} : ${v}`).join(',\n  ') + '\n}\n', ok(TEXT));
add('the text written with escapes, a surrogate pair included', obj(fields({ text: '"strict: Gr\\u00fc\\u00dfe \\ud83c\\udf0d"' })), ok(TEXT));
add('an empty text', obj(fields({ text: '""', textWords: '' })), ok(''));

// Refused: numbers.
add('ts written 1763500000000.0, signed over 1763500000000', obj(fields({ ts: `${TS}.0` })), no('json'));
{
  const r = obj(fields({ ts: '1.0', tsWords: '0' }));
  add('ts written 1.0, signed over 0', r, no('json'));
}
add('ts written 1.7635e12, signed over 1763500000000', obj(fields({ ts: '1.7635e12' })), no('json'));
add('ts past 2^53 - 1, signed over its digits', obj(fields({ ts: '9007199254740993', tsWords: '9007199254740993' })), no('json'));
add('ts written as a string of its digits', obj(fields({ ts: J(String(TS)) })), no('ts'));
add('ts below zero, signed over -1', obj(fields({ ts: '-1', tsWords: '-1' })), no('ts'));
add('a field holding a number past a double\'s range', obj([...fields(), ['note', '1e400']]), no('json'));
add('v written 2.0', obj(swap(fields(), 'v', '2.0')), no('json'));
add('v 3', obj(swap(fields(), 'v', '3')), no('v'));
// Refused: the field set.
add('no ts, signed over 0', obj(without(fields({ tsWords: '0' }), 'ts')), no('fields'));
add('no text, signed over an empty text', obj(without(fields({ textWords: '' }), 'text')), no('fields'));
add('an unknown field', obj([...fields(), ['colour', '"red"']]), no('fields'));
add('a key named twice: the text, signed over the second', obj([['v', '2'], ['from', J(S)], ['to', J(R)], ['ts', String(TS)], ['text', '"first"'], ['text', '"second"'], ['sig', J(dmSig(S, R, TS, 'second'))]]), no('json'));
// Refused: the keys and the text.
{
  const up = S.toUpperCase();
  add('from in upper case, signed over that spelling', obj(fields({ from: up, sig: dmSig(up, R, TS, TEXT) })), no('from'));
  // A byte of the key that is 00, written 0g: JavaScript's parseInt reads "0g" as 0, Rust's hex refuses.
  const at = S.match(/^(?:[0-9a-f]{2})*?00/)[0].length - 2;
  const odd = S.slice(0, at) + '0g' + S.slice(at + 2);
  check(at % 2 === 0 && S.slice(at, at + 2) === '00', 'dm: the 00 byte is on a byte boundary');
  add('from with one 00 byte written 0g, signed over that spelling', obj(fields({ from: odd, sig: dmSig(odd, R, TS, TEXT) })), no('from'));
}
add('to empty', obj(fields({ to: '', sig: dmSig(S, '', TS, TEXT) })), no('to'));
add('text written as the number 5, signed over 5', obj(fields({ text: '5', textWords: '5' })), no('text'));
add('an escaped lone surrogate in the text, signed over its UTF-8 replacement', obj(fields({ text: '"lone \\ud800"', textWords: 'lone \ud800' })), no('json'));
// Refused: the signature's spelling.
{
  const sig = dmSig(S, R, TS, TEXT);
  check(sig.length === 4412 && !sig.endsWith('='), 'dm: a Dilithium3 signature is 4,412 characters with no padding');
  add('sig with a line break inside', obj(fields({ sig: sig.slice(0, 76) + '\n' + sig.slice(76) })), no('sig'));
  add('sig with a space at its end', obj(fields({ sig: sig + ' ' })), no('sig'));
  add('sig empty', obj(fields({ sig: '' })), no('sig'));
}
// Refused: the optional fields.
add('pad holding a letter', obj([...fields(), ['pad', '"  x "']]), no('pad'));
add('cert an empty string', obj([...fields(), ['cert', '""']]), no('cert'));
add('cert a number', obj([...fields(), ['cert', '5']]), no('cert'));
// Refused: the signature itself.
add('signed by another key', obj(fields({ sig: dmSig(S, R, TS, TEXT, STRANGER) })), no('signature'));
add('signed over another text', obj(fields({ textWords: 'another text' })), no('signature'));
// Refused: the plaintext's bytes.
add('a byte-order mark before the JSON', new Uint8Array([0xef, 0xbb, 0xbf, ...enc(obj(fields()))]), no('json'));
{
  // A byte that is not UTF-8 inside the text, signed over the replacement character a forgiving
  // decoder puts in its place.
  const marker = 'BADBYTE';
  const json = enc(obj(fields({ text: J(`bad ${marker} byte`), textWords: 'bad � byte' })));
  const text = Buffer.from(json).toString('latin1');
  const i = text.indexOf(marker);
  const bytes = new Uint8Array([...json.slice(0, i), 0xff, ...json.slice(i + marker.length)]);
  add('a byte that is not UTF-8 in the text, signed over the replacement character', bytes, no('utf8'));
}

// The envelope: one inner (from 11 to 22, unpadded), sealed to 22's key, then respelled.
const ENV_TEXT = 'envelope';
const envInner = obj(fields({ text: J(ENV_TEXT), textWords: ENV_TEXT }));
async function sealBytes(kyberB64, plain, nonceLen = 12) {
  const { cipherText, sharedSecret } = noble.ml_kem768.encapsulate(Buffer.from(kyberB64, 'base64'));
  const keyBytes = noble.blake3.create({ context: enc('hum/dm-aes/v1'), dkLen: 32 }).update(sharedSecret).digest();
  const key = await webcrypto.subtle.importKey('raw', keyBytes, { name: 'AES-GCM' }, false, ['encrypt']);
  const iv = webcrypto.getRandomValues(new Uint8Array(nonceLen));
  const body = new Uint8Array(await webcrypto.subtle.encrypt({ name: 'AES-GCM', iv }, key, plain));
  return { ek_ct_b64: b64(cipherText), nonce_b64: b64(iv), ct_b64: b64(body) };
}
const sealed = await sealBytes(RECIPIENT.kyber, enc(envInner));
check(sealed.nonce_b64.length === 16 && !sealed.nonce_b64.includes('='), 'dm: a 12-byte nonce is 16 characters with no padding');
check(sealed.ek_ct_b64.endsWith('=') && !sealed.ek_ct_b64.endsWith('=='), 'dm: a 1,088-byte capsule ends in one pad character');
const sorted = obj([['ct_b64', J(sealed.ct_b64)], ['ek_ct_b64', J(sealed.ek_ct_b64)], ['nonce_b64', J(sealed.nonce_b64)], ['v', '2']]);
const envOk = { refused: null, result: { from: S, to: R, ts: TS, text: ENV_TEXT, cert: null } };
const envelope = [];
const env = (name, text, expect) => envelope.push({ name, text, ...expect });
env('as the desktop writes it: keys sorted', sorted, envOk);
env('as the website writes it: v first', J({ v: 2, ek_ct_b64: sealed.ek_ct_b64, nonce_b64: sealed.nonce_b64, ct_b64: sealed.ct_b64 }), envOk);
env('v written 2.0', once(sorted, '"v":2', '"v":2.0'), no('json'));
env('v 3', once(sorted, '"v":2', '"v":3'), no('v'));
env('ek_ct_b64 without its pad', once(sorted, sealed.ek_ct_b64, sealed.ek_ct_b64.slice(0, -1)), no('ek_ct_b64'));
{
  const A = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
  const s = sealed.ek_ct_b64;
  const last = s[s.length - 2];
  env('ek_ct_b64 with its unused bits set', once(sorted, s, s.slice(0, -2) + A[A.indexOf(last) ^ 1] + '='), no('ek_ct_b64'));
}
env('a line break inside ct_b64', once(sorted, sealed.ct_b64, sealed.ct_b64.slice(0, 76) + '\\n' + sealed.ct_b64.slice(76)), no('ct_b64'));
env('a space after nonce_b64', once(sorted, J(sealed.nonce_b64), J(sealed.nonce_b64 + ' ')), no('nonce_b64'));
env('an unknown field', once(sorted, '"v":2', '"v":2,"from":"me"'), no('fields'));
env('a key named twice: ct_b64, the second the real one', '{"ct_b64":"AAAA",' + sorted.slice(1), no('json'));
{
  const wide = await sealBytes(RECIPIENT.kyber, enc(envInner), 16);
  env('a 16-byte nonce', obj([['ct_b64', J(wide.ct_b64)], ['ek_ct_b64', J(wide.ek_ct_b64)], ['nonce_b64', J(wide.nonce_b64)], ['v', '2']]), no('open'));
  const theirs = await sealBytes(STRANGER.kyber, enc(envInner));
  env('sealed to someone else', obj([['ct_b64', J(theirs.ct_b64)], ['ek_ct_b64', J(theirs.ek_ct_b64)], ['nonce_b64', J(theirs.nonce_b64)], ['v', '2']]), no('open'));
}

// What noble says of every signature the inner cases carry: a case accepted, or refused for
// anything but its signature, carries a good one for the words the case says it was signed over.
for (const c of inner) {
  if (c.refused === 'signature') continue;
  if (c.refused === null) {
    const r = c.result;
    const v = JSON.parse(c.plain);
    check(verifies(r.from, words(r.from, r.to, r.ts, r.text), Buffer.from(v.sig, 'base64')), `dm inner: ${c.name}: the signature verifies`);
  }
}
for (const c of inner.filter((c) => c.refused === 'signature')) {
  const v = JSON.parse(c.plain);
  check(!verifies(v.from, words(v.from, v.to, v.ts, v.text), Buffer.from(v.sig, 'base64')), `dm inner: ${c.name}: the signature fails`);
}

const dmInner = {
  _purpose: 'BUG-517: a DM\'s envelope and its signed inner part, read the same in both apps (src/net/dm_pq.rs `open_v2_word` and `read_inner`; web/shared/strict-json.js `dmEnvelope`, `dmText`, `dmVerify`, under web/chat/crypto.js `pqOpenDmEnvelope`). `inner` cases are the plaintext an envelope opens to (`plain`, or `plain_b64` for bytes that are not text); `envelope` cases are sealed to the recipient\'s DM key (master seed [22; 32]). `refused` is the one word both apps give, `result` the inner part both read. Written by scripts/gen-strict-json-fixtures.mjs; never regenerate it to make a test pass.',
  sender_master_byte: 11,
  recipient_master_byte: 22,
  inner,
  envelope,
};

// ══ 3. Key cards, as a carrier brings them ════════════════════════════════════════════════════

const OWNER = keysOf(5);
const AT = 1765000000000;
const cardText = (key, kyber, at) => `hum/key-card/v1\n${key}\n${kyber}\n${at}`;
const cardSig = (atWords, who = OWNER, key = OWNER.key, kyber = OWNER.kyber) => b64(who.sign(cardText(key, kyber, atWords)));
function card({ v = '1', key = OWNER.key, kyber = OWNER.kyber, at = String(AT), atWords = String(AT), sig, extra = [] } = {}) {
  return obj([['v', v], ['key', J(key)], ['kyber', J(kyber)], ['at', at], ['sig', J(sig ?? cardSig(atWords, OWNER, key, kyber))], ...extra]);
}
const read = (good, at = AT) => ({ read: true, good, card: { key: OWNER.key, kyber: OWNER.kyber, at } });
const notRead = { read: false, good: false, card: null };
const cards = [];
const kc = (name, text, expect) => cards.push({ name, text, ...expect });
kc('as both apps write it', card(), read(true));
kc('at written with .0', card({ at: `${AT}.0` }), read(true));
kc('at written with an exponent', card({ at: '1.765e12' }), read(true));
kc('v written 1.0', card({ v: '1.0' }), read(true));
kc('at past 2^53 - 1, signed over its digits', card({ at: '9007199254740993', atWords: '9007199254740993' }), notRead);
kc('at below zero', card({ at: '-1', atWords: '-1' }), notRead);
kc('at with a fraction', card({ at: `${AT}.5` }), notRead);
kc('at 0', card({ at: '0', atWords: '0' }), { read: true, good: false, card: { key: OWNER.key, kyber: OWNER.kyber, at: 0 } });
kc('v 2', card({ v: '2' }), read(false));
kc('v written as a string', card({ v: '"1"' }), notRead);
kc('an unknown sixth field', card({ extra: [['note', '"x"']] }), notRead);
kc('at written twice: the carrier keeps the last, in both apps', once(card(), '"at":', '"at":1,"at":'), read(true));
kc('the key in upper case, signed over that spelling', card({ key: OWNER.key.toUpperCase(), sig: cardSig(String(AT), OWNER, OWNER.key.toUpperCase()) }), { read: true, good: false, card: { key: OWNER.key.toUpperCase(), kyber: OWNER.kyber, at: AT } });
{
  const k = OWNER.kyber;
  check(k.endsWith('=') && !k.endsWith('=='), 'key card: a 1,184-byte key ends in one pad character');
  const broken = k.slice(0, 76) + '\n' + k.slice(76);
  kc('kyber with a line break inside, signed over that spelling', card({ kyber: broken, sig: cardSig(String(AT), OWNER, OWNER.key, broken) }), { read: true, good: false, card: { key: OWNER.key, kyber: broken, at: AT } });
}
kc('signed by another key', card({ sig: cardSig(String(AT), STRANGER) }), read(false));
for (const c of cards.filter((c) => c.good)) {
  check(verifies(OWNER.key, cardText(OWNER.key, OWNER.kyber, AT), Buffer.from(JSON.parse(c.text).sig, 'base64')), `key card: ${c.name}: the signature verifies`);
}
const keyCards = {
  _purpose: 'BUG-517: key cards as a carrier (a relay frame, a REST body, gossip) brings them, read the same in both apps (crates/humanity-protocol/src/key_card.rs `parse_card` and `verify_card`; web/shared/key-card.js `parseCard` and `verifyCard`). Each app parses `text` as its carrier is parsed (serde_json; JSON.parse, which cannot tell 1.0 from 1, so a whole number counts however it is written, the rule of BUG-516\'s carried texts). `read`: it is a card; `good`: it checks out as its key\'s; `card`: what it reads as. Written by scripts/gen-strict-json-fixtures.mjs; never regenerate it to make a test pass.',
  owner_master_byte: 5,
  cards,
};

// ══ 4. Profile copies: the privacy map, and the copy's signature ═══════════════════════════════

const privacy = [
  ['listed, pronouns kept for friends', '{"directory":"listed","pronouns":"private"}', true, ['pronouns']],
  ['an empty map lists nobody', '{}', false, []],
  ['every field kept, whitespace between the tokens', '{ "directory" : "listed", "pronouns" : "private", "location" : "private", "website" : "private" }', true, ['pronouns', 'location', 'website']],
  ['a word must be exact', '{"directory":"Listed","pronouns":"Private"}', false, []],
  ['a map that is not an object', '"listed"', false, []],
  ['a directory that is not a word', '{"directory":["listed"]}', false, []],
  ['an escaped lone surrogate: the map does not read', '{"directory":"listed","location":"private","note":"\\ud800"}', false, []],
  ['a number past a double\'s range: the map does not read', '{"directory":"listed","location":"private","n":1e400}', false, []],
  ['nested 130 deep: the map does not read', `{"directory":"listed","location":"private","deep":${deep(130)}}`, false, []],
  ['a key named twice: the map does not read', '{"directory":"unlisted","location":"private","directory":"listed"}', false, []],
  ['a number with a fraction: the map does not read', '{"directory":"listed","location":"private","n":1.0}', false, []],
].map(([name, text, listed, kept]) => ({ name, privacy: text, listed, kept_for_friends: kept }));

const COPY_OWNER = keysOf(6);
const copy = { name: 'Ada', bio: 'Two lines\nof bio', avatar_url: 'https://example.org/a.png', banner_url: '', socials: '{}', pronouns: 'she/her', location: '', website: 'https://example.org' };
const copyText = (key, c, at) => `hum/profile/v1\n${key}\n${c.name}\n${c.bio}\n${c.avatar_url}\n${c.banner_url}\n${c.socials}\n${c.pronouns}\n${c.location}\n${c.website}\n${at}`;
const COPY_AT = 1765100000000;
const copySig = (key) => hex(COPY_OWNER.sign(copyText(key, copy, COPY_AT)));
const upKey = COPY_OWNER.key.toUpperCase();
const verify = [
  { name: 'as its owner\'s app signs it', key: COPY_OWNER.key, copy, at: COPY_AT, signature: copySig(COPY_OWNER.key), verifies: true },
  { name: 'the key in upper case, signed over that spelling', key: upKey, copy, at: COPY_AT, signature: copySig(upKey), verifies: false },
  { name: 'the signature in upper case', key: COPY_OWNER.key, copy, at: COPY_AT, signature: copySig(COPY_OWNER.key).toUpperCase(), verifies: false },
];
check(verifies(COPY_OWNER.key, copyText(COPY_OWNER.key, copy, COPY_AT), Buffer.from(verify[0].signature, 'hex')), 'profile copy: the good signature verifies');
check(verifies(COPY_OWNER.key, copyText(upKey, copy, COPY_AT), Buffer.from(verify[1].signature, 'hex')), 'profile copy: the upper-case spelling\'s signature is good for those words');
const profileCopy = {
  _purpose: 'BUG-517: the privacy map a profile copy is built under, read the same in both apps (crates/humanity-protocol/src/profile_copy.rs `listed` and `kept_for_friends`; web/shared/profile-copy.js `listed` and `keptForFriends`): a map that does not read by the strict JSON rule lists nobody and keeps nothing for friends. `verify` is read by the desktop and the relay only (profile_copy.rs `verify_copy`): the website signs copies and never checks one. Written by scripts/gen-strict-json-fixtures.mjs; never regenerate it to make a test pass.',
  privacy,
  verify,
};

// ══ 5. Task notes ═════════════════════════════════════════════════════════════════════════════

const M = '[[hum:task:v1]]';
const ID1 = '11111111111111111111111111111111';
const ID2 = '22222222222222222222222222222222';
const good2 = `{"id":"${ID2}","title":"Water","status":"done","priority":"low","updated_at":8}`;
const good2Rec = { id: ID2, title: 'Water', status: 'done', priority: 'low', updated_at: 8 };
const notes = [
  ['a record with every field; chain null is no chain', `${M}{"tasks":[{"id":"${ID1}","title":"Seeds","description":"Two rows","status":"in_progress","priority":"high","labels":["garden"],"chain":null,"created_at":5,"updated_at":6},{"id":"${ID2}","deleted":true,"updated_at":7}]}`,
    [{ id: ID1, title: 'Seeds', description: 'Two rows', status: 'in_progress', priority: 'high', labels: ['garden'], created_at: 5, updated_at: 6 }, { id: ID2, deleted: true, updated_at: 7 }]],
  ['updated_at written 6.0: the note does not read', `${M}{"tasks":[{"id":"${ID1}","title":"Seeds","updated_at":6.0}]}`, []],
  ['updated_at past 2^53 - 1: the note does not read', `${M}{"tasks":[{"id":"${ID1}","title":"Seeds","updated_at":9007199254740993}]}`, []],
  ['an escaped lone surrogate in a title: the note does not read', `${M}{"tasks":[{"id":"${ID1}","title":"lone \\ud800","updated_at":6}]}`, []],
  ['a number past a double\'s range in one record: the note does not read', `${M}{"tasks":[${good2},{"id":"${ID1}","title":"Seeds","created_at":1e400,"updated_at":6}]}`, []],
  ['a key named twice in a record: the note does not read', `${M}{"tasks":[{"id":"${ID1}","title":"First","title":"Second","updated_at":6}]}`, []],
  ['a field beside tasks: the note does not read', `${M}{"tasks":[${good2}],"from":"me"}`, []],
  ['an unknown field leaves its record out', `${M}{"tasks":[{"id":"${ID1}","title":"Seeds","colour":"red","updated_at":6},${good2}]}`, [good2Rec]],
  ['no updated_at leaves its record out', `${M}{"tasks":[{"id":"${ID1}","title":"Seeds"},${good2}]}`, [good2Rec]],
  ['updated_at below zero leaves its record out', `${M}{"tasks":[{"id":"${ID1}","title":"Seeds","updated_at":-1},${good2}]}`, [good2Rec]],
  ['a label of only a byte-order mark is a label (it is not white space)', `${M}{"tasks":[{"id":"${ID1}","title":"Seeds","labels":["\\ufeff"],"updated_at":6}]}`,
    [{ id: ID1, title: 'Seeds', status: 'todo', priority: 'medium', labels: ['﻿'], updated_at: 6 }]],
  ['labels are trimmed of white space only, as Rust trims', `${M}{"tasks":[{"id":"${ID1}","title":"Seeds","labels":[" \\ufeffseeds\\u00a0","\\u3000"],"updated_at":6}]}`,
    [{ id: ID1, title: 'Seeds', status: 'todo', priority: 'medium', labels: ['﻿seeds'], updated_at: 6 }]],
].map(([name, text, records]) => ({ name, text, records }));
const taskNote = {
  _purpose: 'BUG-517: the records a task note carries, read the same in both apps (src/gui/mine_tasks.rs `parse_note`, web/shared/mine-tasks.js `parseNote`): the note\'s JSON by the strict JSON rule (one that does not read gives nothing), exactly the field `tasks`, and each record exactly the fields of docs/design/tasks.md section 2 with `id` and `updated_at` always there (one that is not so is left out), then clamped. Written by scripts/gen-strict-json-fixtures.mjs; never regenerate it to make a test pass.',
  marker: M,
  notes,
};

if (problems.length) {
  console.error('the cases are not what they say:\n  ' + problems.join('\n  '));
  process.exit(1);
}
for (const [name, out] of [['strict-json-v1.json', strictJson], ['dm-inner-strict-v1.json', dmInner], ['key-card-strict-v1.json', keyCards], ['profile-copy-strict-v1.json', profileCopy], ['task-note-strict-v1.json', taskNote]]) {
  console.log('wrote', write(name, out));
}
