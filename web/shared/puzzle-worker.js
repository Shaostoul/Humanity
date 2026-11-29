// ── puzzle-worker.js ──────────────────────────────────────────────────────
// The sign-in puzzle's worker (2026-11-27, docs/design/flood-defense.md):
// puzzle.js `solveInBackground` starts it so the page never freezes while a
// device works on the server's puzzle. It takes { seed, bits, parts }, says
// { progress } after each part, then { nonces } (or { error }). Cancel is the
// page terminating it. Same-origin, so the site's Content-Security-Policy
// (script-src 'self') allows it as it stands.
// ──────────────────────────────────────────────────────────────────────────
/* global importScripts */
'use strict';

importScripts('/shared/blake3.js', '/shared/puzzle.js');

self.onmessage = function (ev) {
  const p = ev.data || {};
  try {
    const nonces = self.HosPuzzle.solve(p, function (done) {
      self.postMessage({ progress: done / p.parts });
    });
    self.postMessage({ nonces: nonces });
  } catch (e) {
    self.postMessage({ error: String((e && e.message) || e) });
  }
};
