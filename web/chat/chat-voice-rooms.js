// ── chat-voice-rooms.js ───────────────────────────────────────────────────
// Voice room management: creation, joining, leaving, room UI, participant
// list, voice control bar, speaking indicators, channel cog menus,
// unified right-sidebar presence rendering.
//
// Shared state exposed as window globals for other voice modules:
//   window._voiceChannels, window._roomPeerConnections,
//   window._roomLocalStream, window._currentRoomId
// Shared with chat-voice-calls.js: requestCallCredentials, relayOnlyRtcConfig,
//   sayCallsNeedServer (calls go through the server, below), and callRtcConfig,
//   callConnectionMode, sayCallsDirectOnly (each person's call connection, 10p).
//
// Depends on: app.js globals (ws, myKey, myName, peerData, esc,
//   addSystemMessage, openDmConversation, isFriend, shortKey, hosIcon,
//   resolveSenderName, renderServerList, addNotice, beginChannelAdminCmd,
//   failChannelAdminCmd, sendChatCommand, myGroups, groupMembersByGroup,
//   activeGroupId, dmConversations)
// ─────────────────────────────────────────────────────────────────────────

// ── Calls go through the server (step E, 2026-10-09) ──
// docs/design/blocking-and-safe-mode.md 10f. A voice room or a 1:1 call
// connects ONLY through this server's call forwarder ("relay only": the
// browser's iceTransportPolicy 'relay'), so the other people in the call see
// the server's address and never yours. No third party's address lookup
// (STUN) is asked any more, and there is no direct fallback: when the server
// cannot carry the call, the page says so and connects nothing. That is the
// Private mode, everyone's default; a person may choose Direct instead (10p,
// below callRtcConfig), which governs only their own address.
//
// Before a room or a call connects, the page asks the relay over the
// signed-in chat socket, exactly as 10f fixes it:
//   {"type":"call_credentials","room":"<voice room id>"}
//   {"type":"call_credentials","call":"<the other person's key>"}
// and, for a device-to-device file (2026-10-11, docs/design/files-showcase.md,
// "Device-to-device big files: the shapes, exact", section 2;
// chat-file-transfer.js), with the transfer's file pass:
//   {"type":"call_credentials","file":"<id>","peer":"<key>","file_pass":{...}}
// whose reply is matched on its `file`, as a room's is on `room`;
// and waits for the reply, which carries `urls`, `username`, `credential` and
// `ttl` (seconds). The relay answers only someone in that voice room, or in an
// open call with that person; anyone else gets no reply at all. So no reply
// within CALL_CREDENTIALS_WAIT_MS, or a reply missing any of the three fields,
// means no credentials. The peer connection is built from exactly the reply's
// three fields (relayOnlyRtcConfig). Credentials die with the relay process,
// which is why they are asked for per room or call and never kept on disk.
// Tests: scripts/tests/calls-through-server.test.js

/** How long to wait for the relay's `call_credentials` reply. */
const CALL_CREDENTIALS_WAIT_MS = 8000;


/** Requests waiting for their reply: "room:<id>", "call:<key>" or "file:<id>" -> { promise, resolve, timer }. */
const callCredentialWaits = new Map();

/** The key a request and its reply are matched on. Keys compare without regard to letter case. */
function callScopeKey(scope) {
  if (!scope) return '';
  if (typeof scope.file === 'string' && scope.file !== '') return 'file:' + scope.file.toLowerCase();
  if (scope.room !== undefined && scope.room !== null && String(scope.room) !== '') return 'room:' + String(scope.room);
  if (typeof scope.call === 'string' && scope.call !== '') return 'call:' + scope.call.toLowerCase();
  return '';
}

/**
 * Ask the relay for this room's or call's credentials and wait for the reply.
 * Resolves to { urls, username, credential, expiresAt } or to null when none
 * came. A second ask for the same room or call while one waits shares it.
 */
function requestCallCredentials(scope) {
  const key = callScopeKey(scope);
  if (!key) return Promise.resolve(null);
  const waiting = callCredentialWaits.get(key);
  if (waiting) return waiting.promise;
  if (!ws || ws.readyState !== WebSocket.OPEN) return Promise.resolve(null);
  const entry = { promise: null, resolve: null, timer: 0 };
  entry.promise = new Promise((resolve) => {
    entry.resolve = (creds) => {
      clearTimeout(entry.timer);
      if (callCredentialWaits.get(key) === entry) callCredentialWaits.delete(key);
      resolve(creds);
    };
  });
  callCredentialWaits.set(key, entry);
  entry.timer = setTimeout(() => entry.resolve(null), CALL_CREDENTIALS_WAIT_MS);
  const ask = { type: 'call_credentials' };
  if (key.startsWith('file:')) {
    ask.file = scope.file;
    ask.peer = scope.peer;
    ask.file_pass = scope.file_pass;
  } else if (key.startsWith('room:')) ask.room = String(scope.room);
  else ask.call = scope.call;
  ws.send(JSON.stringify(ask));
  return entry.promise;
}

/** The credentials in a relay reply, or null unless it carries urls, a username and a credential. */
function callCredentialsFromReply(msg) {
  if (!msg || !Array.isArray(msg.urls) || msg.urls.length === 0) return null;
  if (!msg.urls.every((u) => typeof u === 'string' && u !== '')) return null;
  if (typeof msg.username !== 'string' || msg.username === '') return null;
  if (typeof msg.credential !== 'string' || msg.credential === '') return null;
  const ttl = Number(msg.ttl) > 0 ? Number(msg.ttl) : 3600;
  return { urls: msg.urls.slice(), username: msg.username, credential: msg.credential, expiresAt: Date.now() + ttl * 1000 };
}

/** A `call_credentials` reply: hand it to whoever is waiting for that room or call. */
function onCallCredentials(msg) {
  const scope = typeof msg.file === 'string' && msg.file !== '' ? { file: msg.file }
    : (msg.room !== undefined && msg.room !== null ? { room: msg.room } : { call: msg.call });
  const entry = callCredentialWaits.get(callScopeKey(scope));
  if (!entry) return; // nobody asked, or the wait already ran out
  entry.resolve(callCredentialsFromReply(msg));
}

/**
 * The peer-connection settings for a room or call in the Private mode: exactly
 * the relay's urls, username and credential, and 'relay' so the browser offers
 * the other side only the forwarder's address (never its own, never one
 * learned elsewhere).
 */
function relayOnlyRtcConfig(creds) {
  return {
    iceServers: [{ urls: creds.urls.slice(), username: creds.username, credential: creds.credential }],
    iceTransportPolicy: 'relay',
  };
}

// ── Each person chooses how their calls connect (10p, 2026-10-22) ──
// /shared/call-connection.js holds the three modes and their words (from
// /data/net/call_connection.json, as the desktop app reads them); the choice
// is drawn in Settings > Safety (chat-privacy.js drawCallConnection). Private,
// the default, is everything above, unchanged. In a Direct mode this device's
// own addresses are offered too ('all'), still with the relay's credentials
// when they came, so a Private person at the other end connects through the
// relay; when the server cannot relay, a Direct call connects device to device
// where it can and the chat says so once, instead of 10f's sentence.

/** This person's call connection now: their choice, the protected setup always Private. */
function callConnectionMode() {
  const C = window.HosCallConnection;
  if (!C) return 'private';
  let stored = 'private';
  try { stored = C.readMode(window.localStorage); } catch (e) { stored = 'private'; }
  const prot = typeof protectedIsOn === 'function' && protectedIsOn();
  return C.effective(stored, prot);
}

/**
 * The peer-connection settings for a room or call in this person's mode, or
 * null when it cannot connect at all (Private without credentials).
 */
async function callRtcConfig(creds) {
  const mode = callConnectionMode();
  const C = window.HosCallConnection;
  if (mode === 'private' || !C) return creds ? relayOnlyRtcConfig(creds) : null;
  let publicUrl = null;
  if (C.asksPublicStun(mode)) {
    const words = await C.loadWords();
    let chosen = '';
    try { chosen = C.readPublic(window.localStorage); } catch (e) { chosen = ''; }
    const service = C.publicStunOf(words, chosen);
    publicUrl = service ? service.url : null;
  }
  return C.rtcConfig(mode, creds, publicUrl);
}

// The calls and rooms already told they go device to device ("room:<id>" or "call:<key>").
const callsToldDirect = new Set();

/** Say once per room or call that it goes device to device, the server not relaying it. */
function sayCallsDirectOnly(scopeKey) {
  const C = window.HosCallConnection;
  if (!C || callsToldDirect.has(scopeKey)) return; // without it there is no Direct mode
  callsToldDirect.add(scopeKey);
  addSystemMessage(C.directWithoutServerLine(C.words()));
}

/** How long a Direct connection has to work once its search for addresses ended with none from the server. */
const DIRECT_FOUND_WAIT_MS = 3000;

/** A Direct connection's search for addresses ended with none from the server. A browser stops looking
 *  as soon as the devices have found each other, often before the server's address has come and a
 *  moment before it says they are connected. So only one still not connected a few seconds later says
 *  that the server cannot carry it (BUG-683). */
function directSearchEnded(pc, scopeKey) {
  setTimeout(() => {
    if (pc.connectionState === 'new' || pc.connectionState === 'connecting') sayCallsDirectOnly(scopeKey);
  }, DIRECT_FOUND_WAIT_MS);
}

/** Say, in the call bar's status line and in the chat, that the server cannot carry the call (10f's
 *  sentence, word for word; the desktop app says the same, src/net/call_relay.rs). */
function sayCallsNeedServer() {
  sayCallLine(i18n.t('chat.voice_web.needs_server'));
}

/** A line about the calls, in the call bar's status line for a while and in the chat. */
function sayCallLine(line) {
  addSystemMessage(line);
  const status = document.getElementById('ringing-status');
  if (status) {
    status.textContent = line;
    status.classList.add('active');
    // Hidden again after a while, unless a new call has put its own words there.
    setTimeout(() => {
      if (status.textContent === line) status.classList.remove('active');
    }, 15000);
  }
}

/** A word about calls from data/i18n/en.json (web/shared/i18n.js), or '' before the words load. */
function callWord(key) {
  return window.i18n && typeof i18n.t === 'function' ? i18n.t(key) : '';
}

/**
 * The server sent this call's credentials, but the browser got no address from its call relay by
 * any route it offered (UDP, and TURN over TLS on port 443 where the server offers it): the network
 * blocks calls, or the relay is closed or busy. Said instead of 10f's sentence, which blames the
 * server's setup (2026-12-08; the desktop app says the same, RelayStatus::Unreachable).
 */
function sayCallsUnreachable() {
  sayCallLine(callWord('calls.unreachable_line'));
}

// The calls and rooms already told they go over a web connection ("room:<id>" or "call:<key>").
const callsToldWebRoute = new Set();

/**
 * Once a connection is up, ask the browser how it reaches the server's call relay: over the
 * stream route (TURN over TLS or TCP, because the network blocks UDP) it is said once per room or
 * call (calls.route_tls_line), and `show` gets the line for the call bar. Returns the route.
 */
async function noteCallRoute(pc, scopeKey, show) {
  const C = window.HosCallConnection;
  if (!C || !pc || typeof pc.getStats !== 'function') return null;
  let route = null;
  try { route = C.routeOfStats(await pc.getStats()); } catch (e) { return null; }
  if (!C.overWebConnection(route)) return route;
  const line = callWord('calls.route_tls_line');
  if (!line) return route;
  if (show) show(line);
  if (!callsToldWebRoute.has(scopeKey)) {
    callsToldWebRoute.add(scopeKey);
    addSystemMessage(line);
  }
  return route;
}

// This room's credentials while in it: { roomId, creds }. Asked for again a
// minute before they run out, so someone joining an hour in still connects.
let roomCredentials = null;

/** The credentials for the voice room `roomId`, asked for when there are none yet. */
async function roomCallCredentials(roomId) {
  const id = String(roomId);
  if (roomCredentials && roomCredentials.roomId === id) {
    // None came for this room: a Direct person stays in it (10p), and each
    // connection is not held up asking again. A new socket asks again
    // (resendVoiceJoin); a Private person has left the room by now.
    if (!roomCredentials.creds) return null;
    if (Date.now() < roomCredentials.creds.expiresAt - 60000) return roomCredentials.creds;
  }
  const creds = await requestCallCredentials({ room: id });
  if (String(window._currentRoomId) === id) roomCredentials = { roomId: id, creds };
  return creds;
}

/** The room cannot connect through the server: leave it rather than sit in it unheard, and say why. */
function roomCannotConnect(unreachable) {
  if (window._currentRoomId) leaveVoiceRoom();
  if (unreachable) sayCallsUnreachable();
  else sayCallsNeedServer();
}

// ── Voice Channels (Persistent, SQLite-backed) ──
window._voiceChannels = [];
window._roomPeerConnections = {}; // key → RTCPeerConnection for mesh
window._roomLocalStream = null;
window._currentRoomId = null;

async function createVoiceRoom() {
  const name = prompt(i18n.t('chat.voice_web.new_name'));
  if (!name || !name.trim()) return;
  // Never my recovery phrase (step F, chat-warnings.js).
  if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(name, i18n.t('chat.voice_web.not_created'))) return;
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({ type: 'voice_room', action: 'create', room_name: name.trim() }));
  }
}

async function joinVoiceRoom(roomId) {
  if (window._currentRoomId) {
    addSystemMessage(i18n.t('chat.voice_web.leave_first'));
    return;
  }
  // With the protected setup on, joining a voice room needs the PIN (10h,
  // /shared/protected.js), also when rejoining after a reload. Leaving never does.
  if (typeof protectedTake === 'function' && !protectedTake('join_voice_room')) {
    return protectedAskThen('join_voice_room', () => joinVoiceRoom(roomId));
  }
  if (!ws || ws.readyState !== WebSocket.OPEN) return;
  const id = String(roomId);
  ws.send(JSON.stringify({ type: 'voice_room', action: 'join', room_id: id }));
  window._currentRoomId = id;
  // The relay gives a room's credentials only to someone on its roster, so they
  // are asked for after the join (the socket keeps the order). The microphone
  // is asked for only once they came: a server that cannot carry the call never
  // prompts for it.
  const creds = await roomCallCredentials(id);
  if (window._currentRoomId !== id) return; // left while waiting
  if (!creds) {
    // Private: through the server or not at all. Direct (10p): device to device where it can.
    if (callConnectionMode() === 'private') { roomCannotConnect(); return; }
    sayCallsDirectOnly('room:' + id);
  }
  ensureRoomAudio();
}

// One microphone request at a time: joining and an early offer from someone
// already in the room can both need it before the first has finished.
let roomAudioStarting = null;
function ensureRoomAudio() {
  if (window._roomLocalStream) return Promise.resolve();
  if (!roomAudioStarting) {
    roomAudioStarting = Promise.resolve(setupRoomAudio()).finally(() => { roomAudioStarting = null; });
  }
  return roomAudioStarting;
}

// Keep our place in voice through a reconnect (2026-10-02). The WebRTC audio
// is peer to peer and survives a WebSocket blip, but the relay records WHICH
// socket holds each person's place in voice, and the dead socket's close takes
// that place with it: we would vanish from every roster while still talking,
// and people joining later would never connect to us. So once a new socket's
// identity is accepted (app.js emits 'socket-identified'), say the join again.
// The relay moves the place to this socket without telling the others
// anything, or, if it already noticed the old close, puts us back.
function resendVoiceJoin() {
  if (!window._currentRoomId) return;
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({ type: 'voice_room', action: 'join', room_id: String(window._currentRoomId) }));
  }
  // A new socket may mean a restarted relay, whose credentials died with the old
  // process: the next connection in this room asks again.
  roomCredentials = null;
}
if (window.hos && typeof hos.on === 'function') hos.on('socket-identified', resendVoiceJoin);

function leaveVoiceRoom() {
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({ type: 'voice_room', action: 'leave' }));
  }
  cleanupRoomAudio();
}

async function deleteVoiceChannel(vcId) {
  if (!await holdConfirm(i18n.t('chat.voice_web.delete_confirm'), { seconds: 3 })) return;
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({ type: 'voice_room', action: 'delete', room_id: String(vcId) }));
  }
}

// The browser cleans the microphone itself: these constraints ask ITS echo canceller, noise
// suppressor and gain control on or off. The desktop app's own echo cancelling and noise filter
// (src/net/voice.rs, sonora, 2026-12-02) do not apply here and nothing on this page changed for
// them; which methods a browser uses, AI or not, is the browser maker's and is not reported to us.
function getMicConstraints() {
  const preset = localStorage.getItem('humanity-mic-preset') || 'clarity';
  if (preset === 'noise_block') {
    return {
      echoCancellation: { ideal: true },
      noiseSuppression: { ideal: true },
      autoGainControl: { ideal: true },
      channelCount: { ideal: 1 },
      sampleRate: { ideal: 48000 }
    };
  }
  if (preset === 'natural') {
    return {
      echoCancellation: { ideal: true },
      noiseSuppression: { ideal: false },
      autoGainControl: { ideal: false },
      channelCount: { ideal: 1 },
      sampleRate: { ideal: 48000 }
    };
  }
  // clarity default
  return {
    echoCancellation: { ideal: true },
    noiseSuppression: { ideal: true },
    autoGainControl: { ideal: false },
    channelCount: { ideal: 1 },
    sampleRate: { ideal: 48000 }
  };
}

async function setupRoomAudio() {
  try {
    window._roomLocalStream = await navigator.mediaDevices.getUserMedia({ audio: getMicConstraints(), video: false });
  } catch (e) {
    addSystemMessage('⚠️ ' + i18n.t('chat.voice_web.mic_denied'));
    leaveVoiceRoom();
    return;
  }
  addSystemMessage('🎧 ' + i18n.t('chat.voice_web.headphones'));
  // Wait for voice_room_update to know who is in the room, then connect
}

function cleanupRoomAudio() {
  if (window._roomLocalStream) {
    window._roomLocalStream.getTracks().forEach(t => t.stop());
    window._roomLocalStream = null;
  }
  for (const [key, pc] of Object.entries(window._roomPeerConnections)) {
    pc.close();
  }
  window._roomPeerConnections = {};
  window._currentRoomId = null;
  for (const timer of roomGone.values()) clearTimeout(timer);
  roomGone.clear();
  roomCredentials = null;
  // A room joined again says again that it goes device to device (10p).
  for (const k of Array.from(callsToldDirect)) if (k.startsWith('room:')) callsToldDirect.delete(k);
  // Tear down the per-peer gain graphs (v0.484).
  if (typeof window.teardownAllPeerAudio === 'function') window.teardownAllPeerAudio();
  // Remove room audio elements
  document.querySelectorAll('.room-remote-audio').forEach(el => el.remove());
  // Hide peer video viewer in right sidebar
  if (typeof hidePeerStreamViewer === 'function') hidePeerStreamViewer();
  if (typeof renderServerList === 'function') renderServerList();
}

// End the connection to one person in the room, and take their sound off the page.
function dropRoomPeer(peerKey, pc) {
  if (pc) pc.close();
  if (window._roomPeerConnections[peerKey] === pc) delete window._roomPeerConnections[peerKey];
  document.querySelectorAll('.room-remote-audio').forEach(el => { if (el.dataset.peerKey === peerKey) el.remove(); });
}

// Hang up on whoever is off the room's list (2026-12-22). The server takes off it whoever left, whose
// connection dropped, or who may no longer be there (src/relay/handlers/voice_access.rs), but the
// voice itself goes between the two devices, so only this page can end it. Someone whose connection
// dropped signs in again within seconds and is put back, so they are given ROOM_GONE_MS first (the
// desktop app's: src/engine/voice_roster.rs).
const ROOM_GONE_MS = 15000;
const roomGone = new Map(); // their key -> the timer that hangs up on them
function hangUpOnWhoeverLeft(participants) {
  const here = new Set(participants.map(p => p.public_key));
  for (const key of Array.from(roomGone.keys())) {
    if (here.has(key)) { clearTimeout(roomGone.get(key)); roomGone.delete(key); }
  }
  for (const key of Object.keys(window._roomPeerConnections)) {
    if (here.has(key) || roomGone.has(key)) continue;
    roomGone.set(key, setTimeout(() => {
      roomGone.delete(key);
      dropRoomPeer(key, window._roomPeerConnections[key]);
    }, ROOM_GONE_MS));
  }
}

// A connection that worked was lost while we are both still in the room: make it again. One side
// dials at once and the other only if that did not reach it, so the two never dial together.
function redialRoomPeer(peerKey, roomId) {
  setTimeout(() => {
    if (String(window._currentRoomId) !== String(roomId) || window._roomPeerConnections[peerKey]) return;
    const ch = window._voiceChannels.find(c => String(c.id) === String(roomId));
    const p = ch && ch.participants.find(x => x.public_key === peerKey);
    if (p) connectToRoomPeer(peerKey, p.display_name, String(roomId), true);
  }, myKey < peerKey ? 0 : 8000);
}

async function connectToRoomPeer(peerKey, peerName, roomId, isCaller) {
  if (window._roomPeerConnections[peerKey]) return; // already connected
  const id = String(roomId);
  if (String(window._currentRoomId) !== id) return; // only within the room I am in
  // Private (step E): this room's credentials, or no connection. A Direct
  // mode (10p) connects device to device where it can without them.
  const creds = await roomCallCredentials(id);
  if (String(window._currentRoomId) !== id) return; // left while waiting
  const config = await callRtcConfig(creds);
  if (String(window._currentRoomId) !== id) return; // left while waiting
  if (!config) { roomCannotConnect(); return; }
  if (window._roomPeerConnections[peerKey]) return; // made while we waited
  const direct = config.iceTransportPolicy !== 'relay';
  if (direct && !creds) sayCallsDirectOnly('room:' + id);
  const pc = new RTCPeerConnection(config);
  window._roomPeerConnections[peerKey] = pc;
  // Addresses the forwarder gave this connection. None by the end of gathering
  // means the server's call port did not answer: in the Private mode no
  // connection can form; in a Direct one it may still, device to device.
  let relayAddresses = 0;
  let worked = false; // it carried the call for a while

  if (window._roomLocalStream) {
    window._roomLocalStream.getTracks().forEach(t => pc.addTrack(t, window._roomLocalStream));
  }

  pc.ontrack = (event) => {
    const audio = document.createElement('audio');
    audio.srcObject = event.streams[0];
    audio.autoplay = true;
    audio.playsInline = true;
    audio.className = 'room-remote-audio';
    audio.dataset.peerKey = peerKey;
    document.body.appendChild(audio);
    // Per-peer Web Audio gain graph (v0.484) so the per-user voice modal can set
    // volume 0-200%, mute, and squelch for THIS peer. All the audio logic lives
    // in chat-voice-modal.js; this just hands it the element + stream. If that
    // module is not loaded the element plays normally (0-100% only).
    if (typeof window.setupPeerAudio === 'function') {
      window.setupPeerAudio(peerKey, audio, event.streams[0]);
    }
    // Mobile browsers block autoplay, explicitly play with user gesture fallback
    const playPromise = audio.play();
    if (playPromise) {
      playPromise.catch(() => {
        console.warn('Autoplay blocked for peer', peerKey, '- waiting for user interaction');
        const resumeAudio = () => {
          audio.play().catch(() => {});
          document.removeEventListener('click', resumeAudio);
          document.removeEventListener('touchstart', resumeAudio);
        };
        document.addEventListener('click', resumeAudio, { once: true });
        document.addEventListener('touchstart', resumeAudio, { once: true });
        addSystemMessage('⚠️ ' + i18n.t('chat.voice_web.tap_to_unmute'));
      });
    }
  };

  pc.onicecandidate = (event) => {
    // Only a relayed address counts: in a Direct mode this device's own come too.
    if (event.candidate && (!direct || window.HosCallConnection.isRelayCandidate(event.candidate))) relayAddresses++;
    if (event.candidate && ws && ws.readyState === WebSocket.OPEN) {
      ws.send(JSON.stringify({
        type: 'voice_room_signal',
        from: myKey,
        to: peerKey,
        room_id: roomId,
        signal_type: 'ice',
        data: event.candidate.toJSON()
      }));
    }
  };

  pc.onconnectionstatechange = () => {
    console.log(`Voice peer ${peerKey.substring(0,8)}: ${pc.connectionState}`);
    if (pc.connectionState === 'connected') {
      worked = true;
      addSystemMessage('🔊 ' + i18n.t('chat.voice_web.connected'));
      // Over a web connection to the server (the network blocks UDP): said once for the room.
      noteCallRoute(pc, 'room:' + id, null);
    } else if (pc.connectionState === 'failed') {
      dropRoomPeer(peerKey, pc);
      // Never a direct retry: in the Private mode the connection is through the
      // server or not at all. Credentials came, so it is the network or the relay.
      if (relayAddresses === 0 && !direct) roomCannotConnect(true);
      else if (worked) redialRoomPeer(peerKey, id);
      else addSystemMessage('⚠️ ' + i18n.t('chat.voice_web.peer_failed'));
    } else if (pc.connectionState === 'disconnected') {
      // Give it a moment, might recover
      setTimeout(() => {
        if (pc.connectionState !== 'disconnected') return;
        dropRoomPeer(peerKey, pc);
        redialRoomPeer(peerKey, id);
      }, 5000);
    }
  };
  pc.onicegatheringstatechange = () => {
    console.log(`Voice ICE gathering: ${pc.iceGatheringState}`);
    if (pc.iceGatheringState === 'complete' && relayAddresses === 0
        && window._roomPeerConnections[peerKey] === pc) {
      if (direct) directSearchEnded(pc, 'room:' + id);
      else roomCannotConnect(true); // credentials came: the network or the relay, not the setup
    }
  };

  if (isCaller) {
    const offer = await pc.createOffer();
    await pc.setLocalDescription(offer);
    ws.send(JSON.stringify({
      type: 'voice_room_signal',
      from: myKey,
      to: peerKey,
      room_id: roomId,
      signal_type: 'offer',
      data: offer
    }));
  }
}

// Handle voice_channel_list, voice_room_update, and voice_room_signal
const _origHandleMessageVR = handleMessage;
handleMessage = function(msg) {
  if (msg.type === 'call_credentials') {
    onCallCredentials(msg);
    return;
  }
  if (msg.type === 'voice_channel_list') {
    window._voiceChannels = (msg.channels || []).map(c => ({
      id: c.id,
      name: c.name,
      participants: (c.participants || []).map(p => ({
        public_key: p.public_key,
        display_name: p.display_name,
        muted: p.muted || false
      }))
    }));
    if (typeof renderServerList === 'function') renderServerList();
    // Auto-rejoin voice room after a deploy-triggered reload.
    const rejoinId = sessionStorage.getItem('_rejoin_room');
    if (rejoinId && !window._currentRoomId) {
      const target = window._voiceChannels.find(c => String(c.id) === String(rejoinId));
      if (target) {
        sessionStorage.removeItem('_rejoin_room');
        console.log('Auto-rejoining voice room after reload:', rejoinId);
        setTimeout(() => joinVoiceRoom(rejoinId), 500); // brief delay so WS is fully settled
      } else {
        // Room no longer exists, clear the pending rejoin
        sessionStorage.removeItem('_rejoin_room');
      }
    }
    // If we're in a room, hang up on whoever is off its list and connect to anyone new. A room missing
    // from the list is gone, or one I may no longer be in: this page leaves it too.
    if (window._currentRoomId) {
      const ch = window._voiceChannels.find(c => String(c.id) === String(window._currentRoomId));
      if (!ch) {
        cleanupRoomAudio();
      } else {
        hangUpOnWhoeverLeft(ch.participants);
        // The room is mine to be in and the list has me out of it: say the join again (the server
        // refuses it, and nothing more happens, when I may not be there after all).
        if (!ch.participants.some(p => p.public_key === myKey) && ws && ws.readyState === WebSocket.OPEN) {
          ws.send(JSON.stringify({ type: 'voice_room', action: 'join', room_id: String(window._currentRoomId) }));
        }
        if (window._roomLocalStream) {
          for (const p of ch.participants) {
            if (p.public_key !== myKey && !window._roomPeerConnections[p.public_key]) {
              connectToRoomPeer(p.public_key, p.display_name, String(window._currentRoomId), true);
            }
          }
        }
      }
    }
    return;
  }
  // Legacy voice_room_update, convert to voice_channel_list format
  if (msg.type === 'voice_room_update') {
    // Handled by voice_channel_list now; ignore.
    return;
  }
  if (msg.type === 'voice_room_signal') {
    handleVoiceRoomSignal(msg);
    return;
  }
  _origHandleMessageVR(msg);
};

async function handleVoiceRoomSignal(msg) {
  if (msg.to !== myKey) return;
  const peerKey = msg.from;
  const roomId = msg.room_id;

  if (msg.signal_type === 'new_participant') {
    // New person joined, they'll send us an offer, just wait
    return;
  }

  if (msg.signal_type === 'offer') {
    // Only for the room I am in: an offer for any other room (or while I am in
    // none) neither turns my microphone on nor gets a connection.
    if (!window._currentRoomId || String(window._currentRoomId) !== String(roomId)) return;
    // Private (step E): no microphone and no answer until this room's
    // credentials came; without them the room is left, saying why. A Direct
    // mode (10p) answers device to device without them (connectToRoomPeer).
    if (!await roomCallCredentials(roomId) && callConnectionMode() === 'private') {
      if (String(window._currentRoomId) === String(roomId)) roomCannotConnect();
      return;
    }
    // Ensure our mic stream exists before answering, if not set up yet the
    // RTCPeerConnection will have no audio tracks and createAnswer() produces
    // a=recvonly SDP, meaning the remote peer never receives our audio.
    if (!window._roomLocalStream) await ensureRoomAudio();
    if (!window._roomLocalStream) return; // mic denied, can't send audio
    // Someone is sending us an offer, create connection and answer. One that already stood is over:
    // they hung up on us while our connection was down, and this is the new one.
    const stood = window._roomPeerConnections[peerKey];
    if (stood && stood.remoteDescription) dropRoomPeer(peerKey, stood);
    await connectToRoomPeer(peerKey, '', roomId, false);
    const pc = window._roomPeerConnections[peerKey];
    if (pc) {
      await pc.setRemoteDescription(new RTCSessionDescription(msg.data));
      const answer = await pc.createAnswer();
      await pc.setLocalDescription(answer);
      ws.send(JSON.stringify({
        type: 'voice_room_signal',
        from: myKey,
        to: peerKey,
        room_id: roomId,
        signal_type: 'answer',
        data: answer
      }));
    }
    return;
  }

  if (msg.signal_type === 'answer') {
    const pc = window._roomPeerConnections[peerKey];
    if (pc) await pc.setRemoteDescription(new RTCSessionDescription(msg.data));
    return;
  }

  if (msg.signal_type === 'ice') {
    const pc = window._roomPeerConnections[peerKey];
    if (pc) {
      try { await pc.addIceCandidate(new RTCIceCandidate(msg.data)); } catch (e) {}
    }
    return;
  }
}

// Add voice room button styles
(function() {
  const style = document.createElement('style');
  style.textContent = `
    .vr-btn { font-size:0.7rem; padding:var(--space-xs) var(--space-md); cursor:pointer; border-radius:var(--radius-sm); border:1px solid var(--border); background:var(--bg-input); color:var(--text); }
    .vr-btn:hover { background:var(--bg-hover); }
    .vr-join { color:var(--success); border-color:var(--success); }
    .vr-leave { color:var(--danger); border-color:var(--danger); }
  `;
  document.head.appendChild(style);
})();

// ── Voice Control Bar + Speaking Indicators + Channel Cog ──
(function() {
  // Voice control bar state
  let vcMuted = false;
  let vcVolume = 100;
  let vcInputMode = localStorage.getItem('humanity-vc-input-mode') || 'open'; // open|ptt|vad
  let vcSquelch = localStorage.getItem('humanity-vc-squelch') === 'true';
  let vcThreshold = parseFloat(localStorage.getItem('humanity-vc-threshold') || '24');
  let vcPttKey = localStorage.getItem('humanity-vc-ptt-key') || 'KeyV';
  let vcPttDown = false;
  let vcSpeaking = false;
  let audioCtx = null;
  let localAnalyser = null;
  let speakingPollInterval = null;
  let remoteAnalysers = {}; // peerKey → { analyser, source, interval }

  document.addEventListener('keydown', (e) => {
    if (e.code === vcPttKey) {
      vcPttDown = true;
      applyTxGate();
    }
  });
  document.addEventListener('keyup', (e) => {
    if (e.code === vcPttKey) {
      vcPttDown = false;
      applyTxGate();
    }
  });

  window.toggleVoiceRoomMute = function() {
    if (!window._roomLocalStream) return;
    vcMuted = !vcMuted;
    applyTxGate();
    const btn = document.getElementById('vc-mute-btn');
    btn.innerHTML = vcMuted ? hosIcon('mic', 16) : hosIcon('mic', 16);
    btn.classList.toggle('vc-muted', vcMuted);
    btn.title = i18n.t(vcMuted ? 'chat.modals.call_unmute' : 'chat.modals.call_mute');
  };

  window.setVoiceRoomVolume = function(val) {
    vcVolume = parseInt(val);
    // Soft limit at 85% to reduce eardrum spikes.
    const applied = Math.min(85, Math.max(0, vcVolume));
    document.querySelectorAll('.room-remote-audio').forEach(el => {
      el.volume = applied / 100;
    });
  };

  function applyTxGate() {
    if (!window._roomLocalStream) return;
    let allow = !vcMuted;
    if (allow) {
      if (vcInputMode === 'ptt') {
        allow = vcPttDown;
      } else if (vcInputMode === 'vad' || vcSquelch) {
        allow = vcSpeaking && vcThreshold <= 100;
      }
    }
    window._roomLocalStream.getAudioTracks().forEach(t => { t.enabled = !!allow; });
  }

  function pttKeyLabel() {
    // Convert code like 'KeyV' → 'V', 'Space' → 'Space', 'F5' → 'F5'
    return vcPttKey.replace(/^Key/, '').replace(/^Digit/, '');
  }

  function refreshVoiceButtons() {
    const T = (key, vars) => i18n.t('chat.voice_web.' + key, vars);
    const modeBtn = document.getElementById('vc-mode-btn');
    const sqBtn = document.getElementById('vc-squelch-btn');
    const presetBtn = document.getElementById('vc-mic-preset-btn');
    if (modeBtn) {
      // Each mode's name, sentence and detail are chat.voice_web.mode_<mode>, _desc and _detail.
      const mode = ['open', 'ptt', 'vad'].includes(vcInputMode) ? vcInputMode : 'open';
      const key = pttKeyLabel();
      const modeName = T('mode_' + mode, { key });
      modeBtn.innerHTML = (mode === 'ptt' ? hosIcon('mic', 14) : '🗣️') + ' ' + esc(modeName);
      modeBtn.setAttribute('data-tip-title', T('mode', { mode: modeName }));
      modeBtn.setAttribute('data-tip-desc', T('mode_' + mode + '_desc', { key }));
      modeBtn.setAttribute('data-tip-detail', T('mode_' + mode + '_detail', { key }));
    }
    if (sqBtn) {
      const gateOn = vcSquelch;
      sqBtn.innerHTML = hosIcon('block', 14) + ' ' + esc(T(gateOn ? 'gate_on' : 'gate_off'));
      sqBtn.setAttribute('data-tip-title', T(gateOn ? 'gate_title_on' : 'gate_title_off'));
      sqBtn.setAttribute('data-tip-desc', T(gateOn ? 'gate_on_desc' : 'gate_off_desc'));
      sqBtn.setAttribute('data-tip-detail', T('gate_detail'));
    }
    if (presetBtn) {
      // As the modes above: chat.voice_web.preset_<preset>, _desc and _detail.
      const saved = localStorage.getItem('humanity-mic-preset');
      const preset = ['clarity', 'noise_block', 'natural'].includes(saved) ? saved : 'clarity';
      const presetName = T('preset_' + preset);
      presetBtn.innerHTML = '🎚️ ' + esc(presetName);
      presetBtn.setAttribute('data-tip-title', T('preset', { preset: presetName }));
      presetBtn.setAttribute('data-tip-desc', T('preset_' + preset + '_desc'));
      presetBtn.setAttribute('data-tip-detail', T('preset_' + preset + '_detail'));
    }
  }

  window.toggleVoiceInputMode = function() {
    vcInputMode = vcInputMode === 'open' ? 'ptt' : (vcInputMode === 'ptt' ? 'vad' : 'open');
    localStorage.setItem('humanity-vc-input-mode', vcInputMode);
    refreshVoiceButtons();
    applyTxGate();
  };

  window.toggleVoiceSquelch = function() {
    vcSquelch = !vcSquelch;
    localStorage.setItem('humanity-vc-squelch', vcSquelch ? 'true' : 'false');
    refreshVoiceButtons();
    applyTxGate();
  };

  window.cycleMicPreset = function() {
    const cur = localStorage.getItem('humanity-mic-preset') || 'clarity';
    const next = cur === 'clarity' ? 'noise_block' : (cur === 'noise_block' ? 'natural' : 'clarity');
    localStorage.setItem('humanity-mic-preset', next);
    refreshVoiceButtons();
    addSystemMessage('🎚️ ' + i18n.t('chat.voice_web.preset_set', { preset: i18n.t('chat.voice_web.preset_' + next) }));
  };

  setTimeout(refreshVoiceButtons, 0);

  /** Called from settings page to change input mode externally. */
  window.setVcInputMode = function(mode) {
    if (!['open','ptt','vad'].includes(mode)) return;
    vcInputMode = mode;
    localStorage.setItem('humanity-vc-input-mode', mode);
    refreshVoiceButtons();
    applyTxGate();
  };

  /** Capture the next keypress and assign it as the PTT key. */
  window.startVcPttRebind = function(onDone) {
    const btn = document.getElementById('vc-mode-btn');
    if (btn) btn.textContent = '⌨️ ' + i18n.t('chat.voice_web.press_key');
    function capture(e) {
      if (['Escape','Tab','Enter'].includes(e.key)) {
        document.removeEventListener('keydown', capture, true);
        refreshVoiceButtons();
        return;
      }
      e.preventDefault();
      e.stopPropagation();
      document.removeEventListener('keydown', capture, true);
      vcPttKey = e.code;
      localStorage.setItem('humanity-vc-ptt-key', vcPttKey);
      refreshVoiceButtons();
      if (typeof onDone === 'function') onDone(vcPttKey);
    }
    document.addEventListener('keydown', capture, true);
  };

  /** Returns the current PTT key code (for settings display). */
  window.getVcPttKey = function() { return vcPttKey; };

  function updateVoiceControlBar() {
    const bar = document.getElementById('voice-control-bar');
    if (!bar) return;
    if (window._currentRoomId && window._roomLocalStream) {
      const ch = (window._voiceChannels || []).find(c => String(c.id) === String(window._currentRoomId));
      const name = ch ? ch.name : i18n.t('chat.thread_web.unknown');
      // The room's name is whatever an admin typed, relayed as typed: escaped (BUG-331, it ran
      // markup here, and through safe-markup.js script, until 2026-11-20).
      document.getElementById('vc-bar-channel-name').innerHTML = hosIcon('speaker', 16) + ' ' + esc(i18n.t('chat.voice_web.connected_to', { name }));
      bar.classList.add('active');
    } else {
      bar.classList.remove('active');
      stopSpeakingDetection();
    }
  }

  // Speaking detection for local mic
  function startLocalSpeakingDetection() {
    if (!window._roomLocalStream) return;
    try {
      audioCtx = new (window.AudioContext || window.webkitAudioContext)();
      const source = audioCtx.createMediaStreamSource(window._roomLocalStream);
      localAnalyser = audioCtx.createAnalyser();
      localAnalyser.fftSize = 256;
      source.connect(localAnalyser);
      const dataArray = new Uint8Array(localAnalyser.frequencyBinCount);
      speakingPollInterval = setInterval(() => {
        if (!localAnalyser) return;
        localAnalyser.getByteFrequencyData(dataArray);
        const avg = dataArray.reduce((a, b) => a + b, 0) / dataArray.length;
        const speaking = avg > vcThreshold;
        vcSpeaking = speaking;
        applyTxGate();
        const el = document.querySelector(`.vr-participant[data-participant-key="${myKey}"]`);
        if (el) el.classList.toggle('speaking', speaking);
      }, 100);
    } catch (e) { console.warn('Speaking detection failed:', e); }
  }

  // Speaking detection for remote streams
  function startRemoteSpeakingDetection(peerKey, stream) {
    if (remoteAnalysers[peerKey]) return;
    try {
      if (!audioCtx) audioCtx = new (window.AudioContext || window.webkitAudioContext)();
      const source = audioCtx.createMediaStreamSource(stream);
      const analyser = audioCtx.createAnalyser();
      analyser.fftSize = 256;
      source.connect(analyser);
      const dataArray = new Uint8Array(analyser.frequencyBinCount);
      const interval = setInterval(() => {
        analyser.getByteFrequencyData(dataArray);
        const avg = dataArray.reduce((a, b) => a + b, 0) / dataArray.length;
        const speaking = avg > 20;
        const el = document.querySelector(`.vr-participant[data-participant-key="${peerKey}"]`);
        if (el) el.classList.toggle('speaking', speaking);
      }, 100);
      remoteAnalysers[peerKey] = { analyser, source, interval };
    } catch (e) { console.warn('Remote speaking detection failed:', e); }
  }

  function stopSpeakingDetection() {
    if (speakingPollInterval) { clearInterval(speakingPollInterval); speakingPollInterval = null; }
    localAnalyser = null;
    for (const [key, r] of Object.entries(remoteAnalysers)) {
      clearInterval(r.interval);
    }
    remoteAnalysers = {};
    if (audioCtx) { audioCtx.close().catch(() => {}); audioCtx = null; }
    // Remove speaking classes
    vcSpeaking = false;
    document.querySelectorAll('.vr-participant.speaking').forEach(el => el.classList.remove('speaking'));
  }

  // Patch setupRoomAudio to start speaking detection + update bar
  const _origSetupRoomAudio = setupRoomAudio;
  window.setupRoomAudio = async function() {
    await _origSetupRoomAudio();
    if (window._roomLocalStream) {
      startLocalSpeakingDetection();
      updateVoiceControlBar();
      // Reset mute state
      vcMuted = false;
      vcPttDown = false;
      vcSpeaking = false;
      const btn = document.getElementById('vc-mute-btn');
      if (btn) { btn.innerHTML = hosIcon('mic', 16); btn.classList.remove('vc-muted'); }
      refreshVoiceButtons();
      applyTxGate();
    }
  };

  // Patch cleanupRoomAudio to hide bar
  const _origCleanupRoomAudio = cleanupRoomAudio;
  window.cleanupRoomAudio = function() {
    stopSpeakingDetection();
    _origCleanupRoomAudio();
    updateVoiceControlBar();
  };

  // Patch connectToRoomPeer to add remote speaking detection + volume
  const _origConnectToRoomPeer = connectToRoomPeer;
  window.connectToRoomPeer = async function(peerKey, peerName, roomId, isCaller) {
    await _origConnectToRoomPeer(peerKey, peerName, roomId, isCaller);
    const pc = window._roomPeerConnections[peerKey];
    if (pc) {
      const origOnTrack = pc.ontrack;
      pc.ontrack = function(event) {
        if (origOnTrack) origOnTrack.call(this, event);
        // Apply volume to new audio elements
        setTimeout(() => {
          document.querySelectorAll('.room-remote-audio').forEach(el => { el.volume = vcVolume / 100; });
          // Start speaking detection for this remote stream
          if (event.streams[0]) startRemoteSpeakingDetection(peerKey, event.streams[0]);
        }, 100);
        // If this track is video, show it in the right sidebar peer viewer
        if (event.track && event.track.kind === 'video') {
          showPeerStreamViewer(peerKey, peerName || shortKey(peerKey), event.streams[0]);
        }
      };
    }
  };

  /** Show a peer's video feed in the right-sidebar viewer. */
  function showPeerStreamViewer(peerKey, peerName, stream) {
    const viewer = document.getElementById('peer-stream-viewer');
    const nameEl = document.getElementById('peer-stream-name');
    const videoEl = document.getElementById('peer-stream-video');
    if (!viewer || !videoEl) return;
    nameEl.textContent = peerName || shortKey(peerKey);
    videoEl.srcObject = stream;
    viewer.style.display = '';
    videoEl.play().catch(() => {});
  }

  /** Hide the peer stream viewer (called when the peer's video track ends or they leave). */
  function hidePeerStreamViewer() {
    const viewer = document.getElementById('peer-stream-viewer');
    const videoEl = document.getElementById('peer-stream-video');
    if (!viewer) return;
    viewer.style.display = 'none';
    if (videoEl) videoEl.srcObject = null;
  }
  window.hidePeerStreamViewer = hidePeerStreamViewer;

  // Patch renderServerList to update voice control bar
  const _origRenderServerList = window.renderServerList;
  window.renderServerList = function() {
    _origRenderServerList();
    updateVoiceControlBar();
  };

  // ── Channel Settings Cog ──
  let activeCogDropdown = null;

  document.addEventListener('click', function(e) {
    // Close any open cog dropdown
    if (activeCogDropdown && !e.target.closest('.cog-dropdown') && !e.target.closest('.channel-cog')) {
      activeCogDropdown.remove();
      activeCogDropdown = null;
    }

    const cog = e.target.closest('.channel-cog');
    if (!cog) return;
    e.stopPropagation();
    e.preventDefault();

    // Close existing
    if (activeCogDropdown) { activeCogDropdown.remove(); activeCogDropdown = null; }

    const type = cog.dataset.cogType;
    const id = cog.dataset.cogId;
    const name = cog.dataset.cogName;

    const dropdown = document.createElement('div');
    dropdown.className = 'cog-dropdown';

    if (type === 'text') {
      dropdown.innerHTML = `
        <div class="cog-item" data-cog-action="rename">✏️ ${esc(i18n.t('files.edit.rename'))}</div>
        <div class="cog-item danger" data-cog-action="delete">🗑️ ${esc(i18n.t('common.delete'))}</div>
      `;
      dropdown.addEventListener('click', async function(ev) {
        const item = ev.target.closest('.cog-item');
        if (!item) return;
        const action = item.dataset.cogAction;
        if (action === 'rename') {
          const newName = prompt(i18n.t('chat.channel_web.new_name'), name);
          if (newName && newName.trim() && newName.trim() !== name) {
            if (!ws || ws.readyState !== WebSocket.OPEN) {
              addNotice(i18n.t('chat.channel_web.retry_rename'), 'red', 8);
              return;
            }
            if (!beginChannelAdminCmd('rename')) return;
            addSystemMessage('⏳ ' + i18n.t('chat.channel_web.renaming', { from: name, to: newName.trim().toLowerCase() }));
            sendChatCommand('/channel-edit ' + name + ' name ' + newName.trim(), 'global').then(ok => { if (!ok) failChannelAdminCmd(i18n.t('chat.channel_web.rename_not_sent')); }).catch(console.error);
          }
        } else if (action === 'delete') {
          if (await holdConfirm(i18n.t('chat.channel_web.delete_confirm', { name }), { seconds: 3 })) {
            if (!ws || ws.readyState !== WebSocket.OPEN) {
              addNotice(i18n.t('chat.channel_web.retry_delete'), 'red', 8);
              return;
            }
            const normalized = String(name || '').trim().replace(/^#/, '').toLowerCase();
            if (!beginChannelAdminCmd('delete')) return;
            addSystemMessage('⏳ ' + i18n.t('chat.channel_web.deleting', { name: normalized }));
            // Route admin channel-management commands through #global for consistent server handling.
            sendChatCommand('/channel-delete ' + normalized, 'global').then(ok => { if (!ok) failChannelAdminCmd(i18n.t('chat.channel_web.delete_not_sent')); }).catch(console.error);
          }
        }
        dropdown.remove();
        activeCogDropdown = null;
      });
    } else if (type === 'voice') {
      dropdown.innerHTML = `
        <div class="cog-item" data-cog-action="rename">✏️ ${esc(i18n.t('files.edit.rename'))}</div>
        <div class="cog-item danger" data-cog-action="delete">🗑️ ${esc(i18n.t('common.delete'))}</div>
      `;
      dropdown.addEventListener('click', async function(ev) {
        const item = ev.target.closest('.cog-item');
        if (!item) return;
        const action = item.dataset.cogAction;
        if (action === 'rename') {
          const newName = prompt(i18n.t('chat.channel_web.new_voice_name'), name);
          if (newName && newName.trim() && newName.trim() !== name) {
            if (!ws || ws.readyState !== WebSocket.OPEN) {
              addNotice(i18n.t('chat.channel_web.retry_voice_rename'), 'red', 8);
              return;
            }
            // Never my recovery phrase (step F, chat-warnings.js).
            if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(newName, i18n.t('chat.channel_web.voice_not_renamed'))) return;
            ws.send(JSON.stringify({ type: 'voice_room', action: 'rename', room_id: String(id), room_name: newName.trim() }));
            addNotice(i18n.t('chat.channel_web.voice_rename_sent'), 'cyan', 4);
          }
        } else if (action === 'delete') {
          if (await holdConfirm(i18n.t('chat.channel_web.delete_voice_confirm', { name }), { seconds: 3 })) {
            if (!ws || ws.readyState !== WebSocket.OPEN) {
              addNotice(i18n.t('chat.channel_web.retry_voice_delete'), 'red', 8);
              return;
            }
            ws.send(JSON.stringify({ type: 'voice_room', action: 'delete', room_id: String(id) }));
            addNotice(i18n.t('chat.channel_web.voice_delete_sent'), 'cyan', 4);
          }
        }
        dropdown.remove();
        activeCogDropdown = null;
      });
    }

    cog.style.position = 'relative';
    cog.appendChild(dropdown);
    activeCogDropdown = dropdown;
  });
})();

// ── Unified Right Sidebar Presence Rendering ──

let allUsersSnapshot = [];

function toggleUnifiedSection(id) {
  const key = 'humanity-unified-right-collapsed';
  let state = {};
  try { state = JSON.parse(localStorage.getItem(key) || '{}') || {}; } catch (_) {}
  // A static section (the Studio, folded in its markup until pressed) starts as it is drawn, so
  // the first press opens it; a drawn one starts open.
  const drawn = document.querySelector(`.unified-section[data-usid="${CSS.escape(id)}"]`);
  const was = id in state ? !!state[id] : !!(drawn && drawn.classList.contains('collapsed'));
  state[id] = !was;
  localStorage.setItem(key, JSON.stringify(state));
  // Also toggle static HTML sections (e.g. #stream-studio-panel) that aren't
  // re-rendered by renderUnifiedRightSidebar. The triangle is sidebar.css's, from
  // the class; the header says open or closed to a screen reader.
  if (drawn) {
    drawn.classList.toggle('collapsed', !!state[id]);
    const btn = drawn.querySelector('.unified-header');
    if (btn) btn.setAttribute('aria-expanded', state[id] ? 'false' : 'true');
  }
  renderUnifiedRightSidebar();
}
window.toggleUnifiedSection = toggleUnifiedSection;

function toggleStreamVisibilityById(id) {
  if (!window.activeStreams || !window.activeStreams.has(id)) return;
  const s = window.activeStreams.get(id);
  s.hidden = !s.hidden;
  s.wrapper.style.display = s.hidden ? 'none' : '';
  renderUnifiedRightSidebar();
}
window.toggleStreamVisibilityById = toggleStreamVisibilityById;

function renderUnifiedRightSidebar() {
  const peerList = document.getElementById('peer-list');
  if (!peerList) return;

  const users = Array.isArray(allUsersSnapshot) ? allUsersSnapshot : [];
  const byKey = new Map(users.map(u => [u.public_key, u]));
  const active = window.activeStreams || new Map();

  // Map: publicKey → voiceChannelId (only for users actually in a VC participant list)
  const voiceMap = new Map();
  (window._voiceChannels || []).forEach(vc => {
    (vc.participants || []).forEach(p => {
      const pk = p.public_key || p.key;
      if (pk) voiceMap.set(pk, vc.id);
    });
  });

  // Map: publicKey → streamId (only actual peer streams)
  const streamMap = new Map();
  active.forEach((s, id) => { if (s.peerKey) streamMap.set(s.peerKey, id); });

  // Collapse state for top-level sections
  const colKey = 'humanity-unified-right-collapsed';
  let colState = {};
  try { colState = JSON.parse(localStorage.getItem(colKey) || '{}') || {}; } catch (_) {}

  const T = (k, vars) => (window.i18n ? i18n.t(k, vars) : k);

  // One person's row, as the desktop's right_panel.rs draw_user_row (2026-12-19, rung 2): their
  // presence dot (green online, amber away, red busy, muted offline), their name (muted when
  // offline or blocked), their role's letter (not among Friends: a role is one server's, and
  // follows are everyone's), LIVE while they say they are streaming, then which way the following
  // goes: both ways (friends), you follow them, or they follow you. Its title says the same as the
  // desktop's hover words. The website's own buttons after them, at the row's end: Message for a
  // friend, Join the voice room they are in, Watch their stream.
  function userRow(u, showCall) {
    const pk = u.public_key;
    const name = u.name || shortKey(pk);
    const presence = !u.online ? 'offline' : (u.status === 'away' ? 'away' : (u.status === 'busy' || u.status === 'dnd') ? 'busy' : 'online');
    const dot = `<span class="status-dot ${presence}" aria-hidden="true"></span>`;
    let badges = '';
    if (showCall) {
      badges += `<button class="ulist-icon" ${hosOn.attr('click', `openDmConversation(${hosArg(pk)},${hosArg(name)})`)} title="${esc(T('chat.composer_hint.dm', { name }))}">${hosIcon('chat', 16)}</button>`;
    }
    if (voiceMap.has(pk)) {
      const vcId = voiceMap.get(pk);
      const vc = (window._voiceChannels || []).find(c => String(c.id) === String(vcId));
      const vcName = vc ? vc.name : T('chat.voice_web.unnamed');
      badges += `<button class="ulist-icon" ${hosOn.attr('click', `joinVoiceRoom(${hosNum(vcId)})`)} title="${esc(T('chat.voice_web.join', { name: vcName }))}">${hosIcon('mic', 16)}</button>`;
    }
    if (streamMap.has(pk)) {
      const sid = streamMap.get(pk);
      const s = active.get(sid);
      badges += `<button class="ulist-icon" ${hosOn.attr('click', `toggleStreamVisibilityById(${hosArg(sid)})`)} title="${esc(T(s && !s.hidden ? 'chat.voice_web.hide_stream' : 'chat.voice_web.watch_stream'))}">📺</button>`;
    }
    const role = showCall ? '' : (typeof roleBadge === 'function' ? roleBadge(u.role) : '');
    const live = typeof streamingBadge === 'function' ? streamingBadge(u.streaming_live) : '';
    // Which way the following goes, as the desktop's painted arrows; none on my own row.
    const iFollow = pk !== myKey && ((typeof isFollowing === 'function' && isFollowing(pk)) || (typeof isFriend === 'function' && isFriend(pk)));
    const followsMe = pk !== myKey && typeof myFollowers !== 'undefined' && myFollowers.has(pk);
    const way = iFollow && followsMe ? 'both' : iFollow ? 'right' : followsMe ? 'left' : '';
    const follow = way ? `<span class="follow-way follow-${way}" aria-hidden="true">${hosIcon(way === 'both' ? 'arrow-both' : way === 'right' ? 'arrow-right' : 'arrow-left', 12)}</span>` : '';
    // Someone I blocked (step C): listed still, the name muted, so the menu on it can Unblock them.
    const blocked = typeof isBlockedKey === 'function' && isBlockedKey(pk);
    const tip = blocked ? T('chat.right_panel.blocked_tip')
      : way === 'both' ? T('chat.right_panel.friends_tip')
      : way === 'right' ? T('chat.right_panel.you_follow_tip')
      : way === 'left' ? T('chat.right_panel.follows_you_tip') : '';
    const cls = 'unified-row peer' + (presence === 'offline' ? ' offline' : '') + (blocked ? ' blocked' : '');
    return `<div class="${cls}" data-username="${esc(name)}" data-pubkey="${esc(pk)}"${tip ? ` title="${esc(tip)}"` : ''}>${dot}<span class="peer-name">${esc(name)}</span>${role}${live}${follow}${badges}</div>`;
  }

  // A section as the desktop's chat.rs section_header and the list under it: its name and count
  // (shown even at none), the triangle drawn by sidebar.css, online people first and then by name,
  // and when there is nobody the desktop's words for it.
  function section(id, title, userList, showCall, emptyKey) {
    const c = !!colState[id];
    const sorted = [...userList].sort((a, b) => (!!b.online - !!a.online) || (a.name || '').toLowerCase().localeCompare((b.name || '').toLowerCase()));
    const rows = sorted.map(u => userRow(u, showCall)).join('') || `<div class="people-empty">${esc(T(emptyKey))}</div>`;
    return `<div class="unified-section${c ? ' collapsed' : ''}" data-usid="${esc(id)}">
      <button class="unified-header" type="button" aria-expanded="${c ? 'false' : 'true'}" ${hosOn.attr('click', `toggleUnifiedSection(${hosArg(id)})`)}>${esc(title)}</button>
      <div class="unified-body">${rows}</div>
    </div>`;
  }

  const sections = [];

  // Web-native parity (Track W): match native's right rail exactly -
  //   • a Friends section (mutual follows), AND
  //   • a full server-member section listing EVERY connected member
  //     (native repeats friends here too; its count is the true total),
  //   • NO Groups section (native keeps Groups in the LEFT rail only).
  // Web previously de-duped across sections + added a Groups block, which
  // made the server count read low ("United-Humanity (1)" where native
  // showed "(3)") and diverged structurally. This aligns both.

  // ── Friends (mutual follows) ──────────────────────────────────────────────
  const friendUsers = users.filter(u => u.public_key !== myKey && isFriend(u.public_key));
  sections.push(section('friends', T('chat.right_panel.friends_section', { count: friendUsers.length }), friendUsers, true, 'chat.right_panel.no_friends'));

  // ── This server's members, every one connected, under the server's name as the rooms list
  // names it (the desktop's server_display_name: its address without the scheme) ─────
  const host = (typeof location !== 'undefined' && location.host) || 'united-humanity.us';
  sections.push(section('server-main', host + ' (' + users.length + ')', users, false, 'chat.right_panel.no_users'));
  peerList.innerHTML = sections.join('');
}

// What the right rail shows: the same Friends and members on every view (the desktop's right
// panel), redrawn when who is here, who I follow or who I blocked changes.
function renderPresenceSidebarForActiveContext() {
  renderUnifiedRightSidebar();
}

function addCallButtonsToPeerList() {
  const peerList = document.getElementById('peer-list');
  if (!peerList) return;
  peerList.querySelectorAll('.peer[data-pubkey]').forEach(el => {
    const pk = el.dataset.pubkey;
    const name = el.dataset.username;
    if (pk === myKey || (pk && pk.startsWith('bot_'))) return;
    // Only add to online users
    if (el.style.opacity === '0.5') return; // offline users have opacity 0.5
    // Check if already has call button
    if (el.querySelector('.call-btn')) return;
    const btn = document.createElement('button');
    btn.className = 'call-btn';
    btn.innerHTML = hosIcon('phone-call', 16);
    btn.title = i18n.t('chat.voice_web.call_person', { name });
    btn.onclick = (e) => {
      e.stopPropagation();
      startCall(pk, name);
    };
    el.appendChild(btn);
    if (window.hosEmoji) hosEmoji.parse(btn);
  });
}

// Add call buttons to user list and re-render presence sidebar
const _origUpdateUserList = updateUserList;
updateUserList = function(users) {
  allUsersSnapshot = Array.isArray(users) ? users : [];
  _origUpdateUserList(users);
  addCallButtonsToPeerList();
  renderPresenceSidebarForActiveContext();
  if (typeof renderStreamSidebar === 'function') renderStreamSidebar();
};
