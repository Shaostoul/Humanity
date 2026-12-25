/**
 * "My code": the link that lets someone add you (2026-11-30, docs/design/chat-layout.md, "Finding
 * and adding people").
 *
 * In a village people meet face to face and want to connect on the spot: one shows a QR code on
 * their phone, the other points their phone's camera at it. Most phones' own camera apps read a QR
 * code and open the link in it, so the code holds a LINK, not data only this app understands:
 *
 *   https://<the server>/add#<code>
 *
 * - `<the server>` is the server the person is on (the village's server): the page there shows who
 *   this is (web/pages/add.html), and the desktop app opens the person's card on that server.
 * - `<code>` is the person's did:hum identifier without its `did:hum:` prefix: base58 of the first
 *   16 bytes of BLAKE3 of their Dilithium3 public key (crates/humanity-protocol/src/did.rs), about
 *   22 characters. The whole key (1,952 bytes, 3,904 hex characters) does not fit in a QR code a
 *   cheap phone's camera can read; the server resolves the code to the key (`GET
 *   /api/v2/did/did:hum:<code>`, which answers for every member of that server).
 * - The code is in the part after `#`, which a browser never sends to any server, so the server's
 *   logs never record who is being added.
 *
 * The link grants nothing: whoever opens it can only SEND A CONTACT REQUEST (the existing request
 * flow, which carries only their name), and the person chooses Accept or Ignore. It shows only the
 * person's name and public key, which the server already shows its members; never their messages.
 *
 * The desktop app's twin is src/gui/pages/chat/people/add_link.rs. Both are held to the same
 * answers by scripts/tests/fixtures/add-link-v1.json (scripts/tests/add-link-web.test.js and the
 * Rust tests beside add_link.rs).
 *
 * window.HosAddLink in a page; module.exports under Node. `codeOfKey` needs BLAKE3: HosBlake3
 * (web/shared/blake3.js) in a page, passed in under Node.
 */
(function (root) {
  'use strict';

  /** The page's path. */
  const PATH = '/add';
  /** A code is 16 bytes, written in base58 (Bitcoin's alphabet, as the DID is). */
  const CODE_BYTES = 16;
  const B58 = '123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz';

  function base58(bytes) {
    let n = 0n;
    for (const x of bytes) n = (n << 8n) | BigInt(x);
    let out = '';
    while (n > 0n) { out = B58[Number(n % 58n)] + out; n /= 58n; }
    for (const x of bytes) { if (x !== 0) break; out = '1' + out; }
    return out;
  }

  /** The bytes `s` names in base58, or null when it holds a character outside the alphabet. */
  function unbase58(s) {
    let n = 0n;
    for (const ch of s) {
      const i = B58.indexOf(ch);
      if (i < 0) return null;
      n = n * 58n + BigInt(i);
    }
    const out = [];
    while (n > 0n) { out.unshift(Number(n & 255n)); n >>= 8n; }
    for (const ch of s) { if (ch !== '1') break; out.unshift(0); }
    return out;
  }

  /** Whether `code` is a well-formed code: base58 naming exactly 16 bytes. */
  function isCode(code) {
    const s = String(code == null ? '' : code);
    if (s.length < 16 || s.length > 30) return false;
    const bytes = unbase58(s);
    return !!bytes && bytes.length === CODE_BYTES;
  }

  /** The code of the public key `keyHex` (hex of the Dilithium3 key), or '' for no key.
   *  `blake3` is a function from bytes to the 32-byte BLAKE3 hash. */
  function codeOfKey(keyHex, blake3) {
    const h = String(keyHex == null ? '' : keyHex).trim();
    if (h.length < 32 || h.length % 2 !== 0 || !/^[0-9a-fA-F]+$/.test(h)) return '';
    const bytes = new Uint8Array(h.length / 2);
    for (let i = 0; i < bytes.length; i++) bytes[i] = parseInt(h.substr(i * 2, 2), 16);
    return codeOfBytes(bytes, blake3);
  }

  function codeOfBytes(bytes, blake3) {
    const hash = (blake3 || (root && root.HosBlake3 && root.HosBlake3.hash))(bytes);
    return base58(Array.from(hash.slice(0, CODE_BYTES)));
  }

  /** The id a server's list of members has `key` under (chat/chat-members.js): a key in hex by its bytes, so the code
   *  above, and a bot's name (`bot_...`), which is no key, by its letters. Rust's did.rs fingerprint_of_text. */
  function idOfKey(key, blake3) {
    const k = String(key == null ? '' : key);
    if (k.length === 0 || k.length % 2 !== 0 || !/^[0-9a-fA-F]+$/.test(k)) return codeOfBytes(new TextEncoder().encode(k), blake3);
    return codeOfBytes(Uint8Array.from(k.match(/../g), (h) => parseInt(h, 16)), blake3);
  }

  /** The did:hum identifier a code stands for. */
  function didOf(code) {
    return 'did:hum:' + String(code);
  }

  /** The link for the key `keyHex` on the server at `origin` ('https://united-humanity.us'). */
  function link(origin, keyHex, blake3) {
    const code = codeOfKey(keyHex, blake3);
    if (!code) return '';
    return String(origin == null ? '' : origin).replace(/\/+$/, '') + PATH + '#' + code;
  }

  /** What an add link names: `{origin, code}` for `https://<server>/add#<code>` (also `/add/` and
   *  `/add.html`), or null for any other address. `origin` is the scheme and host (and a port that
   *  is not the scheme's own), lower case. */
  function parse(url) {
    let u = null;
    try { u = new URL(String(url).trim()); } catch (e) { return null; }
    if (u.protocol !== 'https:' && u.protocol !== 'http:') return null;
    const path = u.pathname.replace(/\/+$/, '');
    if (path !== PATH && path !== PATH + '.html') return null;
    const code = u.hash.replace(/^#/, '');
    if (!isCode(code)) return null;
    return { origin: u.protocol + '//' + u.host.toLowerCase(), code };
  }

  /** The code a page's own hash names ('#<code>'), or '' when it names none. The website chat's
   *  `/chat#add=<code>` takes the same code after `add=`. */
  function codeOfHash(hash) {
    let h = String(hash == null ? '' : hash).replace(/^#/, '');
    if (h.indexOf('add=') === 0) h = h.slice(4);
    return isCode(h) ? h : '';
  }

  /** The current public key (lowercase hex) a did:hum resolution answer names
   *  (`{current_pubkey_b64}`, src/relay/api_v2_did.rs), or '' when it names none. */
  function keyOfResolution(answer) {
    const b64 = answer && typeof answer.current_pubkey_b64 === 'string' ? answer.current_pubkey_b64 : '';
    if (!b64) return '';
    let bin = '';
    try { bin = typeof atob === 'function' ? atob(b64) : Buffer.from(b64, 'base64').toString('binary'); } catch (e) { return ''; }
    let hex = '';
    for (let i = 0; i < bin.length; i++) hex += (bin.charCodeAt(i) < 16 ? '0' : '') + bin.charCodeAt(i).toString(16);
    return hex;
  }

  const api = { PATH, CODE_BYTES, isCode, codeOfKey, idOfKey, didOf, link, parse, codeOfHash, keyOfResolution };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else root.HosAddLink = api;
})(typeof window !== 'undefined' ? window : this);
