// Strict JSON, the website's half (BUG-517, 2026-12-13): web/shared/strict-json.js `parse`, held to
// the shared fixture scripts/tests/fixtures/strict-json-v1.json, which the desktop's
// crates/humanity-protocol/src/strict_json.rs is held to by strict_json_tests.rs.
//
// Run: node --test scripts/tests/strict-json-web.test.js   (in `just rig-tests`)
//
// Pure node, nothing booted. HOS_WEB_DIR points the test at another copy of web/.

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");

const REPO = path.join(__dirname, "..", "..");
const WEB = process.env.HOS_WEB_DIR || path.join(REPO, "web");
const SJ = require(path.join(WEB, "shared", "strict-json.js"));
const FX = JSON.parse(fs.readFileSync(path.join(REPO, "scripts", "tests", "fixtures", "strict-json-v1.json"), "utf8"));
const RUST = fs.readFileSync(path.join(REPO, "crates", "humanity-protocol", "src", "strict_json.rs"), "utf8");

test("every accepted text reads as exactly its value, every refused one is refused", () => {
  assert.ok(FX.accepted.length >= 10 && FX.refused.length >= 30, "the fixture lost cases");
  for (const c of FX.accepted) {
    let got;
    assert.doesNotThrow(() => { got = SJ.parse(c.text); }, c.name);
    assert.equal(JSON.stringify(got), JSON.stringify(c.value), c.name);
  }
  for (const c of FX.refused) {
    assert.throws(() => SJ.parse(c.text), SJ.StrictJsonError, c.name);
  }
});

test("a key named __proto__ is an own key, never the prototype", () => {
  const v = SJ.parse('{"__proto__":{"polluted":true}}');
  assert.ok(Object.prototype.hasOwnProperty.call(v, "__proto__"));
  assert.equal(Object.getPrototypeOf(v), Object.prototype);
  assert.equal(v.polluted, undefined);
  assert.deepEqual(Object.keys(v), ["__proto__"]);
});

test("a raw lone surrogate is refused too (JavaScript text can hold one; Rust text cannot)", () => {
  assert.throws(() => SJ.parse('"\ud800"'), SJ.StrictJsonError);
  assert.throws(() => SJ.parse('"\udc00x"'), SJ.StrictJsonError);
  assert.equal(SJ.parse('"🌍"'), "🌍");
});

test("the limits are the desktop's: nesting and the largest whole number", () => {
  const nesting = RUST.match(/pub const MAX_NESTING: usize = (\d+);/);
  assert.ok(nesting, "strict_json.rs defines MAX_NESTING");
  assert.equal(SJ.MAX_NESTING, Number(nesting[1]));
  assert.match(RUST, /pub const MAX_SAFE_INTEGER: u64 = \(1 << 53\) - 1;/);
  assert.equal(SJ.MAX_SAFE_INTEGER, 2 ** 53 - 1);
});

test("base64 and hex in their one spelling, as the desktop's canonical_b64 and is_lower_hex", () => {
  assert.deepEqual(Array.from(SJ.canonicalB64("AAEC")), [0, 1, 2]);
  assert.deepEqual(Array.from(SJ.canonicalB64("AAE=")), [0, 1]);
  assert.deepEqual(Array.from(SJ.canonicalB64("")), []);
  for (const t of ["AAE", "AAF=", " AAEC", "AAEC ", "AA\nEC", "AAE==", "AA-_", "AAE=AAEC", 5, null]) {
    assert.equal(SJ.canonicalB64(t), null, JSON.stringify(t));
  }
  assert.ok(SJ.isLowerHex("00ff"));
  for (const t of ["", "0", "00FF", "0g", " 00", "00 ", 7]) assert.ok(!SJ.isLowerHex(t), JSON.stringify(t));
  assert.equal(SJ.wholeNumber(1765000000000), 1765000000000);
  for (const v of [2 ** 53, -1, 1.5, "1", null, NaN, Infinity]) assert.equal(SJ.wholeNumber(v), null, String(v));
});
