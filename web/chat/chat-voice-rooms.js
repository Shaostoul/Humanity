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

/** What a person sees when a call cannot go through the server (10f, word for word). */
const CALLS_NEED_SERVER = 'Calls go through the server to keep your address private; this server is not set up for that yet.';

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

/** Say, in the call bar's status line and in the chat, that the server cannot carry the call. */
function sayCallsNeedServer() {
  sayCallLine(CALLS_NEED_SERVER);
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
  sayCallLine(callWord('calls.unreachable_line') || CALLS_NEED_SERVER);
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
  const name = prompt('Voice channel name:');
  if (!name || !name.trim()) return;
  // Never my recovery phrase (step F, chat-warnings.js).
  if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(name, 'The voice channel was not created.')) return;
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({ type: 'voice_room', action: 'create', room_name: name.trim() }));
  }
}

async function joinVoiceRoom(roomId) {
  if (window._currentRoomId) {
    addSystemMessage('Leave your current voice channel first.');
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
  if (!await holdConfirm('Delete this voice channel permanently?', { seconds: 3 })) return;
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
    addSystemMessage('⚠️ Microphone access denied.');
    leaveVoiceRoom();
    return;
  }
  addSystemMessage('🎧 Echo tip: headphones recommended for the clearest VOIP.');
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
        addSystemMessage('⚠️ Tap anywhere to unmute incoming audio (browser autoplay restriction).');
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
      addSystemMessage(`🔊 Voice connected to peer`);
      // Over a web connection to the server (the network blocks UDP): said once for the room.
      noteCallRoute(pc, 'room:' + id, null);
    } else if (pc.connectionState === 'failed') {
      pc.close();
      delete window._roomPeerConnections[peerKey];
      const audioEl = document.querySelector(`.room-remote-audio[data-peer-key="${peerKey}"]`);
      if (audioEl) audioEl.remove();
      // Never a direct retry: in the Private mode the connection is through the
      // server or not at all. Credentials came, so it is the network or the relay.
      if (relayAddresses === 0 && !direct) roomCannotConnect(true);
      else addSystemMessage('⚠️ Voice connection to a peer failed.');
    } else if (pc.connectionState === 'disconnected') {
      // Give it a moment, might recover
      setTimeout(() => {
        if (pc.connectionState === 'disconnected') {
          pc.close();
          delete window._roomPeerConnections[peerKey];
          const audioEl = document.querySelector(`.room-remote-audio[data-peer-key="${peerKey}"]`);
          if (audioEl) audioEl.remove();
        }
      }, 5000);
    }
  };
  pc.onicegatheringstatechange = () => {
    console.log(`Voice ICE gathering: ${pc.iceGatheringState}`);
    if (pc.iceGatheringState === 'complete' && relayAddresses === 0
        && window._roomPeerConnections[peerKey] === pc) {
      if (direct) sayCallsDirectOnly('room:' + id);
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
    // If we're in a room, connect to any new participants
    if (window._currentRoomId && window._roomLocalStream) {
      const ch = window._voiceChannels.find(c => String(c.id) === String(window._currentRoomId));
      if (ch) {
        for (const p of ch.participants) {
          if (p.public_key !== myKey && !window._roomPeerConnections[p.public_key]) {
            connectToRoomPeer(p.public_key, p.display_name, String(window._currentRoomId), true);
          }
        }
      } else {
        cleanupRoomAudio();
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
    // Someone is sending us an offer, create connection and answer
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
    .vr-btn { font-size:0.7rem; padding:var(--space-xs) var(--space-md); cursor:pointer; border-radius:var(--radius-sm); border:1px solid var(--border); background:var(--bg-input); color:var(--text-primary); }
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
    btn.title = vcMuted ? 'Unmute' : 'Mute';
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
    const modeBtn = document.getElementById('vc-mode-btn');
    const sqBtn = document.getElementById('vc-squelch-btn');
    const presetBtn = document.getElementById('vc-mic-preset-btn');
    if (modeBtn) {
      const MODE_INFO = {
        open: {
          label: '🗣️ Open',
          desc: 'Open Mic, your mic transmits continuously whenever you are unmuted.',
          detail: `Best for: quiet rooms, casual chat · Next: PTT [${pttKeyLabel()}]`
        },
        ptt: {
          label: hosIcon('mic', 14) + ` PTT [${pttKeyLabel()}]`,
          desc: `Push-to-Talk, hold ${pttKeyLabel()} to transmit. Mic is silent when the key is released.`,
          detail: 'Best for: noisy rooms, background audio, gaming · Next: VAD'
        },
        vad: {
          label: '🗣️ VAD',
          desc: 'Voice Activated, mic gates open automatically when your voice exceeds the noise threshold.',
          detail: 'Best for: hands-free use · Adjust threshold with Noise Gate · Next: Open'
        }
      };
      const mi = MODE_INFO[vcInputMode] || MODE_INFO.open;
      modeBtn.innerHTML = mi.label;
      modeBtn.setAttribute('data-tip-title', 'Input Mode, ' + mi.label.replace(/<svg[^>]*>.*?<\/svg>\s*/g, '').replace(/[🗣️🎙️]\s*/, ''));
      modeBtn.setAttribute('data-tip-desc', mi.desc);
      modeBtn.setAttribute('data-tip-detail', mi.detail);
    }
    if (sqBtn) {
      const gateOn = vcSquelch;
      sqBtn.innerHTML = gateOn ? hosIcon('block', 14) + ' Gate On' : hosIcon('block', 14) + ' Gate Off';
      sqBtn.setAttribute('data-tip-title', gateOn ? 'Noise Gate, On' : 'Noise Gate, Off');
      sqBtn.setAttribute('data-tip-desc', gateOn
        ? 'Gate is active, audio below the volume threshold is muted before it reaches others.'
        : 'Gate is off, all audio above the mic floor passes through (use with PTT or a quiet room).');
      sqBtn.setAttribute('data-tip-detail', 'Best for: suppressing keyboard clicks, mouse noise, breathing · Works alongside VAD mode');
    }
    if (presetBtn) {
      const p = localStorage.getItem('humanity-mic-preset') || 'clarity';
      const PRESET_INFO = {
        clarity: {
          label: '🎚️ Clarity',
          desc: 'Best for most calls. Removes background noise while keeping your volume natural, no pumping or over-compression.',
          detail: 'Echo cancel ✓ · Noise suppress ✓ · Auto-gain off · Next: Noise Block'
        },
        noise_block: {
          label: '🎚️ Noise Block',
          desc: 'Best for loud rooms (fans, keyboard, AC, café). Auto-adjusts your volume level and aggressively filters all background sound.',
          detail: 'Echo cancel ✓ · Noise suppress ✓ · Auto-gain ✓ · Next: Natural'
        },
        natural: {
          label: '🎚️ Natural',
          desc: 'Minimal processing, ideal for music, podcasting, or a quality mic in a quiet room. Captures your voice exactly as the mic hears it.',
          detail: 'Echo cancel ✓ · Noise suppress off · Auto-gain off · Use headphones to avoid echo · Next: Clarity'
        }
      };
      const info = PRESET_INFO[p] || PRESET_INFO.clarity;
      presetBtn.innerHTML = info.label;
      presetBtn.setAttribute('data-tip-title', 'Mic Preset, ' + info.label.replace(/<svg[^>]*>.*?<\/svg>\s*/g, '').replace('🎚️ ', ''));
      presetBtn.setAttribute('data-tip-desc', info.desc);
      presetBtn.setAttribute('data-tip-detail', info.detail);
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
    addSystemMessage('🎚️ Mic preset set to ' + next + '. Rejoin channel to fully apply capture constraints.');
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
    if (btn) btn.textContent = '⌨️ Press key…';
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
      const name = ch ? ch.name : 'Unknown';
      // The room's name is whatever an admin typed, relayed as typed: escaped (BUG-331, it ran
      // markup here, and through safe-markup.js script, until 2026-11-20).
      document.getElementById('vc-bar-channel-name').innerHTML = hosIcon('speaker', 16) + ' Connected to: ' + esc(name);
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
        <div class="cog-item" data-cog-action="rename">✏️ Rename</div>
        <div class="cog-item danger" data-cog-action="delete">🗑️ Delete</div>
      `;
      dropdown.addEventListener('click', async function(ev) {
        const item = ev.target.closest('.cog-item');
        if (!item) return;
        const action = item.dataset.cogAction;
        if (action === 'rename') {
          const newName = prompt('New channel name:', name);
          if (newName && newName.trim() && newName.trim() !== name) {
            if (!ws || ws.readyState !== WebSocket.OPEN) {
              addNotice('Not connected. Reconnect, then retry rename.', 'red', 8);
              return;
            }
            if (!beginChannelAdminCmd('rename')) return;
            addSystemMessage('⏳ Renaming #' + name + ' → #' + newName.trim().toLowerCase() + ' ...');
            sendChatCommand('/channel-edit ' + name + ' name ' + newName.trim(), 'global').then(ok => { if (!ok) failChannelAdminCmd('Rename command failed to send.'); }).catch(console.error);
          }
        } else if (action === 'delete') {
          if (await holdConfirm('Delete channel "' + name + '"? This cannot be undone.', { seconds: 3 })) {
            if (!ws || ws.readyState !== WebSocket.OPEN) {
              addNotice('Not connected. Reconnect, then retry delete.', 'red', 8);
              return;
            }
            const normalized = String(name || '').trim().replace(/^#/, '').toLowerCase();
            if (!beginChannelAdminCmd('delete')) return;
            addSystemMessage('⏳ Deleting #' + normalized + ' ...');
            // Route admin channel-management commands through #global for consistent server handling.
            sendChatCommand('/channel-delete ' + normalized, 'global').then(ok => { if (!ok) failChannelAdminCmd('Delete command failed to send.'); }).catch(console.error);
          }
        }
        dropdown.remove();
        activeCogDropdown = null;
      });
    } else if (type === 'voice') {
      dropdown.innerHTML = `
        <div class="cog-item" data-cog-action="rename">✏️ Rename</div>
        <div class="cog-item danger" data-cog-action="delete">🗑️ Delete</div>
      `;
      dropdown.addEventListener('click', async function(ev) {
        const item = ev.target.closest('.cog-item');
        if (!item) return;
        const action = item.dataset.cogAction;
        if (action === 'rename') {
          const newName = prompt('New voice channel name:', name);
          if (newName && newName.trim() && newName.trim() !== name) {
            if (!ws || ws.readyState !== WebSocket.OPEN) {
              addNotice('Not connected. Reconnect, then retry voice rename.', 'red', 8);
              return;
            }
            // Never my recovery phrase (step F, chat-warnings.js).
            if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(newName, 'The voice channel was not renamed.')) return;
            ws.send(JSON.stringify({ type: 'voice_room', action: 'rename', room_id: String(id), room_name: newName.trim() }));
            addNotice('Voice channel rename sent.', 'cyan', 4);
          }
        } else if (action === 'delete') {
          if (await holdConfirm('Delete voice channel "' + name + '"?', { seconds: 3 })) {
            if (!ws || ws.readyState !== WebSocket.OPEN) {
              addNotice('Not connected. Reconnect, then retry voice delete.', 'red', 8);
              return;
            }
            ws.send(JSON.stringify({ type: 'voice_room', action: 'delete', room_id: String(id) }));
            addNotice('Voice channel delete sent.', 'cyan', 4);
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
window.__UNIFIED_RIGHT_SIDEBAR__ = true;

function getActiveSidebarTabName() {
  const el = document.querySelector('#sidebar-tabs .sidebar-tab.active');
  return el ? el.getAttribute('data-tab') : 'servers';
}

function toggleUnifiedSection(id) {
  const key = 'humanity-unified-right-collapsed';
  let state = {};
  try { state = JSON.parse(localStorage.getItem(key) || '{}') || {}; } catch (_) {}
  state[id] = !state[id];
  localStorage.setItem(key, JSON.stringify(state));
  // Also toggle static HTML sections (e.g. #stream-studio-panel) that aren't
  // re-rendered by renderUnifiedRightSidebar.
  const staticEl = document.querySelector(`.unified-section[data-usid="${CSS.escape(id)}"]`);
  if (staticEl) {
    staticEl.classList.toggle('collapsed', !!state[id]);
    const btn = staticEl.querySelector('.unified-header');
    if (btn) {
      const title = btn.textContent.replace(/\s*[▾▸]\s*$/, '').trim();
      btn.textContent = title + ' ' + (state[id] ? '▸' : '▾');
    }
  }
  renderUnifiedRightSidebar();
}
window.toggleUnifiedSection = toggleUnifiedSection;

function toggleUnifiedSubSection(id) {
  const key = 'humanity-unified-right-sub-collapsed';
  let state = {};
  try { state = JSON.parse(localStorage.getItem(key) || '{}') || {}; } catch (_) {}
  state[id] = !state[id];
  localStorage.setItem(key, JSON.stringify(state));
  renderUnifiedRightSidebar();
}
window.toggleUnifiedSubSection = toggleUnifiedSubSection;

function toggleStreamVisibilityById(id) {
  if (!window.activeStreams || !window.activeStreams.has(id)) return;
  const s = window.activeStreams.get(id);
  s.hidden = !s.hidden;
  s.wrapper.style.display = s.hidden ? 'none' : '';
  renderUnifiedRightSidebar();
}
window.toggleStreamVisibilityById = toggleStreamVisibilityById;

function renderUnifiedSection(id, title, streamRows, voipRows, onlineRows, offlineRows, previewHtml) {
  const key = 'humanity-unified-right-collapsed';
  const subKey = 'humanity-unified-right-sub-collapsed';
  let state = {};
  let sub = {};
  try { state = JSON.parse(localStorage.getItem(key) || '{}') || {}; } catch (_) {}
  try { sub = JSON.parse(localStorage.getItem(subKey) || '{}') || {}; } catch (_) {}
  const collapsed = !!state[id];

  const sectionSub = (name, label, rowsArr, noneLabel, preview = '') => {
    const sid = `${id}:${name}`;
    const c = !!sub[sid];
    const summary = rowsArr.length ? `(${rowsArr.length})` : '(none)';
    const body = rowsArr.length ? rowsArr.join('') : `<div class="stream-empty"></div>`;
    return `<div class="unified-subblock${c ? ' collapsed' : ''}" data-subid="${esc(sid)}">
      <button class="unified-subhead-toggle" ${hosOn.attr('click', `toggleUnifiedSubSection(${hosArg(sid)})`)}>
        <span>${label} ${c ? '▸' : '▾'}</span>
        <span class="unified-subsummary">${summary}</span>
      </button>
      <div class="unified-subcontent">${preview}${body}</div>
    </div>`;
  };

  return `<div class="unified-section${collapsed ? ' collapsed' : ''}" data-usid="${esc(id)}">
    <button class="unified-header" ${hosOn.attr('click', `toggleUnifiedSection(${hosArg(id)})`)}>${esc(title)} ${collapsed ? '▸' : '▾'}</button>
    <div class="unified-body">
      ${sectionSub('streaming', 'Streaming', streamRows, 'No active streams', previewHtml || '')}
      ${sectionSub('voip', 'VOIP', voipRows, 'No active voice')}
      ${sectionSub('online', 'Online', onlineRows, 'No online users')}
      ${sectionSub('offline', 'Offline', offlineRows, 'No offline users')}
    </div>
  </div>`;
}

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

  // Build a single icon-row HTML for a user. isFriend controls whether chat icon shows.
  function userRow(u, showCall) {
    const pk = u.public_key;
    const name = u.name || shortKey(pk);
    const dot = u.online
      ? '<span class="status-dot online" title="Online"></span>'
      : '<span class="status-dot offline" title="Offline"></span>';
    let badges = '';
    if (showCall) {
      badges += `<button class="ulist-icon" ${hosOn.attr('click', `openDmConversation(${hosArg(pk)},${hosArg(name)})`)} title="Message ${esc(name)}">${hosIcon('chat', 16)}</button>`;
    }
    if (voiceMap.has(pk)) {
      const vcId = voiceMap.get(pk);
      const vc = (window._voiceChannels || []).find(c => String(c.id) === String(vcId));
      const vcName = vc ? esc(vc.name) : 'Voice';
      badges += `<button class="ulist-icon" ${hosOn.attr('click', `joinVoiceRoom(${hosNum(vcId)})`)} title="Join ${vcName}">${hosIcon('mic', 16)}</button>`;
    }
    if (streamMap.has(pk)) {
      const sid = streamMap.get(pk);
      const s = active.get(sid);
      badges += `<button class="ulist-icon" ${hosOn.attr('click', `toggleStreamVisibilityById(${hosArg(sid)})`)} title="${s && !s.hidden ? 'Hide stream' : 'Watch stream'}">📺</button>`;
    }
    // Role + streaming badges
    const role = typeof roleBadge === 'function' ? roleBadge(u.role) : '';
    const live = typeof streamingBadge === 'function' ? streamingBadge(u.streaming_live) : '';
    // Follow indicator
    const followed = typeof isFollowing === 'function' && isFollowing(pk) ? '<span class="role-badge" style="background:#555;color:#ccc" title="Following">F</span>' : '';
    // Someone I blocked (step C): dimmed, struck through and marked, still listed
    // so the menu on their name can Unblock them.
    const blocked = typeof isBlockedKey === 'function' && isBlockedKey(pk);
    const blockedStyle = blocked ? ' style="opacity:0.5;text-decoration:line-through"' : '';
    const blockedMark = blocked ? `<span class="block-indicator" title="Blocked" style="font-size:0.65rem;">${hosIcon('block', 14)}</span>` : '';
    return `<div class="unified-row peer" data-username="${esc(name)}" data-pubkey="${esc(pk)}"${blockedStyle}>${dot}<span class="peer-name">${esc(name)}</span>${role}${live}${followed}${blockedMark}${badges}</div>`;
  }

  // Build a collapsible section with a flat alphabetical user list
  function section(id, title, userList, showCall) {
    const c = !!colState[id];
    const sorted = [...userList].sort((a, b) => (a.name || '').localeCompare(b.name || ''));
    const rows = sorted.map(u => userRow(u, showCall)).join('') ||
      '<div class="stream-empty" style="padding:2px 4px;color:#555;font-size:0.78rem;">None</div>';
    const count = userList.length ? ` <span class="unified-subsummary">(${userList.length})</span>` : '';
    return `<div class="unified-section${c ? ' collapsed' : ''}" data-usid="${esc(id)}">
      <button class="unified-header" ${hosOn.attr('click', `toggleUnifiedSection(${hosArg(id)})`)}>${esc(title)}${count} ${c ? '▸' : '▾'}</button>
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
  sections.push(section('friends', 'Friends', friendUsers, true));

  // ── Server members, the full connected list (matches native's count) ─────
  sections.push(section('server-main', 'United-Humanity', users, false));

  peerList.innerHTML = sections.join('');
}

function renderPresenceSidebarForActiveContext() {
  const peerList = document.getElementById('peer-list');
  const usersHeader = document.querySelector('#right-sidebar h3');
  if (!peerList) return;

  if (window.__UNIFIED_RIGHT_SIDEBAR__) {
    if (usersHeader) usersHeader.textContent = 'People & Streams';
    renderUnifiedRightSidebar();
    return;
  }

  const tab = getActiveSidebarTabName();

  if (tab === 'servers') {
    if (usersHeader) usersHeader.textContent = 'Users';
    // Re-render normal global list from snapshot.
    if (Array.isArray(allUsersSnapshot) && allUsersSnapshot.length > 0) {
      _origUpdateUserList(allUsersSnapshot);
      addCallButtonsToPeerList();
      if (typeof updateFriendIndicators === 'function') updateFriendIndicators();
    }
    if (typeof applyCachedQualityBadges === 'function') setTimeout(applyCachedQualityBadges, 0);
    return;
  }

  if (tab === 'dms') {
    if (usersHeader) usersHeader.textContent = 'Friends (DM)';
    const byKey = new Map((allUsersSnapshot || []).map(u => [u.public_key, u]));
    const friendRows = (allUsersSnapshot || []).filter(u => u.public_key !== myKey && isFriend(u.public_key));
    if (friendRows.length === 0) {
      peerList.innerHTML = '<div style="font-size:0.75rem;color:var(--text-muted);padding:var(--space-sm);">No friends yet. Mutual follow is required for DMs.</div>';
      if (typeof applyCachedQualityBadges === 'function') setTimeout(applyCachedQualityBadges, 0);
      return;
    }
    const rows = friendRows.map(u => {
      const online = !!u.online;
      const dot = online ? hosIcon('dot-green', 10) : '⚫';
      const name = esc(u.name || shortKey(u.public_key));
      const dmConv = (dmConversations || []).find(c => c.partner_key === u.public_key);
      const unread = dmConv && dmConv.unread_count ? ` <span style="color:var(--accent);font-size:0.68rem;">(${dmConv.unread_count})</span>` : '';
      return `<div class="peer" data-pubkey="${esc(u.public_key)}" style="opacity:${online ? '1' : '0.65'}">${dot} ${name}${unread}</div>`;
    }).join('');
    peerList.innerHTML = `<div style="font-size:0.62rem;text-transform:uppercase;color:var(--text-muted);letter-spacing:0.08em;margin-bottom:var(--space-sm);">Friends</div>${rows}`;
    if (typeof applyCachedQualityBadges === 'function') setTimeout(applyCachedQualityBadges, 0);
    return;
  }

  if (tab === 'groups') {
    if (usersHeader) usersHeader.textContent = 'Group Members';
    if (!activeGroupId) {
      peerList.innerHTML = '<div style="font-size:0.75rem;color:var(--text-muted);padding:var(--space-sm);">Open a group to view members.</div>';
      if (typeof applyCachedQualityBadges === 'function') setTimeout(applyCachedQualityBadges, 0);
      return;
    }
    const g = (myGroups || []).find(x => x.id === activeGroupId);
    const gName = g ? esc(g.name) : 'Current Group';
    const members = groupMembersByGroup[activeGroupId] || [];
    const byKey = new Map((allUsersSnapshot || []).map(u => [u.public_key, u]));
    if (members.length === 0) {
      peerList.innerHTML = `<div style="font-size:0.75rem;color:var(--text-muted);padding:var(--space-sm);">Loading members for <b>${gName}</b>...</div>`;
      if (typeof applyCachedQualityBadges === 'function') setTimeout(applyCachedQualityBadges, 0);
      return;
    }
    const rows = members.map(m => {
      const u = byKey.get(m.key);
      const online = !!(u && u.online);
      const dot = online ? hosIcon('dot-green', 10) : '⚫';
      const name = esc((u && u.name) ? u.name : shortKey(m.key));
      const role = m.role ? ` <span style="font-size:0.64rem;color:var(--text-muted);">(${esc(m.role)})</span>` : '';
      return `<div class="peer" data-pubkey="${esc(m.key)}" style="opacity:${online ? '1' : '0.65'}">${dot} ${name}${role}</div>`;
    }).join('');
    peerList.innerHTML = `<div style="font-size:0.62rem;text-transform:uppercase;color:var(--text-muted);letter-spacing:0.08em;margin-bottom:var(--space-sm);">${gName} (${members.length})</div>${rows}`;
    if (typeof applyCachedQualityBadges === 'function') setTimeout(applyCachedQualityBadges, 0);
    return;
  }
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
    btn.title = `Call ${name}`;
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
