// "My code", the link that lets someone add you (2026-11-30), run under Node:
//
//   node --test scripts/tests/add-link-web.test.js      (in `just rig-tests`)
//
// What it proves: web/shared/add-link.js gives every answer of the shared fixture
// (scripts/tests/fixtures/add-link-v1.json), the answers the desktop app's people/add_link.rs gives:
// a key's code (the did:hum identifier, computed here with the website's own BLAKE3), the link it
// makes, what a link names (and that every other address names nothing), what a page's hash names,
// and the round trip: a key's link parses back to the same server and the same code.
//
// Seen red 2026-11-30: with codeOfKey hashing the key's hex TEXT instead of its bytes, "the code of
// key 0" failed (actual "EKEaME2LkW85L1Cucp6ZJT", expected "2gbQypG7iyWWdpwEJyFu7e"); with parse
// accepting any path,
// "https://united-humanity.us/chat#2gb... names nothing (another page)" failed (actual an object).

const test = require('node:test');
const assert = require('node:assert');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const link = require(path.join(WEB, 'shared', 'add-link.js'));
const b3 = require(path.join(WEB, 'shared', 'blake3.js'));
const fixture = require(path.join(ROOT, 'scripts', 'tests', 'fixtures', 'add-link-v1.json'));

/** The fixture's key: byte i = (i * mul + add) % 256, as hex. */
function keyOf(k) {
  let s = '';
  for (let i = 0; i < k.len; i++) s += ((i * k.mul + k.add) % 256).toString(16).padStart(2, '0');
  return s;
}

test('a key\'s code is base58 of BLAKE3(key)[..16], as the fixture says', () => {
  fixture.keys.forEach((k, i) => {
    assert.strictEqual(link.codeOfKey(keyOf(k), b3.hash), k.code, `the code of key ${i}`);
    assert.strictEqual(link.isCode(k.code), true, `${k.code} is a code`);
    assert.strictEqual(link.didOf(k.code), 'did:hum:' + k.code);
  });
  assert.strictEqual(link.codeOfKey('', b3.hash), '', 'no key, no code');
  assert.strictEqual(link.codeOfKey('xyz', b3.hash), '', 'not hex, no code');
  assert.strictEqual(link.codeOfKey('abc', b3.hash), '', 'too short, no code');
});

test('what a link names, and what names nothing', () => {
  for (const c of fixture.links) {
    const got = link.parse(c.url);
    if (c.none) assert.strictEqual(got, null, `${c.url} names nothing (${c.none})`);
    else assert.deepStrictEqual(got, { origin: c.origin, code: c.code }, c.url);
  }
});

test('what a page\'s hash names', () => {
  for (const c of fixture.hashes) assert.strictEqual(link.codeOfHash(c.hash), c.code, JSON.stringify(c.hash));
});

test('the round trip: a key\'s link on a server parses back to that server and that code', () => {
  for (const origin of ['https://united-humanity.us', 'https://village.example/', 'http://127.0.0.1:3210']) {
    for (const k of fixture.keys) {
      const url = link.link(origin, keyOf(k), b3.hash);
      assert.strictEqual(url, origin.replace(/\/+$/, '') + '/add#' + k.code, 'the link\'s shape');
      assert.deepStrictEqual(link.parse(url), { origin: origin.replace(/\/+$/, ''), code: k.code }, url);
    }
  }
  assert.strictEqual(link.link('https://x.example', '', b3.hash), '', 'no key, no link');
});

test('a resolution answer\'s key is read back as hex', () => {
  const hex = keyOf(fixture.keys[2]);
  const b64 = Buffer.from(hex, 'hex').toString('base64');
  assert.strictEqual(link.keyOfResolution({ current_pubkey_b64: b64 }), hex);
  assert.strictEqual(link.keyOfResolution({}), '');
  assert.strictEqual(link.keyOfResolution(null), '');
});
