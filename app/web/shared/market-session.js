// THE MARKETS' ONE SIGNED-IN SOCKET (2026-12-20): Life's Market (pages/market.html, market-app.js: the
// listings, their reviews) and Play's Market (pages/game-market.html, market-trades.js: the trades and
// sell orders) each open one socket to the server, signed in as the person Chat keeps in this browser,
// through /shared/relay-session.js (BUG-411: the Market's socket used to send `identify` with an old
// key and was never signed in). Both pages were one page until Play's Market was split off under the
// two-realities rule (docs/design/top-menu-and-game-pages.md section 10), so the socket's code is
// here, once, and each page adds what it does with it:
//   marketOn('frame', fn(msg))   every frame the server sends
//   marketOn('bound', fn(st))    the moment the socket is signed in (st.key is this person's key)
//   marketOn('state', fn(st))    every change of the session's state (signing in, refused, offline)
// With no identity in this browser the page opens no socket, and its own words say to open Chat
// first (market-trades.js mtSessionState).
//
// Needs, before it: /chat/pq.js (window.pqSignMessage, pqSignRequest), /shared/pq-relay-auth.js
// (window.getPqIdentity), /shared/blake3.js and /shared/puzzle.js (the sign-in puzzle a busy server
// may ask for), /shared/relay-session.js.

/** The session (relay-session.js createRelaySession), or null before it starts. */
var marketSession = null;
/** This person's key once the socket is signed in, '' before and while it is not. */
var marketMyKey = '';
/** This person's identity ({dilithiumPublicHex, dilithiumSecret}), for signed REST requests. */
var _marketIdentity = null;
var _marketHooks = { frame: [], bound: [], state: [] };

/** Add what a page does on `kind` ('frame', 'bound' or 'state'). */
function marketOn(kind, fn) {
  if (_marketHooks[kind]) _marketHooks[kind].push(fn);
}

/** Open the socket and sign in, once. */
function marketConnect() {
  if (marketSession || typeof window.createRelaySession !== 'function') return;
  marketSession = window.createRelaySession({
    getIdentity: async function() {
      if (typeof window.getPqIdentity !== 'function') return null;
      try { _marketIdentity = await window.getPqIdentity(); } catch (e) { _marketIdentity = null; }
      return _marketIdentity;
    },
    signBytes: function(secret, bytes) { return window.pqSignMessage(secret, bytes); },
    WebSocket: window.WebSocket, location: window.location, storage: window.localStorage,
  });
  var wasBound = false;
  marketSession.subscribe(function(ev, st) {
    if (ev.type === 'frame') {
      _marketHooks.frame.forEach(function(fn) { fn(ev.msg); });
      return;
    }
    var bound = st.status === 'bound';
    marketMyKey = bound ? st.key : '';
    if (bound && !wasBound) _marketHooks.bound.forEach(function(fn) { fn(st); });
    wasBound = bound;
    _marketHooks.state.forEach(function(fn) { fn(st); });
  });
  marketSession.start();
}

/** Is the socket signed in as this person right now? */
function marketSignedIn() {
  return !!marketSession && marketSession.state.status === 'bound';
}

/** Send one frame on the signed-in socket; false, sending nothing, when it is not signed in. */
function marketSend(frame) {
  return !!marketSession && marketSession.send(frame);
}

/** Try again pressed (market-trades.js mtSay): an earlier refusal gets one more try. */
function marketRetry() {
  if (marketSession) marketSession.retry();
  else marketConnect();
}

/** This person's key (hex), or null before the identity is read. */
function marketMe() {
  return marketSession ? marketSession.me() : null;
}

/** This person's identity, for signed REST requests (market-trades.js tradeRestAuth). */
function marketIdentity() {
  return _marketIdentity;
}
