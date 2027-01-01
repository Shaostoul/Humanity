/**
 * key-store.js: where this browser keeps the account's key, and the only way to it (BUG-621,
 * 2026-12-22; docs/design/client_side_identity_keys.md, "In a browser").
 *
 * The key is the recovery phrase's 32 bytes, which every other key is derived from. At rest it is in
 * ONE of two forms, both in localStorage:
 *
 *   no passphrase set   humanity_key_backup    readable
 *   a passphrase set    humanity_key_wrapped   AES-256-GCM under PBKDF2 of the passphrase, and
 *                                              nothing readable beside it
 *
 * With a passphrase set, the key is opened once and stays open for the session: this page holds it,
 * and sessionStorage, which belongs to one tab, carries it to the tab's next page. Another tab of
 * this site gets it from an open one, so the passphrase is asked for once, not once a tab.
 *
 * IT LOCKS ITSELF:
 *  - when the site's tabs are closed. A browser can bring a closed tab back with its sessionStorage,
 *    so a carried key is refused unless a page of the tab had it in the last two minutes;
 *  - after the time chosen in Settings, Security (`auto-lock`, minutes, 0 for never) without a
 *    click, a touch, a key press or a turn of the wheel on any page of the site, and never during a
 *    call (`busy`).
 * Locking starts every open page over, so nothing derived from the key stays in memory.
 *
 * A readable copy wins over a sealed one. Both are there when the person makes or restores another
 * account beside a protected one, and in a browser whose passphrase was set before 2026-12-22, when
 * setting one left the readable copy behind. That passphrase was never asked for since, so it may be
 * forgotten: such a browser says "Not protected" and is never locked by itself.
 */
(function (root) {
  'use strict';

  const PLAIN = 'humanity_key_backup';
  const SEALED = 'humanity_key_wrapped';
  const OPEN = 'hos_key_open';
  const USED = 'hos_key_used';
  const SAVED = 'hos_backup_saved';
  const UNSEEN = 'humanity_phrase_unseen'; // '1' from a new account's making until its 24 words were shown
  const CARRY_MS = 2 * 60 * 1000; // a hidden tab's timers run once a minute, so less would lock it
  const BEAT_MS = 20 * 1000;
  const PEER_MS = 400;
  const ROUNDS = 600000;

  const say = (key, vars) => (root.i18n && root.i18n.t ? root.i18n.t(key, vars) : key);
  const hex = (bytes) => Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
  const unhex = (s) => Uint8Array.from(String(s).match(/../g) || [], (h) => parseInt(h, 16));
  const b64 = (bytes) => root.btoa(String.fromCharCode(...bytes));
  const unb64 = (s) => Uint8Array.from(root.atob(s), (c) => c.charCodeAt(0));

  /** The seed is kept inside the 48-byte Ed25519 PKCS8 it has always been kept in; the last 32 are the seed. */
  const PKCS8_HEAD = [0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20];
  const pkcs8 = (seed) => Uint8Array.from([...PKCS8_HEAD, ...seed]);
  const seedOf = (bytes) => (bytes.length === 48 ? bytes.slice(16) : null);

  // ── At rest ──────────────────────────────────────────────────────────────

  function readJson(storage, key) {
    try { return JSON.parse(root[storage].getItem(key)); } catch (e) { return null; }
  }

  function plainSeed() {
    const kept = readJson('localStorage', PLAIN);
    try { return kept && kept.privateKeyPkcs8 ? seedOf(unb64(kept.privateKeyPkcs8)) : null; } catch (e) { return null; }
  }

  /** Whether the key here can be read only with its passphrase. */
  function isProtected() { return !!readJson('localStorage', SEALED) && !plainSeed(); }

  /** Whether this browser holds an account's key at all, open or locked. */
  function has() { return !!plainSeed() || isProtected(); }

  /** Keep `seed` as this browser's key, readable: an account just made, restored or imported. */
  function store(seed) {
    const before = now();
    if (!before || hex(before) !== hex(seed)) {
      root.localStorage.removeItem(SAVED); // another account's backups
      phraseSeen(); // who brings an account here has its words; make() below says otherwise
    }
    root.localStorage.setItem(PLAIN, JSON.stringify({ privateKeyPkcs8: b64(pkcs8(seed)) }));
    forget();
  }

  /**
   * How this account can come back without this browser, as far as the browser has seen: 'file' (a
   * backup file was downloaded, or restored from) and 'phrase' (the person said the 24 words are
   * saved, or typed them in). Nothing else counts: not a password vault, which is kept in this same
   * browser, nor a reminder waved away (BUG-618).
   */
  function backups() {
    const kept = has() ? root.localStorage.getItem(SAVED) || '' : '';
    return ['file', 'phrase'].filter((way) => kept.split(' ').includes(way));
  }

  /** Notes one of those ways, for this account. */
  function backedUp(way) {
    root.localStorage.setItem(SAVED, [...new Set([...backups(), way])].join(' '));
    if (root.dispatchEvent && root.Event) root.dispatchEvent(new root.Event('hos-backed-up'));
  }

  /** The AES-256-GCM key a passphrase and a salt give: PBKDF2-SHA-256, 600,000 rounds. */
  async function passphraseKey(passphrase, salt) {
    const words = await root.crypto.subtle.importKey('raw', new TextEncoder().encode(passphrase), 'PBKDF2', false, ['deriveKey']);
    return root.crypto.subtle.deriveKey({ name: 'PBKDF2', salt, iterations: ROUNDS, hash: 'SHA-256' },
      words, { name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
  }

  async function seal(seed, passphrase) {
    const salt = root.crypto.getRandomValues(new Uint8Array(16));
    const iv = root.crypto.getRandomValues(new Uint8Array(12));
    const ct = await root.crypto.subtle.encrypt({ name: 'AES-GCM', iv }, await passphraseKey(passphrase, salt), pkcs8(seed));
    return { v: 1, salt: hex(salt), iv: hex(iv), ct: b64(new Uint8Array(ct)), wrappedAt: new Date().toISOString() };
  }

  /** The seed inside `box`; throws when the passphrase is wrong. */
  async function unseal(box, passphrase) {
    const key = await passphraseKey(passphrase, unhex(box.salt));
    let bytes;
    try {
      bytes = await root.crypto.subtle.decrypt({ name: 'AES-GCM', iv: unhex(box.iv) }, key, unb64(box.ct));
    } catch (e) { throw new Error(say('notes.wrong_passphrase')); }
    const seed = seedOf(new Uint8Array(bytes));
    if (!seed) throw new Error(say('chat.key_web.wrong_or_corrupted'));
    return seed;
  }

  /**
   * Set or change the passphrase. The sealed copy is written, read back and opened with the
   * passphrase before the readable copy goes, so a browser that did not keep it loses nothing.
   */
  async function protect(passphrase) {
    const seed = await load();
    if (!seed) throw new Error(say('chat.key_web.no_identity'));
    if (!passphrase || passphrase.length < 8) throw new Error(say('chat.key_web.passphrase_short'));
    const before = root.localStorage.getItem(SEALED);
    root.localStorage.setItem(SEALED, JSON.stringify(await seal(seed, passphrase)));
    const box = readJson('localStorage', SEALED);
    let back = null;
    try { back = await unseal(box, passphrase); } catch (e) { /* told just below */ }
    if (!back || hex(back) !== hex(seed)) {
      if (before === null) root.localStorage.removeItem(SEALED); else root.localStorage.setItem(SEALED, before);
      throw new Error(say('identity.protect.not_kept'));
    }
    root.localStorage.removeItem(PLAIN);
    // The second readable copy this site kept until 2026-12-22.
    if (root.indexedDB) root.indexedDB.deleteDatabase('humanity-keys');
    setOpen(seed, box.salt, true);
  }

  /** Take the passphrase off: the key is kept readable again. */
  async function unprotect() {
    const seed = await load();
    if (!seed) throw new Error(say('chat.key_web.no_identity'));
    store(seed);
    root.localStorage.removeItem(SEALED);
  }

  // ── Open for the session ─────────────────────────────────────────────────

  let open = null; // { seed, salt }: `salt` says which sealing it came from
  let beat = null;

  function setOpen(seed, salt, tell) {
    open = { seed, salt };
    try { root.localStorage.setItem(USED, String(Date.now())); } catch (e) { /* storage full: it locks sooner */ }
    carry();
    if (!beat && root.setInterval) beat = root.setInterval(tick, BEAT_MS);
    if (tell && channel) channel.postMessage({ seed, salt });
    if (closeAsk) closeAsk(seed);
  }

  function forget() {
    open = null;
    try { root.sessionStorage.removeItem(OPEN); } catch (e) { /* nothing was carried */ }
  }

  function carry() {
    if (!open) return;
    try { root.sessionStorage.setItem(OPEN, JSON.stringify({ seed: b64(open.seed), salt: open.salt, at: Date.now() })); } catch (e) { /* asked again on the next page */ }
  }

  /** The key this tab's last page carried here, if it is this sealing's and was carried just now. */
  function takeCarried() {
    const c = readJson('sessionStorage', OPEN);
    if (!c) return;
    const box = isProtected() && readJson('localStorage', SEALED);
    // A page the browser itself put to sleep to save memory is still the same visit.
    const slept = !!(root.document && root.document.wasDiscarded);
    if (!box || box.salt !== c.salt || idleTooLong() || !(slept || Date.now() - c.at <= CARRY_MS)) { forget(); return; }
    setOpen(unb64(c.seed), c.salt, false);
  }

  /** The key, if it can be read now without asking anyone; null when locked or when there is none. */
  function now() {
    const plain = plainSeed();
    if (plain) return plain;
    const box = readJson('localStorage', SEALED);
    return open && box && box.salt === open.salt ? open.seed : null;
  }

  let loading = null;
  /** The key, asking for its passphrase if it is locked. Null when there is none, or not now. */
  function load() {
    const have = now();
    if (have || !isProtected()) return Promise.resolve(have);
    if (!loading) loading = (async () => (await fromOtherTab()) || ask())().finally(() => { loading = null; });
    return loading;
  }

  // ── The other tabs ───────────────────────────────────────────────────────

  const channel = typeof root.BroadcastChannel === 'function' ? new root.BroadcastChannel('hos-key') : null;
  if (channel) {
    if (channel.unref) channel.unref(); // Node's, in the tests
    channel.onmessage = (e) => {
      const m = e.data || {};
      if (m.lock) lock(true);
      else if (m.ask && open && open.salt === m.ask && now()) channel.postMessage({ seed: open.seed, salt: open.salt });
      else if (m.seed && !now() && isProtected() && readJson('localStorage', SEALED).salt === m.salt) setOpen(m.seed, m.salt, false);
    };
  }

  /** Asks the site's other tabs for the open key; null when none answers at once. */
  async function fromOtherTab() {
    if (!channel) return null;
    channel.postMessage({ ask: readJson('localStorage', SEALED).salt });
    for (let waited = 0; waited < PEER_MS && !now(); waited += 50) await new Promise((r) => root.setTimeout(r, 50));
    return now();
  }

  // ── Locking ──────────────────────────────────────────────────────────────

  function idleTooLong() {
    const chosen = (readJson('localStorage', 'humanity_settings') || {})['auto-lock'];
    const minutes = Number(chosen !== undefined ? chosen : 30); // 30: /shared/defaults.js, which not every page loads
    if (!(minutes > 0)) return false;
    let last = 0;
    try { last = Number(root.localStorage.getItem(USED)) || 0; } catch (e) { /* counts as never used */ }
    return Date.now() - last > minutes * 60 * 1000;
  }

  let notedAt = 0;
  function noteUse() {
    if (!open) return;
    // A computer that woke from sleep hears the first click before the next beat.
    if (idleTooLong()) { lock(); return; }
    if (Date.now() - notedAt < 15000) return;
    notedAt = Date.now();
    try { root.localStorage.setItem(USED, String(notedAt)); } catch (e) { /* storage full: it locks sooner */ }
  }

  function tick() {
    if (!open) return;
    if (api.busy()) noteUse();
    if (idleTooLong()) lock(); else carry();
  }

  /** Lock the key in every tab, and start their pages over. `told`: another tab said so. */
  function lock(told) {
    const had = open;
    forget();
    if (!told && channel) channel.postMessage({ lock: true });
    if (had && root.location && root.location.reload) root.location.reload();
  }

  // ── Asking for the passphrase ────────────────────────────────────────────

  let closeAsk = null; // closes the window that is asking, with the key or null
  let gestureAt = 0;
  let declinedAt = 0;

  function el(tag, cls, words, hint) {
    const e = root.document.createElement(tag);
    e.className = cls;
    if (words) e.textContent = say(words);
    if (hint && root.i18n && root.i18n.hint) root.i18n.hint(e, hint);
    return e;
  }

  /**
   * The window that asks. "Not now" leaves the key locked, and only something the person does on the
   * page afterwards brings the window back, never the page by itself.
   */
  async function ask() {
    if (!root.document || !root.document.createElement) return null;
    if (declinedAt && !(gestureAt > declinedAt && Date.now() - gestureAt < 5000)) return null;
    if (!root.document.body) await new Promise((r) => root.document.addEventListener('DOMContentLoaded', r, { once: true }));
    style();
    return new Promise((resolve) => {
      const shade = el('div', 'hos-key-shade');
      const form = el('form', 'hos-key-window');
      form.setAttribute('role', 'dialog');
      form.setAttribute('aria-modal', 'true');
      form.setAttribute('aria-labelledby', 'hos-key-title');
      const title = el('h2', 'hos-key-title', 'identity.unlock.title');
      title.id = 'hos-key-title';
      const field = el('input', 'hos-key-field');
      field.type = 'password';
      field.id = 'hos-key-passphrase';
      field.autocomplete = 'current-password';
      const label = el('label', 'hos-key-label', 'identity.restore.passphrase');
      label.htmlFor = field.id;
      const wrong = el('p', 'hos-key-wrong');
      wrong.setAttribute('role', 'alert');
      const row = el('div', 'hos-key-row');
      const later = el('button', 'hos-key-button', 'calls.mic_not_now', 'identity.unlock.not_now_hint');
      later.type = 'button';
      const go = el('button', 'hos-key-button hos-key-go', 'passphrase.unlock', 'identity.unlock.unlock_hint');
      go.type = 'submit';
      if (api.offerNew) {
        const fresh = el('button', 'hos-key-new', 'identity.unlock.new_account', 'identity.unlock.new_account_hint');
        fresh.type = 'button';
        fresh.addEventListener('click', async () => {
          if (await root.holdConfirm(say('identity.unlock.new_account_cost'), { seconds: 5, confirmLabel: say('identity.unlock.new_account') })) done(make());
        });
        row.append(fresh);
      }
      row.append(later, go);
      form.append(title, el('p', 'hos-key-words', 'identity.unlock.body'), label, field, wrong, row);
      shade.append(form);
      const done = (seed) => {
        if (!closeAsk) return;
        closeAsk = null;
        if (!seed) declinedAt = Date.now();
        shade.remove();
        resolve(seed);
      };
      closeAsk = done;
      later.addEventListener('click', () => done(null));
      form.addEventListener('keydown', (e) => { if (e.key === 'Escape') done(null); });
      form.addEventListener('submit', async (e) => {
        e.preventDefault();
        go.disabled = true;
        wrong.textContent = '';
        const box = readJson('localStorage', SEALED);
        try {
          setOpen(await unseal(box, field.value), box.salt, true); // closes this window
        } catch (err) {
          wrong.textContent = err.message;
          go.disabled = false;
          field.select();
        }
      });
      root.document.body.append(shade);
      field.focus();
    });
  }

  function style() {
    if (root.document.getElementById('hos-key-style')) return;
    const s = root.document.createElement('style');
    s.id = 'hos-key-style';
    s.textContent = [
      '.hos-key-shade{position:fixed;inset:0;z-index:var(--z-popup-controls);display:flex;align-items:center;justify-content:center;padding:var(--space-xl);box-sizing:border-box;background:rgba(0,0,0,.8)}',
      '.hos-key-window{width:100%;max-width:440px;box-sizing:border-box;background:var(--bg-secondary);color:var(--text);border:var(--line);border-radius:var(--radius-lg);padding:var(--space-2xl)}',
      '.hos-key-title{margin:0 0 var(--space-md);font-size:1.05rem;color:var(--accent)}',
      '.hos-key-words{margin:0 0 var(--space-xl);font-size:.85rem;line-height:1.55;color:var(--text-muted)}',
      '.hos-key-label{display:block;margin-bottom:var(--space-sm);font-size:.8rem}',
      '.hos-key-field{width:100%;box-sizing:border-box;padding:var(--space-md) var(--space-lg);font-size:1rem;color:var(--text);background:var(--bg-input);border:var(--line);border-radius:var(--radius)}',
      '.hos-key-wrong{min-height:1.2em;margin:var(--space-sm) 0;font-size:.8rem;color:var(--danger)}',
      '.hos-key-row{display:flex;flex-wrap:wrap;gap:var(--space-md);justify-content:flex-end;align-items:center}',
      '.hos-key-button{padding:var(--space-md) var(--space-xl);font-size:.85rem;color:var(--text);background:none;border:var(--line);border-radius:var(--radius);cursor:pointer}',
      '.hos-key-go{font-weight:700;color:var(--bg,#000);background:var(--accent);border-color:var(--accent)}',
      '.hos-key-go:disabled{opacity:var(--off-solid);cursor:wait}',
      '.hos-key-new{margin-right:auto;padding:0;font-size:.78rem;color:var(--text-muted);background:none;border:none;text-decoration:underline;cursor:pointer}',
    ].join('');
    root.document.head.append(s);
  }

  /**
   * Has the person not yet been shown this account's 24 words? Kept in the browser, not on the page,
   * until the guide that shows them ends (chat-onboarding.js). Until 2027-01-01 it was told once, to
   * the first connect: who had picked a name somebody else has, reloaded, or opened Settings before
   * the chat was never shown the words, and lost the account with the browser.
   */
  let unseenHere = false; // a browser that keeps nothing still shows them on this page
  function phraseUnseen() {
    try { return unseenHere || root.localStorage.getItem(UNSEEN) === '1'; } catch (e) { return unseenHere; }
  }
  function phraseSeen() {
    unseenHere = false;
    try { root.localStorage.removeItem(UNSEEN); } catch (e) { /* nothing is kept here */ }
  }

  /** A new account's key, kept in this browser. `phraseUnseen` says so until its words were shown. */
  function make() {
    const seed = root.crypto.getRandomValues(new Uint8Array(32));
    try { store(seed); } catch (e) { console.warn('key-store: this browser did not keep the new key', e); }
    unseenHere = true;
    try { root.localStorage.setItem(UNSEEN, '1'); } catch (e) { /* this page remembers it */ }
    return seed;
  }

  const api = {
    has, isProtected, now, load, store, make, backups, backedUp, protect, unprotect, lock: () => lock(false), passphraseKey, pkcs8,
    phraseUnseen, phraseSeen,
    /** Chat sets this: its window also offers a new account instead. */
    offerNew: false,
    /** Chat replaces this: true during a call, which locking would end. */
    busy: () => false,
  };
  root.HosKey = api;

  takeCarried();
  if (root.addEventListener) {
    root.addEventListener('pagehide', carry);
    for (const kind of ['pointerdown', 'keydown']) root.addEventListener(kind, () => { gestureAt = Date.now(); noteUse(); }, { capture: true, passive: true });
    root.addEventListener('wheel', noteUse, { capture: true, passive: true });
  }
})(typeof window !== 'undefined' ? window : globalThis);
