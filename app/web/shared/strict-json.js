// ── strict-json.js ────────────────────────────────────────────────────────
// Strict JSON and a DM's signed parts (BUG-517, 2026-12-13): the one way both
// apps read a signed JSON text they hold whole, so the same bytes give the same
// answer here, on the desktop and on a relay. The desktop's twins are
// crates/humanity-protocol/src/strict_json.rs (`parse`) and src/net/dm_pq.rs
// (`open_v2_word`, `read_inner`); the shared fixtures
// scripts/tests/fixtures/strict-json-v1.json and dm-inner-strict-v1.json hold
// both to the same answers, reasons included.
//
// WHY. A signature covers words built from a JSON text's fields, so two readers
// that take the text differently check a signature over different words, or one
// takes what the other refuses. JSON.parse keeps the last of two repeated keys,
// reads 1.0 as 1, takes an escaped lone surrogate and nests as deep as its
// stack; serde_json refuses the surrogate and a number past a double's range,
// and the desktop read a DM's `ts` written 1.0 as 0, so its signature checked
// here and not there.
//
// THE RULE (both apps): a JSON text as RFC 8259 writes it, and in it
//   - no object names the same key twice, at any depth;
//   - every number is a whole number written as one (0, 17, -3: no fraction,
//     no exponent, not -0) from -(2^53 - 1) to 2^53 - 1;
//   - every string is Unicode (a surrogate that is not half of a pair, escaped
//     or not, is refused);
//   - at most MAX_NESTING arrays and objects sit inside one another.
// Objects come back with ordinary prototypes and every key as an own property
// (a key named __proto__ never becomes the prototype).
//
// A classic script in the browser (window.HosStrictJson) and a CommonJS module
// under Node (the tests). Loads nothing.
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  /** The largest whole number every app holds exactly (2^53 - 1). */
  const MAX_SAFE_INTEGER = Number.MAX_SAFE_INTEGER;
  /** The most arrays and objects a strict text may nest (strict_json.rs MAX_NESTING). */
  const MAX_NESTING = 16;

  class StrictJsonError extends Error {}
  const fail = (why) => { throw new StrictJsonError(why); };

  const NUMBER = /-?(?:0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?/y;
  const ESCAPES = { '"': '"', '\\': '\\', '/': '/', b: '\b', f: '\f', n: '\n', r: '\r', t: '\t' };
  const isHigh = (c) => c >= 0xd800 && c <= 0xdbff;
  const isLow = (c) => c >= 0xdc00 && c <= 0xdfff;

  /** `text` read by the rule above; throws (a StrictJsonError) for anything else. */
  function parse(text) {
    if (typeof text !== 'string') fail('not text');
    let i = 0;
    const n = text.length;
    const ws = () => {
      while (i < n) {
        const c = text.charCodeAt(i);
        if (c === 0x20 || c === 0x09 || c === 0x0a || c === 0x0d) i++;
        else break;
      }
    };
    const hex4 = () => {
      const h = text.slice(i, i + 4);
      if (!/^[0-9a-fA-F]{4}$/.test(h)) fail('a bad \\u escape');
      i += 4;
      return parseInt(h, 16);
    };
    const string = () => {
      i++; // the opening quote
      let out = '';
      for (;;) {
        if (i >= n) fail('a string not closed');
        const c = text.charCodeAt(i);
        if (c === 0x22) { i++; return out; }
        if (c < 0x20) fail('a control character in a string');
        if (c === 0x5c) {
          const e = text[i + 1];
          i += 2;
          if (e === 'u') {
            const u = hex4();
            if (isLow(u)) fail('a lone surrogate');
            if (isHigh(u)) {
              if (text[i] !== '\\' || text[i + 1] !== 'u') fail('a lone surrogate');
              i += 2;
              const lo = hex4();
              if (!isLow(lo)) fail('a lone surrogate');
              out += String.fromCharCode(u, lo);
            } else {
              out += String.fromCharCode(u);
            }
          } else if (Object.prototype.hasOwnProperty.call(ESCAPES, e)) {
            out += ESCAPES[e];
          } else {
            fail('a bad escape');
          }
          continue;
        }
        if (isLow(c)) fail('a lone surrogate');
        if (isHigh(c)) {
          if (!isLow(text.charCodeAt(i + 1))) fail('a lone surrogate');
          out += text[i] + text[i + 1];
          i += 2;
          continue;
        }
        out += text[i];
        i++;
      }
    };
    const number = () => {
      NUMBER.lastIndex = i;
      const m = NUMBER.exec(text);
      if (!m) fail('not a number');
      if (m[1] !== undefined || m[2] !== undefined) fail('a number written with a fraction or an exponent');
      if (m[0] === '-0') fail('-0');
      const v = Number(m[0]);
      if (!Number.isSafeInteger(v)) fail('a number past 2^53 - 1');
      i += m[0].length;
      return v;
    };
    const literal = (word, v) => {
      if (text.startsWith(word, i)) { i += word.length; return v; }
      return fail('not JSON');
    };
    const value = (depth) => {
      ws();
      if (i >= n) fail('not JSON');
      const c = text[i];
      if (c === '{' || c === '[') {
        const level = depth + 1;
        if (level > MAX_NESTING) fail('nested too deep');
        i++;
        ws();
        if (c === '[') {
          const out = [];
          if (text[i] === ']') { i++; return out; }
          for (;;) {
            out.push(value(level));
            ws();
            if (text[i] === ',') { i++; continue; }
            if (text[i] === ']') { i++; return out; }
            fail('not JSON');
          }
        }
        const out = {};
        const seen = new Set();
        if (text[i] === '}') { i++; return out; }
        for (;;) {
          ws();
          if (text[i] !== '"') fail('not JSON');
          const key = string();
          if (seen.has(key)) fail('a key named twice');
          seen.add(key);
          ws();
          if (text[i] !== ':') fail('not JSON');
          i++;
          Object.defineProperty(out, key, { value: value(level), enumerable: true, writable: true, configurable: true });
          ws();
          if (text[i] === ',') { i++; continue; }
          if (text[i] === '}') { i++; return out; }
          fail('not JSON');
        }
      }
      if (c === '"') return string();
      if (c === 't') return literal('true', true);
      if (c === 'f') return literal('false', false);
      if (c === 'n') return literal('null', null);
      if (c === '-' || (c >= '0' && c <= '9')) return number();
      return fail('not JSON');
    };
    const v = value(0);
    ws();
    if (i !== n) fail('more after the JSON');
    return v;
  }

  /** `text` read by the rule, or null. */
  function tryParse(text) {
    try { return parse(text); } catch (e) { return null; }
  }

  const isObject = (v) => !!v && typeof v === 'object' && !Array.isArray(v);
  const own = (o, k) => Object.prototype.hasOwnProperty.call(o, k);

  /** Does the object `v` hold every field of `required` and none outside `required` and `optional`. */
  function exactFields(v, required, optional) {
    if (!isObject(v)) return false;
    return required.every((k) => own(v, k)) && Object.keys(v).every((k) => required.includes(k) || (optional || []).includes(k));
  }

  /** `v` as a whole number from 0 to 2^53 - 1 (what parse keeps), or null. */
  function uint(v) {
    return Number.isSafeInteger(v) && v >= 0 ? v : null;
  }

  /**
   * A number from a carrier this page parsed with JSON.parse (where 1.0 IS 1), as a whole number
   * from 0 to 2^53 - 1, or null (strict_json.rs `whole_number`, the rule BUG-516 took for an
   * organisation object's carried fields). Only for a value whose text the reader never held.
   */
  function wholeNumber(v) {
    return typeof v === 'number' && Number.isInteger(v) && v >= 0 && v <= MAX_SAFE_INTEGER ? v : null;
  }

  const b64enc = (bytes) => {
    let s = '';
    for (let k = 0; k < bytes.length; k++) s += String.fromCharCode(bytes[k]);
    return btoa(s);
  };

  /**
   * `text` as the bytes it is the standard base64 of, only when it is their one spelling (padded,
   * nothing but the alphabet, nothing in the unused bits: encoding the bytes again gives `text`);
   * null otherwise. strict_json.rs `canonical_b64`. atob alone takes spaces, a missing pad and
   * stray bits.
   */
  function canonicalB64(text) {
    if (typeof text !== 'string' || text.length % 4 !== 0 || !/^[A-Za-z0-9+/]*={0,2}$/.test(text)) return null;
    let bytes;
    try {
      bytes = Uint8Array.from(atob(text), (c) => c.charCodeAt(0));
    } catch (e) {
      return null;
    }
    return b64enc(bytes) === text ? bytes : null;
  }

  /** Is `text` bytes in lowercase hex: not empty, an even length, nothing but 0-9a-f (strict_json.rs `is_lower_hex`). */
  function isLowerHex(text) {
    return typeof text === 'string' && /^(?:[0-9a-f]{2})+$/.test(text);
  }

  function hexBytes(hex) {
    const out = new Uint8Array(hex.length / 2);
    for (let k = 0; k < out.length; k++) out[k] = parseInt(hex.substr(k * 2, 2), 16);
    return out;
  }

  // ── A DM's envelope and its signed inner part (src/net/dm_pq.rs) ──
  //
  // The envelope, as a dm_put carries it:  {"v":2,"ek_ct_b64":..,"nonce_b64":..,"ct_b64":..}
  // exactly these four fields, each base64 in its one spelling. Its lengths (a 1,088-byte ML-KEM-768
  // ciphertext, a 12-byte nonce) are the open's to check (pq.js pqDmOpen, dm_pq.rs open_bytes).
  //
  // The plaintext it seals is UTF-8, read fatally: an invalid byte refuses the DM, and a leading
  // byte-order mark is kept (so it is not JSON), as Rust's String::from_utf8 does.
  //
  // The inner part:  {"v":2,"from":..,"to":..,"ts":..,"text":..,"sig":..} with an optional "pad"
  // (spaces only: the size padding, outside the signature; a direct-channel DM has none) and an
  // optional "cert" (a non-empty string: the friendship pass a [[hum:friend-cert]] note carries,
  // self-authenticating, outside the signature). Nothing else. `from` and `to` are keys in
  // lowercase hex, `ts` a whole number of milliseconds, `sig` base64 in its one spelling of
  // Dilithium3 by `from` over  hum/dm/v2\n{from}\n{to}\n{ts}\n{text}  (DM_SIG_DOMAIN).
  //
  // A refusal is one word, the same in both apps, in this order: json, fields, v, from, to, ts,
  // text, sig, pad, cert, then signature (the check itself) and, for the plaintext, utf8.

  const DM_SIG_DOMAIN = 'hum/dm/v2';
  const ENVELOPE_FIELDS = ['v', 'ek_ct_b64', 'nonce_b64', 'ct_b64'];
  const INNER_FIELDS = ['v', 'from', 'to', 'ts', 'text', 'sig'];
  const INNER_OPTIONAL = ['pad', 'cert'];

  /** The words a DM's signature covers (sign or check their UTF-8 bytes). */
  function dmPreimage(from, to, ts, text) {
    return `${DM_SIG_DOMAIN}\n${from}\n${to}\n${ts}\n${text}`;
  }

  /** An envelope's text: {ok: true, ek, nonce, ct} (the base64 texts as they are) or {ok: false, reason}. */
  function dmEnvelope(text) {
    const v = tryParse(text);
    if (!isObject(v)) return { ok: false, reason: 'json' };
    if (!exactFields(v, ENVELOPE_FIELDS, [])) return { ok: false, reason: 'fields' };
    if (v.v !== 2) return { ok: false, reason: 'v' };
    for (const k of ['ek_ct_b64', 'nonce_b64', 'ct_b64']) {
      const b = canonicalB64(v[k]);
      if (!b || !b.length) return { ok: false, reason: k };
    }
    return { ok: true, ek: v.ek_ct_b64, nonce: v.nonce_b64, ct: v.ct_b64 };
  }

  /** The plaintext an envelope sealed, as text: UTF-8 read fatally, a byte-order mark kept. Null when it is not UTF-8. */
  function dmText(bytes) {
    try {
      return new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(bytes);
    } catch (e) {
      return null;
    }
  }

  /**
   * An inner part's text, its fields read (no signature checked): {ok: true, inner: {from, to, ts,
   * text, sig, cert}} or {ok: false, reason}. dm_pq.rs `read_inner` up to its signature check.
   */
  function dmInner(text) {
    const v = tryParse(text);
    if (!isObject(v)) return { ok: false, reason: 'json' };
    if (!exactFields(v, INNER_FIELDS, INNER_OPTIONAL)) return { ok: false, reason: 'fields' };
    if (v.v !== 2) return { ok: false, reason: 'v' };
    if (!isLowerHex(v.from)) return { ok: false, reason: 'from' };
    if (!isLowerHex(v.to)) return { ok: false, reason: 'to' };
    if (uint(v.ts) === null) return { ok: false, reason: 'ts' };
    if (typeof v.text !== 'string') return { ok: false, reason: 'text' };
    const sig = canonicalB64(v.sig);
    if (!sig || !sig.length) return { ok: false, reason: 'sig' };
    if (own(v, 'pad') && !(typeof v.pad === 'string' && /^ *$/.test(v.pad))) return { ok: false, reason: 'pad' };
    if (own(v, 'cert') && !(typeof v.cert === 'string' && v.cert.length > 0)) return { ok: false, reason: 'cert' };
    return { ok: true, inner: { from: v.from, to: v.to, ts: v.ts, text: v.text, sig: v.sig, cert: own(v, 'cert') ? v.cert : null } };
  }

  /**
   * An inner part read and its signature checked: {ok: true, inner} or {ok: false, reason}.
   * `verify(publicKeyBytes, messageBytes, signatureBytes)` is the Dilithium3 check (pq.js
   * pqVerifyMessage, or noble in the tests). dm_pq.rs `read_inner` (`parse_verify_inner` wraps it).
   */
  async function dmVerify(text, verify) {
    const r = dmInner(text);
    if (!r.ok) return r;
    const i = r.inner;
    let ok = false;
    try {
      ok = (await verify(hexBytes(i.from), new TextEncoder().encode(dmPreimage(i.from, i.to, i.ts, i.text)), canonicalB64(i.sig))) === true;
    } catch (e) {
      ok = false;
    }
    return ok ? r : { ok: false, reason: 'signature' };
  }

  const api = {
    MAX_SAFE_INTEGER, MAX_NESTING, StrictJsonError, parse, tryParse, exactFields, uint, wholeNumber, canonicalB64, isLowerHex, hexBytes,
    DM_SIG_DOMAIN, dmPreimage, dmEnvelope, dmText, dmInner, dmVerify,
  };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  if (root) root.HosStrictJson = api;
})(typeof window !== 'undefined' ? window : (typeof globalThis !== 'undefined' ? globalThis : null));
