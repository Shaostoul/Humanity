/**
 * A person's whole key comes over a connection once, and after that a number stands for it (2026-12-26,
 * docs/design/flood-defense.md section 23). The desktop app's and the server's side, with the why:
 * crates/humanity-protocol/src/keys_once.rs; both are held to crates/humanity-protocol/tests/keys_once.json.
 *
 *   const keys = HosKeysOnce.connection();        // one for each connection, from its start
 *   ws.send(JSON.stringify({ type: 'identify', keys_once: true, ... }));
 *   ws.onmessage = (e) => { const text = keys.whole(e.data); if (text !== null) handle(JSON.parse(text)); };
 */
(function (root) {
  'use strict';

  const MARK = '\u0001';
  const MOST = 2000;

  function connection() {
    const keys = [];
    /** `text` as the server had it. null: it names a number that never came with a key, so nobody can say whose it is. */
    function whole(text) {
      if (typeof text !== 'string' || !text.includes(MARK)) return text;
      const parts = text.split(MARK);
      for (let i = 1; i < parts.length; i += 2) {
        const [, nth, key] = /^(\d+)(?:=([0-9a-f]+))?$/.exec(parts[i]) || [];
        const n = Number(nth);
        if (key !== undefined) {
          if (n !== keys.length || n >= MOST) return null;
          keys.push(key);
        }
        if (nth === undefined || keys[n] === undefined) return null;
        parts[i] = keys[n];
      }
      return parts.join('');
    }
    return { whole };
  }

  const api = { connection };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else root.HosKeysOnce = api;
})(typeof window !== 'undefined' ? window : this);
