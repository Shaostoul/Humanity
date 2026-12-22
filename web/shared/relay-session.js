// ── relay-session.js ──────────────────────────────────────────────────────
// A standalone page's own signed-in connection to this server (2026-10-11,
// docs/design/files-showcase.md "Increment 2, exact").
//
// Why a page needs its own connection: the relay hands out a session's upload
// token (what `POST /api/upload?token=` and the members-only Media file route
// `GET /api/files/file/{id}?token=` take) only on a socket it has signed in, in
// that socket's first `peer_list`; and the server's settings (Media's
// visibility, budget and each person's share) come over the socket too
// (`server_settings_request` answered with `server_settings_state`). A page
// cannot borrow Chat's socket: it lives in another tab. So the page signs in
// itself, the way the Tasks page does (tasks-app.js):
//   1. it sends `identify` with the person's Dilithium3 public key;
//   2. the relay answers `identify_challenge {nonce}`;
//   3. the page signs "hum/identify/v2\n{audience}\n{nonce}\n{public_key}" and answers
//      `identify_response {sig_b64}` (src/relay/relay.rs, Inc3b);
//   4. `peer_list` arrives once the relay accepted the proof: the person's own
//      entry carries the upload token, the role and the upload limit.
// Until then nothing else is sent, and no key is ever made up: with no
// identity in this browser the session stays "no_identity" and opens nothing.
//
// The identity is the one Chat keeps in this browser (getPqIdentity in
// /shared/pq-relay-auth.js, derived by /chat/pq.js). Signed REST requests go
// through getPqSignedAuth in the same file.
//
// A classic script in the browser (its names land on window), a CommonJS module
// under Node, where scripts/tests/files-web.test.js drives it with a stand-in
// socket.
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  // Whose role definition a role reads as: the owner's is the Admin row (BUG-332's sweep).
  const ROLES = typeof module === 'object' && module && module.exports ? require('./roles.js') : root.HosRoles;

  const IDENTIFY_DOMAIN = 'hum/identify/v2';

  /** A word by its key: the page's own i18n, or the English table where there is none (the tests). */
  function say(key, vars) {
    if (root.i18n && typeof root.i18n.t === 'function') return root.i18n.t(key, vars);
    let cur = root.HOS_I18N_EN;
    if (!cur && typeof module === 'object' && module && module.exports) cur = require('../../data/i18n/en.json');
    for (const part of key.split('.')) cur = cur && typeof cur === 'object' ? cur[part] : undefined;
    if (typeof cur !== 'string') return key;
    return cur.replace(/\{\{(\w+)\}\}/g, (m, name) => (vars && vars[name] !== undefined ? String(vars[name]) : m));
  }

  // The relay's flood defense says this only to the owner's own door at its cap (src/relay/flood.rs
  // TOO_MANY_OPENING; since 2026-11-28 no socket is refused for its address: a busy address's oldest
  // socket is closed without a word instead). Either way the close handler backs off and tries again.
  const THROTTLE_PREFIX = 'Too many connections are opening';
  const RETRY_FIRST_MS = 5000;
  const RETRY_MAX_MS = 60000;

  /**
   * The exact words the relay verifies (2026-11-21): hum/identify/v2, the audience (the address this
   * page opened its socket at: location.host, lowercase), the relay's nonce, the key. The twin of
   * pq.js pqIdentifyPreimage and the Rust identify_preimage (scripts/tests/fixtures/signed-request-v2.json).
   */
  function identifyPreimage(audience, nonce, publicKeyHex) {
    return IDENTIFY_DOMAIN + '\n' + audience + '\n' + nonce + '\n' + publicKeyHex;
  }

  /** Whether `nonce` has a relay's challenge shape (64 lowercase hex): nothing else is signed. */
  function isIdentifyNonce(nonce) {
    return typeof nonce === 'string' && /^[0-9a-f]{64}$/.test(nonce);
  }

  /** Standard base64 (what the relay's B64.decode expects), one byte at a time. */
  function bytesToB64(bytes) {
    let s = '';
    for (let i = 0; i < bytes.length; i++) s += String.fromCharCode(bytes[i]);
    return btoa(s);
  }

  /**
   * The session. `opts`:
   *   getIdentity()  -> Promise<{dilithiumPublicHex, dilithiumSecret}|null>
   *   signBytes(secret, bytes) -> Promise<Uint8Array|null>   (window.pqSignMessage)
   *   WebSocket, location {protocol, host}, storage (localStorage),
   *   setTimeout, clearTimeout
   * Its `state`: status ('idle', 'no_identity', 'connecting', 'bound',
   * 'refused', 'closed'), key, role, uploadToken, uploadLimitBytes, settings
   * (the last server_settings_state's settings, or null), roles (the last
   * role_list's roles, or null: the relay sends it with the settings, so a
   * page can tell whether the person's role may upload at all), refusal (the
   * relay's words when it refused the sign-in) and retryInSeconds (after a
   * drop, when the next try is). Listeners get
   * `{type: 'state'}` on any change and `{type: 'frame', msg}` for every frame
   * after the sign-in.
   */
  function createRelaySession(opts) {
    const o = opts || {};
    const listeners = new Set();
    const state = {
      status: 'idle',
      key: '',
      role: '',
      name: null, // who this person is here, as the server says (`my_name`): null before, or for no name
      uploadToken: '',
      uploadLimitBytes: 0,
      settings: null,
      roles: null,
      refusal: '',
      retryInSeconds: 0,
    };
    let ws = null;
    let identity = null;
    let offered = ''; // a name to offer at the sign-in in place of the saved one (`retry`)
    let retryMs = RETRY_FIRST_MS;
    let retryTimer = null;
    const later = o.setTimeout || ((fn, ms) => setTimeout(fn, ms));
    const cancel = o.clearTimeout || ((id) => clearTimeout(id));

    function emit(ev) {
      for (const fn of Array.from(listeners)) {
        try { fn(ev, state); } catch (e) { if (typeof console !== 'undefined') console.warn('[relay-session] listener failed', e); }
      }
    }
    function changed() { emit({ type: 'state' }); }

    function isOpen(sock) {
      return !!sock && sock.readyState === 1;
    }

    /** Send one frame on the signed-in socket; false, sending nothing, when it is not signed in. */
    function send(frame) {
      if (state.status !== 'bound' || !isOpen(ws)) return false;
      ws.send(JSON.stringify(frame));
      return true;
    }

    function refuse(sock, reason) {
      state.refusal = reason || say('tasks.refused_default');
      state.status = 'refused';
      changed();
      try { sock.close(); } catch (e) { /* already closed */ }
    }

    /** The person's own entry in a peer list, or null. */
    function ownEntry(peers) {
      if (!Array.isArray(peers)) return null;
      return peers.find((p) => p && p.public_key === state.key) || null;
    }

    /** Take what the person's own entry says; true when something changed. */
    function takePeerList(peers) {
      const me = ownEntry(peers);
      if (!me) return false;
      const before = state.uploadToken + '|' + state.role + '|' + state.uploadLimitBytes;
      if (typeof me.upload_token === 'string' && me.upload_token) state.uploadToken = me.upload_token;
      if (typeof me.role === 'string') state.role = me.role;
      if (Number.isFinite(me.upload_limit_mb) && me.upload_limit_mb > 0) state.uploadLimitBytes = me.upload_limit_mb * 1024 * 1024;
      return before !== state.uploadToken + '|' + state.role + '|' + state.uploadLimitBytes;
    }

    function onFrame(sock, m) {
      if (ws !== sock || !m || typeof m !== 'object') return;
      // ── Sign-in phase: nothing else counts until the relay accepts the proof ──
      if (state.status !== 'bound') {
        if (m.type === 'identify_challenge') {
          // Signed for the address this page opened, never one the server names (2026-11-21).
          const audience = String((o.location && o.location.host) || '').toLowerCase();
          if (!audience || !isIdentifyNonce(m.nonce)) { refuse(sock, say('tasks.refused_check_shape')); return; }
          const preimage = new TextEncoder().encode(identifyPreimage(audience, m.nonce, identity.dilithiumPublicHex));
          // A busy server may ask a newcomer for its puzzle too (/shared/puzzle.js,
          // docs/design/flood-defense.md); `opts.puzzle` stands in for it in tests.
          const solver = o.puzzle || (typeof window !== 'undefined' ? window.HosPuzzle : null);
          const answerP = (m.puzzle && solver) ? solver.forChallenge(m) : Promise.resolve(undefined);
          Promise.all([Promise.resolve(o.signBytes(identity.dilithiumSecret, preimage)), answerP]).then(([sig, answer]) => {
            if (answer === null) { refuse(sock, say('puzzle.cancelled_refusal')); return; }
            if (!sig || !sig.length) { refuse(sock, say('tasks.refused_sign_check')); return; }
            const resp = { type: 'identify_response', sig_b64: bytesToB64(sig), audience };
            if (answer) resp.puzzle = answer;
            if (isOpen(sock) && ws === sock) sock.send(JSON.stringify(resp));
          }, (e) => refuse(sock, (e && e.message === 'no answer found')
            // The puzzle had no answer within its limit (puzzle.js solve gives up rather than spin).
            ? say('puzzle.gave_up')
            : say('tasks.refused_sign_check')));
        } else if (m.type === 'peer_list') {
          // The relay sends peer_list first thing after it binds the socket.
          state.status = 'bound';
          state.refusal = '';
          retryMs = RETRY_FIRST_MS;
          takePeerList(m.peers);
          changed();
          send({ type: 'server_settings_request' });
        } else if (m.type === 'account_erased') {
          refuse(sock, m.partial === true
            ? say('tasks.refused_erase_unfinished')
            : say('tasks.refused_erased'));
        } else if (m.type === 'retry_later') {
          // A fault that passes (a database error while checking the name, 2026-11-29): the
          // relay closes the socket, and the close below tries again with the usual backoff.
          return;
        } else if (m.type === 'name_taken' || m.type === 'name_held' || m.type === 'system') {
          // name_held (2026-11-29): the name cannot be used just now (an admin released it from
          // this identity for a day, or this device lost it while signing in). A refusal like
          // name_taken, with the server's words: the page says why and offers Try again, never
          // waiting on a socket the relay will not bind.
          const text = String(m.message || '');
          if (m.type === 'system' && text.startsWith(THROTTLE_PREFIX)) return;
          refuse(sock, text);
        }
        return;
      }
      if (m.type === 'peer_list') {
        // Every join and leave sends one; only a change to the person's own entry is news.
        if (takePeerList(m.peers)) changed();
      } else if (m.type === 'server_settings_state' && m.settings && typeof m.settings === 'object') {
        state.settings = m.settings;
        changed();
      } else if (m.type === 'my_name') {
        state.name = m.name || null;
      } else if (m.type === 'role_list' && Array.isArray(m.roles)) {
        // Every role's rights and limits (Server Settings > Roles): what the person's own role
        // allows, such as whether it may upload (roleDef below).
        state.roles = m.roles.filter((r) => r && typeof r === 'object' && typeof r.id === 'string');
        changed();
      }
      emit({ type: 'frame', msg: m });
    }

    /** Sign in, or say why not. Resolves true when a socket is open or on its way. */
    async function start() {
      if (ws) return true;
      if (!identity) {
        try { identity = o.getIdentity ? await o.getIdentity() : null; } catch (e) { identity = null; }
      }
      if (!identity || !identity.dilithiumPublicHex || !identity.dilithiumSecret || !o.WebSocket) {
        identity = null;
        state.status = 'no_identity';
        changed();
        return false;
      }
      if (ws) return true; // another call opened it while the key was being derived
      state.key = identity.dilithiumPublicHex;
      const loc = o.location || {};
      const proto = loc.protocol === 'https:' ? 'wss:' : 'ws:';
      const sock = new o.WebSocket(proto + '//' + loc.host + '/ws');
      ws = sock;
      state.status = 'connecting';
      state.uploadToken = '';
      changed();
      sock.addEventListener('open', () => {
        if (ws !== sock) return;
        // A placeholder name is never sent: the relay registers any real-looking
        // name to the key. The name is the one Chat saved in this browser; with
        // none, the relay signs the socket in under the name already registered.
        let name = offered || null;
        try { name = name || ((o.storage && o.storage.getItem('humanity_name')) || '').trim() || null; } catch (e) { /* no storage */ }
        sock.send(JSON.stringify({ type: 'identify', public_key: identity.dilithiumPublicHex, display_name: name }));
      });
      sock.addEventListener('message', (e) => {
        let m;
        try { m = JSON.parse(e.data); } catch (ex) { return; }
        onFrame(sock, m);
      });
      sock.addEventListener('close', () => {
        if (ws !== sock) return;
        ws = null;
        // A closed socket's upload token is gone on the relay too.
        state.uploadToken = '';
        if (state.status === 'refused') { changed(); return; }
        state.status = 'closed';
        state.retryInSeconds = Math.round(retryMs / 1000);
        changed();
        cancel(retryTimer);
        retryTimer = later(() => { retryTimer = null; start(); }, retryMs);
        retryMs = Math.min(retryMs * 2, RETRY_MAX_MS);
      });
      return true;
    }

    /**
     * Try again pressed: an earlier refusal gets one more try. With `name`, that name is offered from
     * now on: the saved one may be what was refused.
     */
    function retry(name) {
      if (name) offered = name;
      state.refusal = '';
      retryMs = RETRY_FIRST_MS;
      cancel(retryTimer);
      retryTimer = null;
      if (state.status === 'refused') state.status = 'idle';
      return start();
    }

    return {
      state,
      start,
      retry,
      send,
      /** Ask for the server's settings again (answered with server_settings_state). */
      requestSettings: () => send({ type: 'server_settings_request' }),
      /** The person's own role as the relay's role list describes it, or null until it has come. */
      roleDef: () => (Array.isArray(state.roles) ? state.roles.find((r) => r.id === ROLES.roleDefId(state.role)) || null : null),
      /** This page's identity key (hex), or null before it is read. */
      me: () => (identity ? identity.dilithiumPublicHex : null),
      /**
       * Sign `bytes` with this page's identity: the person's choice to send a file with its hidden
       * details (BUG-260, /shared/upload-clean.js keepChoice). Null with no identity here.
       */
      sign: (bytes) => (identity ? Promise.resolve(o.signBytes(identity.dilithiumSecret, bytes)) : Promise.resolve(null)),
      subscribe(fn) { listeners.add(fn); return () => listeners.delete(fn); },
    };
  }

  const api = { IDENTIFY_DOMAIN, identifyPreimage, isIdentifyNonce, createRelaySession };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else Object.assign(root, api);
})(typeof globalThis !== 'undefined' ? globalThis : this);
