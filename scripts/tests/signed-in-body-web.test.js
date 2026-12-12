// A SIGNED REQUEST CARRIES ITS SIGNATURE IN THE BODY, NEVER THE ADDRESS (BUG-518, 2026-12-11).
//
// A Dilithium3 public key (3,904 hex characters) plus a signature (about 6,600) make an address of
// about 10 KB. nginx's default `large_client_header_buffers` (4 8k) refuses that with 414 before the
// relay ever sees the request, so on the live site the website's vault restore, system-profile
// download and order cancel could not work. The relay side is held by tests/signed_query_lint.rs
// (no handler reads its signed fields from `Query<...>`); this is the website side: no page puts
// `sig=` or `signature=` in an address, by string or through URLSearchParams.
//
// HOW A PAGE COMPLIES: send the signed fields as JSON in the body of a POST, PUT or DELETE, as
// `vault_syncToCloud` (web/pages/settings-app.js) and `cancelOrder` (web/pages/market-trades.js) do.
//
// RED EVIDENCE (2026-12-11): run against web/ before the fix, it failed at "no page puts a signature
// in an address", naming web/pages/settings-app.js (the vault restore's
// `/api/vault/sync?key=...&sig=...`), web/chat/chat-profile.js (URLSearchParams with `sig`) and
// web/pages/market-trades.js (`'&sig=' + ...`).
//
// Run alone: node --test scripts/tests/signed-in-body-web.test.js (HOS_WEB_DIR=<a copy of web/>
// checks another tree).

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');

// A signature named in a query string, written out (`?sig=`, `&signature=`) or handed to
// URLSearchParams as an object holding `sig`.
const IN_ADDRESS = [
  /[?&](sig|signature)=/,
  /URLSearchParams\(\s*\{[^}]*\b(sig|signature)\b/,
];

function offences(text) {
  return IN_ADDRESS.filter((re) => re.test(text)).map((re) => String(re));
}

function pageFiles(dir, out = []) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      if (entry.name === 'node_modules' || entry.name === 'vendor') continue;
      pageFiles(full, out);
    } else if (/\.(js|html)$/.test(entry.name)) {
      out.push(full);
    }
  }
  return out;
}

test('the scanner sees each way a signature lands in an address', () => {
  assert.ok(offences("fetch('/api/x?key=' + k + '&sig=' + s)").length, 'a written-out &sig=');
  assert.ok(offences('const url = `/api/x?sig=${s}`;').length, 'a template ?sig=');
  assert.ok(offences("'&signature=' + encodeURIComponent(s)").length, 'a written-out &signature=');
  assert.ok(offences('new URLSearchParams({\n  key: k,\n  timestamp: String(t),\n  sig,\n})').length, 'URLSearchParams holding sig');
  assert.equal(offences("body: JSON.stringify({ key, timestamp, sig })").length, 0, 'a body is fine');
  assert.equal(offences("fetch('/api/trade/history?key=' + k + '&limit=20')").length, 0, 'an unsigned key alone is not a signature');
});

test('no page puts a signature in an address', () => {
  const found = [];
  for (const file of pageFiles(WEB)) {
    const text = fs.readFileSync(file, 'utf8');
    if (offences(text).length) found.push(path.relative(WEB, file).replace(/\\/g, '/'));
  }
  assert.deepStrictEqual(found, [], 'no page puts a signature in an address (BUG-518): send it in the JSON body');
});
