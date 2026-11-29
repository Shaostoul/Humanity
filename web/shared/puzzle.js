// ── puzzle.js ─────────────────────────────────────────────────────────────
// The sign-in puzzle, the website's half (2026-11-27, docs/design/flood-defense.md).
//
// WHAT IT IS. When a server is under heavy load it may answer a newcomer's
// sign-in with a puzzle beside the usual challenge: find, for each of `parts`
// small pieces, a number whose BLAKE3 hash starts with `bits` zero bits. Your
// device spends a moment on it; a flood of thousands of sign-ins spends
// thousands of moments, which is the point. Checking an answer costs the
// server one hash per piece (about a microsecond in all), so it checks the
// puzzle BEFORE the expensive Dilithium3 signature. People the server knows
// (verified, moderators, admins, the owner, long-standing accounts) are not
// asked under load, unless their address used up its sign-in allowance or a
// failed signature from it put it under watch (then everyone there is asked).
//
// THE EXACT RULE, the same as crates/humanity-protocol/src/puzzle.rs (the
// relay checks with that file; scripts/tests/puzzle-web.test.js holds the two
// to the same answers):
//   input  = seed (32 bytes, the sign-in challenge's nonce)
//          || nonce (4 bytes, little-endian)
//          || part index (1 byte)
//          || "hum/puzzle/v1" (13 bytes)              = 50 bytes, one block
//   hash   = BLAKE3(input)
//   good   when the first 8 bytes of the hash, read as one big-endian number,
//          have at least `bits` leading zero bits.
// The answer is one nonce per part, in order.
//
// WHY THIS SHAPE. The input fits one BLAKE3 block, so a try is one call to
// the compression function with no allocation (blake3.js `compress`). Several
// small parts instead of one big one make the time predictable: one part's
// time varies wildly (sometimes 5x the average), eight parts' total rarely
// passes twice the average, so "About N seconds" stays true.
// The algorithm comparison: docs/reference/research/2026-11-27-proof-of-work/.
//
// A classic script in the browser (HosPuzzle lands on window; it needs
// /shared/blake3.js first, and runs the work in /shared/puzzle-worker.js so
// the page never freezes), a CommonJS module under Node (the tests).
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  // Read when first used, so the order of the two script tags does not matter.
  let b3 = typeof module === 'object' && module && module.exports ? require('./blake3.js') : null;
  const B3 = () => b3 || (b3 = root.HosBlake3);

  const DOMAIN = 'hum/puzzle/v1';
  const INPUT_LEN = 50;
  // CHUNK_START | CHUNK_END | ROOT: a one-block, one-chunk input is its own root.
  const FLAGS = 1 | 2 | 8;
  /**
   * The cap: the most bits a part may need and the most parts, the twins of
   * crates/humanity-protocol/src/puzzle.rs CAP_BITS and CAP_PARTS (the relay
   * clamps every setting to them; puzzle-web.test.js holds these equal). A
   * puzzle past them is refused here, so a hostile server cannot keep a device
   * busy forever.
   */
  const CAP_BITS = 16;
  const CAP_PARTS = 8;
  /** Tries per part before giving up: 64 times a part's average (puzzle.rs GIVE_UP_FACTOR). */
  const GIVE_UP_FACTOR = 64;

  /** Bytes of a hex string (the challenge's nonce), or null when it is not 64 hex characters. */
  function seedBytes(hex) {
    if (typeof hex !== 'string' || !/^[0-9a-fA-F]{64}$/.test(hex)) return null;
    const out = new Uint8Array(32);
    for (let i = 0; i < 32; i++) out[i] = parseInt(hex.substr(i * 2, 2), 16);
    return out;
  }

  /** The 16-word message block for one part, with the nonce word (8) left at 0. */
  function block(seed, index) {
    const bytes = new Uint8Array(64);
    bytes.set(seed, 0);
    bytes[36] = index & 0xff;
    for (let i = 0; i < DOMAIN.length; i++) bytes[37 + i] = DOMAIN.charCodeAt(i);
    const m = new Uint32Array(16);
    for (let i = 0; i < 16; i++) {
      const o = i * 4;
      m[i] = bytes[o] | (bytes[o + 1] << 8) | (bytes[o + 2] << 16) | (bytes[o + 3] << 24);
    }
    return m;
  }

  /** Leading zero bits of the hash's first 8 bytes read big-endian (out: its first 8 words). */
  function leadingZeroBits(out) {
    const w0 = out[0], w1 = out[1];
    const hi = (((w0 & 0xff) << 24) | (((w0 >>> 8) & 0xff) << 16) | (((w0 >>> 16) & 0xff) << 8) | (w0 >>> 24)) >>> 0;
    if (hi !== 0) return Math.clz32(hi);
    const lo = (((w1 & 0xff) << 24) | (((w1 >>> 8) & 0xff) << 16) | (((w1 >>> 16) & 0xff) << 8) | (w1 >>> 24)) >>> 0;
    return 32 + Math.clz32(lo);
  }

  /** Whether `nonce` answers part `index` of the puzzle with `seed` at `bits`. */
  function partGood(seed, index, bits, nonce) {
    const m = block(seed, index);
    m[8] = nonce >>> 0;
    const out = new Uint32Array(8);
    B3().compress(B3().IV, 0, m, 0, INPUT_LEN, FLAGS, out, 0);
    return leadingZeroBits(out) >= bits;
  }

  /**
   * Look for part `index`'s answer from `from`, trying at most `tries` numbers.
   * Returns { nonce } when found, or { next } (where to carry on) when not yet.
   */
  function searchPart(seed, index, bits, from, tries) {
    const m = block(seed, index);
    const out = new Uint32Array(8);
    const iv = B3().IV, compress = B3().compress;
    let n = from >>> 0;
    for (let i = 0; i < tries; i++, n = (n + 1) >>> 0) {
      m[8] = n;
      compress(iv, 0, m, 0, INPUT_LEN, FLAGS, out, 0);
      // Fast path: a hash whose first byte is not zero cannot have 8 or more zero bits.
      if (bits >= 8 && (out[0] & 0xff) !== 0) continue;
      if (leadingZeroBits(out) >= bits) return { nonce: n };
    }
    return { next: n };
  }

  /** Whether a puzzle's numbers are ones this code will work on. */
  function sane(p) {
    return p && seedBytes(p.seed) && Number.isInteger(p.bits) && p.bits >= 1 && p.bits <= CAP_BITS
      && Number.isInteger(p.parts) && p.parts >= 1 && p.parts <= CAP_PARTS;
  }

  /**
   * Solve the whole puzzle here, synchronously (the worker calls this; a test may too).
   * `onProgress(doneParts, triesSoFar)` is called after each part. Returns the nonces;
   * throws when a part has no answer within GIVE_UP_FACTOR times its average (it always ends).
   * `limit` overrides that per-part limit (tests).
   */
  function solve(p, onProgress, limit) {
    if (!sane(p)) throw new Error('not a puzzle this app can solve');
    const seed = seedBytes(p.seed);
    const perPart = limit || GIVE_UP_FACTOR * Math.pow(2, p.bits);
    const nonces = [];
    let tries = 0;
    for (let index = 0; index < p.parts; index++) {
      let from = 0;
      for (;;) {
        if (from >= perPart) throw new Error('no answer found');
        const r = searchPart(seed, index, p.bits, from, Math.min(1 << 16, perPart - from));
        if (r.nonce !== undefined) {
          tries += r.nonce - from + 1;
          nonces.push(r.nonce);
          break;
        }
        tries += r.next - from;
        from = r.next;
      }
      if (onProgress) onProgress(index + 1, tries);
    }
    return nonces;
  }

  /** Check an answer (the relay's rule, for the tests). */
  function check(p, nonces) {
    if (!sane(p) || !Array.isArray(nonces) || nonces.length !== p.parts) return false;
    const seed = seedBytes(p.seed);
    return nonces.every((n, i) => Number.isInteger(n) && n >= 0 && n <= 0xffffffff && partGood(seed, i, p.bits, n));
  }

  /** Tries the puzzle needs on average: parts x 2^bits. */
  function expectedTries(p) {
    return p.parts * Math.pow(2, p.bits);
  }

  /**
   * Solve `p` off the page's own thread, in /shared/puzzle-worker.js. Returns
   * { promise, cancel }: the promise gives the nonces, or rejects with
   * Error('cancelled') after cancel(). `onProgress(fraction)` reports 0..1.
   * Where workers are not available (a very old browser), it solves on the page
   * in slices with a pause between them, so the page still answers clicks.
   */
  function solveInBackground(p, onProgress) {
    let cancelled = false;
    let worker = null;
    let rejectIt = null;
    const promise = new Promise((resolve, reject) => {
      rejectIt = reject;
      if (!sane(p)) { reject(new Error('not a puzzle this app can solve')); return; }
      if (typeof Worker === 'function') {
        try {
          worker = new Worker('/shared/puzzle-worker.js');
        } catch (e) {
          worker = null;
        }
      }
      if (worker) {
        worker.onmessage = (ev) => {
          const d = ev.data || {};
          if (d.progress !== undefined && onProgress) onProgress(d.progress);
          if (d.nonces) { resolve(d.nonces); worker.terminate(); }
          if (d.error) { reject(new Error(d.error)); worker.terminate(); }
        };
        worker.onerror = () => { reject(new Error('the puzzle could not run')); worker.terminate(); };
        worker.postMessage({ seed: p.seed, bits: p.bits, parts: p.parts });
        return;
      }
      // No worker: slices of 50,000 tries with a pause between them.
      const seed = seedBytes(p.seed);
      const perPart = GIVE_UP_FACTOR * Math.pow(2, p.bits);
      const nonces = [];
      let index = 0, from = 0;
      const step = () => {
        if (cancelled) return;
        if (from >= perPart) { reject(new Error('no answer found')); return; }
        const r = searchPart(seed, index, p.bits, from, 50000);
        if (r.nonce !== undefined) {
          nonces.push(r.nonce);
          index += 1;
          from = 0;
          if (onProgress) onProgress(index / p.parts);
          if (index === p.parts) { resolve(nonces); return; }
        } else {
          from = r.next;
        }
        setTimeout(step, 0);
      };
      setTimeout(step, 0);
    });
    const cancel = () => {
      if (cancelled) return;
      cancelled = true;
      if (worker) worker.terminate();
      if (rejectIt) rejectIt(new Error('cancelled'));
    };
    return { promise, cancel };
  }

  /**
   * The plain notice a page shows while it solves: what is happening, why, about how
   * long, and a Cancel button (docs/design/flood-defense.md, "What a person sees").
   * Words by key (data/i18n/en.json, `puzzle.*`). Returns { setProgress, close }.
   * `seconds` is the app's own estimate for this device.
   */
  function showNotice(seconds, onCancel) {
    // No page to show it on (a test under Node): a notice that does nothing.
    if (typeof document === 'undefined') return { setProgress: () => {}, close: () => {} };
    const t = (k, v) => (root.i18n && root.i18n.t ? root.i18n.t(k, v) : k);
    // Its look (theme tokens) in a stylesheet of its own, added the first time it is needed.
    if (!document.querySelector('link[data-hos-puzzle]')) {
      const link = document.createElement('link');
      link.rel = 'stylesheet';
      link.href = '/shared/puzzle.css?v=1';
      link.setAttribute('data-hos-puzzle', '');
      document.head.appendChild(link);
    }
    const box = document.createElement('div');
    box.className = 'hos-puzzle-notice';
    box.setAttribute('role', 'status');
    box.setAttribute('aria-live', 'polite');
    const words = document.createElement('div');
    words.className = 'hos-puzzle-words';
    words.textContent = t('puzzle.working', { n: Math.max(1, Math.round(seconds)) });
    const why = document.createElement('div');
    why.className = 'hos-puzzle-why';
    why.textContent = t('puzzle.why');
    const bar = document.createElement('progress');
    bar.max = 1;
    bar.value = 0;
    bar.className = 'hos-puzzle-bar';
    const cancel = document.createElement('button');
    cancel.type = 'button';
    cancel.className = 'btn btn-secondary hos-puzzle-cancel';
    cancel.textContent = t('puzzle.cancel');
    // Its plain-language hint, as every control has (shell.js shows it).
    if (root.i18n && root.i18n.hint) root.i18n.hint(cancel, 'puzzle.cancel_hint');
    else cancel.title = t('puzzle.cancel_hint');
    cancel.addEventListener('click', () => { close(); if (onCancel) onCancel(); });
    box.append(words, why, bar, cancel);
    document.body.appendChild(box);
    function close() { if (box.parentNode) box.parentNode.removeChild(box); }
    return { setProgress: (f) => { bar.value = Math.max(0, Math.min(1, f)); }, close };
  }

  /**
   * The website's own measure of this device: tries a second, from a short timed run
   * (about 40 ms), kept for the page's life. Used for "About N seconds".
   */
  let measuredRate = 0;
  function triesPerSecond() {
    if (measuredRate > 0) return measuredRate;
    const seed = new Uint8Array(32);
    const start = Date.now();
    let tries = 0;
    while (Date.now() - start < 40) {
      searchPart(seed, 0, 64, tries, 4000);
      tries += 4000;
    }
    measuredRate = tries / Math.max(1, Date.now() - start) * 1000;
    return measuredRate;
  }

  /**
   * The whole flow a page runs when a sign-in challenge carries a puzzle: the notice,
   * the background solve, the answer. Resolves with the nonces, or with null when the
   * person pressed Cancel.
   */
  function answer(p) {
    const seconds = expectedTries(p) / triesPerSecond();
    let notice = null;
    const job = solveInBackground(p, (f) => { if (notice) notice.setProgress(f); });
    notice = showNotice(seconds, () => job.cancel());
    return job.promise.then(
      (nonces) => { notice.close(); return nonces; },
      (e) => { notice.close(); if (e && e.message === 'cancelled') return null; throw e; }
    );
  }

  /**
   * For a sign-in challenge (`identify_challenge`): undefined when it asks for no puzzle,
   * otherwise the answer (after the notice), or null when the person pressed Cancel. Every
   * web page's sign-in calls this between signing and sending (app.js, relay-session.js,
   * tasks-app.js); the answer goes in the response's `puzzle`.
   */
  function forChallenge(msg) {
    const p = msg && msg.puzzle;
    if (!p || typeof p !== 'object') return Promise.resolve(undefined);
    return answer({ seed: msg.nonce, bits: p.bits, parts: p.parts });
  }

  const api = { DOMAIN, CAP_BITS, CAP_PARTS, GIVE_UP_FACTOR, seedBytes, solve, check, expectedTries, searchPart, sane, solveInBackground, showNotice, triesPerSecond, answer, forChallenge };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else root.HosPuzzle = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
