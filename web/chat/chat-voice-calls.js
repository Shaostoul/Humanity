// ── chat-voice-calls.js ───────────────────────────────────────────────────
// 1-on-1 voice/video calls: call initiation, acceptance, rejection,
// call UI (ringing, in-call controls), call state management,
// a call's life across a lost chat connection.
//
// Depends on: chat-voice-rooms.js (requestCallCredentials, relayOnlyRtcConfig,
//   sayCallsNeedServer, sayCallsUnreachable, noteCallRoute, getMicConstraints), app.js (ws, myKey,
//   addSystemMessage, esc, hosIcon, resolveSenderName, openSocket), and, when
//   loaded, chat-notify.js (HosChatNotify.ring / ringEnded: a ring's notice, rung 3)
//
// A call connects only through the server (step E, 2026-10-09,
// docs/design/blocking-and-safe-mode.md 10f): once it is accepted, each side
// asks the relay for `call_credentials` for this call and builds its peer
// connection from exactly the reply, relay only, so the other person sees the
// server's address and never yours. No credentials: the call ends and the call
// bar says why; there is no direct fallback. That is the Private mode, the
// default; a person who chose Direct (10p) offers their own address too, and
// connects device to device where it can when the server cannot relay.
//
// A connection that worked and was lost does not end the call (2026-12-22): the
// call bar says so and one of the two makes a new one (callConnectionLost), for
// up to CALL_GIVE_UP_MS. Nor does a lost chat connection, which their signals
// ride: on the next one each says `resume`, and the server, which knows no calls
// after a restart, opens the call again once both have (relay handlers/reach.rs
// resume_call). The desktop app does the same (src/engine/call_again.rs).
// ─────────────────────────────────────────────────────────────────────────

// ── Voice Call / WebRTC (1-on-1 DM calls) ──
let callState = 'idle'; // idle | ringing-out | ringing-in | in-call
let callPeerKey = null;
let callPeerName = '';
let peerConnection = null;
let pendingIceCandidates = []; // Buffer ICE candidates arriving before PC is ready
let remoteDescriptionSet = false; // Track whether remote description has been set
let localStream = null;
let callTimerInterval = null;
let callStartTime = null;
// The person's Mute for this call: theirs from the moment the call bar shows, the microphone open
// or not yet (BUG-459), and back to off when the call ends.
let isMuted = false;
// The outgoing ring's 30 s wait, and which ring it belongs to (BUG-458): a wait is cleared when its
// ring is answered or ends, and one that fires late does nothing to a later ring.
let ringTimer = null;
let ringSeq = 0;
// This call's credentials request: { peer, promise }. Asked once per call, by
// the callee as it accepts and by the caller as the accept arrives.
let callCredentials = null;
// How long a call whose connection was lost is given to connect again (the desktop app's
// src/engine/call_again.rs GIVE_UP).
const CALL_GIVE_UP_MS = 30000;
// This call's lost connection: { giveUp, dial } (two timers), or null while nothing is lost.
let callLost = null;
// This call has been connected: what it loses is made again. One that never was ends instead.
let callWorked = false;
// The chat connection was lost in this call, and the server has not yet said the call is open on a new
// one: nothing sent now would reach the other side.
let callAway = false;
// Counts the connections this page has set out to make, so one overtaken by a newer one stops.
let callDial = 0;
// When this page last sent an offer: one unanswered for longer than this has reached nobody (the desktop
// app's src/net/webrtc.rs QUIET_FOR).
let callOfferedAt = 0;
const CALL_OFFER_STANDS_MS = 7000;

/** The credentials for the call with `peerKey` (chat-voice-rooms.js requestCallCredentials). */
async function callCredentialsFor(peerKey) {
  const asked = callCredentials && callCredentials.peer === peerKey ? callCredentials : null;
  if (asked) {
    const creds = await asked.promise;
    // They last an hour: a connection made again later in a long call asks for new ones.
    if (!creds || !(creds.expiresAt < Date.now() + 60000) || callCredentials !== asked) return creds;
  }
  const mine = { peer: peerKey, promise: requestCallCredentials({ call: peerKey }) };
  callCredentials = mine;
  return mine.promise;
}

/** Let go of the call's connection; the call, and the microphone with it, stay. */
function dropCallConnection() {
  const pc = peerConnection;
  peerConnection = null;
  pendingIceCandidates = [];
  remoteDescriptionSet = false;
  if (pc) pc.close();
}

/** The call has lost its connection: the bar says so, and it has CALL_GIVE_UP_MS to get another. */
function waitForCall() {
  dropCallConnection();
  if (!callLost) callLost = { giveUp: setTimeout(endLostCall, CALL_GIVE_UP_MS), dial: 0 };
  clearTimeout(callLost.dial);
  showCallRoute(i18n.t('calls.connecting_again'));
}

/**
 * The call's connection worked and is gone, or a new one made in its place came to nothing: the two
 * connect again. The smaller key dials at once and the other only if that did not reach it
 * (chat-voice-rooms.js redialRoomPeer), so the two do not dial together. Until 2026-12-22 the first
 * drop ended the call.
 */
function callConnectionLost(pc) {
  if (peerConnection !== pc || callState !== 'in-call') return;
  const first = !callLost;
  waitForCall();
  dialAgain(first);
}

/** Set the wait after which this side makes the lost connection again; `now`: the first try. */
function dialAgain(now) {
  clearTimeout(callLost.dial);
  callLost.dial = setTimeout(() => { if (!peerConnection && !callAway) createAndSendOffer(); }, now && myKey < callPeerKey ? 0 : 8000);
}

/** Signed in on a new chat connection, in a call: say that it is still going. */
function resumeCall() {
  if (callState !== 'in-call') return;
  callCredentials = null; // a server that restarted takes none of the old ones
  ws.send(JSON.stringify({ type: 'voice_call', from: myKey, to: callPeerKey, action: 'resume' }));
}
if (window.hos && typeof hos.on === 'function') hos.on('socket-identified', resumeCall);

/** The server's word that this call is open: a connection lost meanwhile is made again now. */
function callResumed() {
  callAway = false;
  if (!callLost) return;
  waitForCall(); // an offer already sent may have reached nobody
  dialAgain(true);
}

/** The call is connected again, or over: nothing is being waited for. */
function callFound() {
  if (!callLost) return;
  clearTimeout(callLost.giveUp);
  clearTimeout(callLost.dial);
  callLost = null;
  showCallRoute(null);
}

/** Nothing connected in CALL_GIVE_UP_MS: the call is over, and both sides are told. */
function endLostCall() {
  const name = callPeerName;
  hangupCall();
  addSystemMessage(i18n.t('calls.ended_disconnected', { name: shownName(name) }));
}

/**
 * The call cannot go through the server: end it (telling the other side) and say why. `unreachable`:
 * the credentials came but the relay gave no address by any route, so it is the network or the
 * relay, not the server's setup (2026-12-08).
 */
function callCannotConnect(unreachable) {
  hangupCall();
  if (unreachable) sayCallsUnreachable();
  else sayCallsNeedServer();
}

/** The call bar's line saying the call goes through the server over a web connection, or none. */
function showCallRoute(line) {
  const el = document.getElementById('call-route-line');
  if (!el) return;
  el.textContent = line || '';
  el.hidden = !line;
}

function startCall(targetKey, targetName) {
  if (callState !== 'idle') {
    addSystemMessage(i18n.t('chat.call_web.busy'));
    return;
  }
  if (!ws || ws.readyState !== WebSocket.OPEN) return;

  callState = 'ringing-out';
  callPeerKey = targetKey;
  callPeerName = targetName;

  const ring = { type: 'voice_call', from: myKey, to: targetKey, action: 'ring' };
  // The callee's friendship pass, when we hold one (passes v2, chat-social.js).
  const pass = typeof friendPassFor === 'function' ? friendPassFor(targetKey) : null;
  if (pass) ring.friend_cert = pass;
  ws.send(JSON.stringify(ring));

  // Show ringing status
  document.getElementById('ringing-status').innerHTML = hosIcon('phone-call', 16) + ' ' + esc(i18n.t('chat.call_web.calling', { name: targetName }));
  document.getElementById('ringing-status').classList.add('active');

  // Auto-cancel after 30s: this ring only. Before 2026-12-03 nothing cleared the wait and it asked
  // only "is a ring going out?", so the wait of a call made 30 s ago ended whichever ring was going
  // out now (BUG-458).
  stopRingWait();
  const thisRing = ++ringSeq;
  ringTimer = setTimeout(() => {
    if (thisRing !== ringSeq) return; // an earlier ring's wait
    ringTimer = null;
    if (callState === 'ringing-out' && callPeerKey === targetKey) {
      hangupCall();
      addSystemMessage(i18n.t('chat.call_web.no_answer', { name: shownName(targetName) }));
    }
  }, 30000);
}

/** The outgoing ring was answered or ended: its 30 s wait goes with it. */
function stopRingWait() {
  ringSeq++;
  if (ringTimer) { clearTimeout(ringTimer); ringTimer = null; }
}

function acceptIncomingCall() {
  if (callState !== 'ringing-in') return;
  callState = 'in-call';
  if (window.HosChatNotify) HosChatNotify.ringEnded(); // answered: the ring and its notice stop
  document.getElementById('incoming-call-overlay').classList.remove('open');

  ws.send(JSON.stringify({
    type: 'voice_call',
    from: myKey,
    to: callPeerKey,
    action: 'accept'
  }));
  // Ask for this call's credentials now (the relay opened the call at the ring),
  // so they are usually here by the time the caller's offer is.
  callCredentialsFor(callPeerKey);

  // Callee waits for the offer from caller
  showCallBar();
}

function rejectIncomingCall() {
  if (callState !== 'ringing-in') return;
  document.getElementById('incoming-call-overlay').classList.remove('open');

  ws.send(JSON.stringify({
    type: 'voice_call',
    from: myKey,
    to: callPeerKey,
    action: 'reject'
  }));

  resetCallState();
}

function hangupCall() {
  if (callState === 'idle') return;

  if (ws && ws.readyState === WebSocket.OPEN && callPeerKey) {
    ws.send(JSON.stringify({
      type: 'voice_call',
      from: myKey,
      to: callPeerKey,
      action: 'hangup'
    }));
  }

  cleanupCall();
}

function cleanupCall() {
  dropCallConnection();
  if (localStream) {
    localStream.getTracks().forEach(t => t.stop());
    localStream = null;
  }
  resetCallState();
}

function resetCallState() {
  // However the ring ended (declined, the caller's hang-up, a disconnect): its notice goes.
  if (window.HosChatNotify) HosChatNotify.ringEnded();
  stopRingWait();
  callFound();
  callState = 'idle';
  callPeerKey = null;
  callPeerName = '';
  callCredentials = null;
  callWorked = false;
  callAway = false;
  // The next call says again that it goes device to device, if it does (10p).
  if (typeof callsToldDirect !== 'undefined') {
    for (const k of Array.from(callsToldDirect)) if (k.startsWith('call:')) callsToldDirect.delete(k);
  }
  // And that it goes over a web connection, if it does (2026-12-08).
  if (typeof callsToldWebRoute !== 'undefined') {
    for (const k of Array.from(callsToldWebRoute)) if (k.startsWith('call:')) callsToldWebRoute.delete(k);
  }
  showCallRoute(null);
  isMuted = false;
  if (callTimerInterval) { clearInterval(callTimerInterval); callTimerInterval = null; }
  callStartTime = null;
  document.getElementById('call-bar').classList.remove('active');
  document.getElementById('ringing-status').classList.remove('active');
  document.getElementById('incoming-call-overlay').classList.remove('open');
  showCallMute();
}

function showCallBar() {
  if (callStartTime) return; // up already: the call is connecting again
  document.getElementById('call-peer-name').textContent = i18n.t('chat.modals.in_call', { name: callPeerName });
  document.getElementById('call-bar').classList.add('active');
  document.getElementById('ringing-status').classList.remove('active');
  callStartTime = Date.now();
  callTimerInterval = setInterval(updateCallTimer, 1000);
}

function updateCallTimer() {
  if (!callStartTime) return;
  const elapsed = Math.floor((Date.now() - callStartTime) / 1000);
  const m = Math.floor(elapsed / 60).toString().padStart(2, '0');
  const s = (elapsed % 60).toString().padStart(2, '0');
  document.getElementById('call-timer').textContent = `${m}:${s}`;
}

/**
 * The call bar's Mute. It is the person's choice for this call from the moment the bar shows:
 * pressed before the microphone is open (the bar shows when a call is accepted, before the
 * caller's offer has come), it is kept and the microphone opens muted. Before 2026-12-03 it
 * returned without doing or showing anything until the microphone was open (BUG-459).
 */
function toggleMute() {
  if (callState !== 'in-call') return;
  isMuted = !isMuted;
  applyCallMute();
}

/**
 * The audio tracks this call sends: the ones on the call's own peer connection (what the other
 * person hears, whatever `localStream` holds) and the microphone stream's.
 */
function callAudioTracks() {
  const tracks = new Set();
  if (peerConnection && typeof peerConnection.getSenders === 'function') {
    peerConnection.getSenders().forEach(s => { if (s.track && s.track.kind === 'audio') tracks.add(s.track); });
  }
  if (localStream) localStream.getAudioTracks().forEach(t => tracks.add(t));
  return Array.from(tracks);
}

/** Make the call's microphone match the person's Mute, and show it. */
function applyCallMute() {
  callAudioTracks().forEach(t => { t.enabled = !isMuted; });
  showCallMute();
}

/** The Mute button and the bar's "Your microphone is muted" line (the desktop app's call bar has the same line). */
function showCallMute() {
  const btn = document.getElementById('mute-btn');
  if (btn) {
    btn.classList.toggle('muted', isMuted);
    btn.setAttribute('aria-pressed', isMuted ? 'true' : 'false');
    btn.innerHTML = hosIcon('mic', 16) + ' ' + esc(i18n.t(isMuted ? 'chat.modals.call_unmute' : 'chat.modals.call_mute'));
  }
  const line = document.getElementById('call-muted-line');
  if (line) {
    if (isMuted && window.i18n && typeof i18n.t === 'function') line.textContent = i18n.t('calls.muted_line');
    line.hidden = !isMuted;
  }
}

async function setupPeerConnection(isCaller) {
  // Private (step E): this call's credentials, or no connection. A Direct mode
  // (10p, chat-voice-rooms.js callRtcConfig) connects device to device where it
  // can without them.
  const peer = callPeerKey;
  const dial = ++callDial;
  // Ended while waiting, or a newer connection is being made (they dialled, or dialled again).
  const overtaken = () => callState !== 'in-call' || callPeerKey !== peer || callDial !== dial;
  const creds = await callCredentialsFor(peer);
  if (overtaken()) return false;
  const config = await callRtcConfig(creds);
  if (overtaken()) return false;
  if (!config) {
    if (callLost) {
      callCredentials = null; // asked for again with the next try
      dialAgain(false);
    } else callCannotConnect();
    return false;
  }
  const direct = config.iceTransportPolicy !== 'relay';
  if (direct && !creds) sayCallsDirectOnly('call:' + peer);
  const pc = new RTCPeerConnection(config);
  peerConnection = pc;
  // Addresses the forwarder gave this connection. None by the end of gathering
  // means the server's call port did not answer: in the Private mode no
  // connection can form; in a Direct one it may still, device to device.
  let relayAddresses = 0;

  // Get microphone. It becomes the call's (`localStream`) only once it is known that this call
  // is still the one going: a microphone that opened late, for a call that had ended, used to be
  // written over the NEXT call's and then cleared, after which Mute found nothing to mute and
  // hanging up left the microphone on (BUG-459).
  // A call connecting again still has the one it was using.
  let stream = localStream;
  if (!stream) try {
    stream = await navigator.mediaDevices.getUserMedia({ audio: getMicConstraints(), video: false });
  } catch (e) {
    if (peerConnection !== pc) return false; // that call ended meanwhile: nothing of this one's to end
    addSystemMessage('⚠️ ' + i18n.t('chat.call_web.mic_denied'));
    hangupCall();
    return false;
  }
  if (peerConnection !== pc) {
    // The call ended while the microphone was being asked for.
    if (stream !== localStream) stream.getTracks().forEach(t => t.stop());
    return false;
  }
  localStream = stream;
  stream.getTracks().forEach(t => pc.addTrack(t, stream));
  // Muted before the microphone opened: it opens muted.
  applyCallMute();

  // Play remote audio
  peerConnection.ontrack = (event) => {
    const audio = new Audio();
    audio.srcObject = event.streams[0];
    audio.autoplay = true;
    audio.playsInline = true;
    audio.id = 'remote-audio';
    // Remove old one if any
    const old = document.getElementById('remote-audio');
    if (old) old.remove();
    document.body.appendChild(audio);
    const pp = audio.play();
    if (pp) pp.catch(() => {
      addSystemMessage('⚠️ ' + i18n.t('chat.call_web.tap_to_hear'));
      const resume = () => { audio.play().catch(()=>{}); document.removeEventListener('click', resume); document.removeEventListener('touchstart', resume); };
      document.addEventListener('click', resume, { once: true });
      document.addEventListener('touchstart', resume, { once: true });
    });
  };

  // ICE candidates → send to peer
  peerConnection.onicecandidate = (event) => {
    // Only a relayed address counts: in a Direct mode this device's own come too.
    if (event.candidate && (!direct || window.HosCallConnection.isRelayCandidate(event.candidate))) relayAddresses++;
    if (event.candidate) sendCallSignal('ice', event.candidate.toJSON());
  };

  peerConnection.onicegatheringstatechange = () => {
    if (pc.iceGatheringState === 'complete' && relayAddresses === 0 && peerConnection === pc) {
      if (direct) directSearchEnded(pc, 'call:' + peer);
      else if (callLost) callConnectionLost(pc); // the network is not back yet: once more in a while
      else callCannotConnect(true); // credentials came: the network or the relay, not the setup
    }
  };

  peerConnection.onconnectionstatechange = () => {
    if (peerConnection !== pc) return; // let go of
    if (pc.connectionState === 'connected') {
      callWorked = true;
      callFound();
      // Over a web connection to the server (the network blocks UDP): the call bar says so.
      noteCallRoute(pc, 'call:' + peer, (line) => { if (peerConnection === pc) showCallRoute(line); });
    } else if (pc.connectionState === 'failed') {
      // Never a direct retry: in the Private mode the call is through the
      // server or not at all.
      if (callWorked) callConnectionLost(pc);
      else if (relayAddresses === 0 && !direct) callCannotConnect(true);
      else {
        addSystemMessage(i18n.t('chat.call_web.disconnected'));
        hangupCall(); // the other side is told, rather than left waiting
      }
    } else if (pc.connectionState === 'disconnected') {
      // Give it a moment, it often comes back by itself (as a voice room's does).
      setTimeout(() => { if (pc.connectionState === 'disconnected') callConnectionLost(pc); }, 5000);
    }
  };

  return true;
}

/** One of the call's signals to the other side. None goes while the chat connection is away. */
function sendCallSignal(signalType, data) {
  if (!ws || ws.readyState !== WebSocket.OPEN) return;
  ws.send(JSON.stringify({ type: 'webrtc_signal', from: myKey, to: callPeerKey, signal_type: signalType, data }));
}

async function createAndSendOffer() {
  if (!await setupPeerConnection(true)) return;
  const pc = peerConnection;
  const offer = await pc.createOffer();
  await pc.setLocalDescription(offer);
  if (peerConnection !== pc) return; // ended, or theirs came first
  callOfferedAt = Date.now();
  sendCallSignal('offer', offer);
  showCallBar();
}

async function handleOffer(data) {
  if (peerConnection || callLost) {
    // They lost this call's connection and dial again: theirs takes the place of ours, which may not
    // have noticed yet. When both dialled at once, the smaller key's stands.
    const mineStands = callLost && peerConnection && peerConnection.signalingState === 'have-local-offer' && Date.now() - callOfferedAt < CALL_OFFER_STANDS_MS;
    if (mineStands && myKey < callPeerKey) return;
    waitForCall();
  }
  if (!await setupPeerConnection(false)) return;
  const pc = peerConnection;
  await pc.setRemoteDescription(new RTCSessionDescription(data));
  if (peerConnection !== pc) return; // ended, or a newer offer came
  remoteDescriptionSet = true;
  await flushPendingIceCandidates();
  const answer = await pc.createAnswer();
  await pc.setLocalDescription(answer);
  if (peerConnection !== pc) return;
  sendCallSignal('answer', answer);
}

async function handleAnswer(data) {
  if (peerConnection) {
    await peerConnection.setRemoteDescription(new RTCSessionDescription(data));
    remoteDescriptionSet = true;
    await flushPendingIceCandidates();
  }
}

async function handleIceCandidate(data) {
  if (peerConnection && remoteDescriptionSet) {
    try {
      await peerConnection.addIceCandidate(new RTCIceCandidate(data));
    } catch (e) {
      console.warn('ICE candidate error:', e);
    }
  } else {
    // Buffer candidates until PC + remote description are ready
    pendingIceCandidates.push(data);
  }
}

async function flushPendingIceCandidates() {
  if (!peerConnection) return;
  const candidates = pendingIceCandidates.splice(0);
  for (const data of candidates) {
    try {
      await peerConnection.addIceCandidate(new RTCIceCandidate(data));
    } catch (e) {
      console.warn('ICE candidate error (buffered):', e);
    }
  }
}

// Handle voice_call and webrtc_signal messages
const _origHandleMessage3 = handleMessage;
handleMessage = function(msg) {
  if (msg.type === 'voice_call') {
    handleVoiceCallMessage(msg);
    return;
  }
  if (msg.type === 'webrtc_signal') {
    handleWebrtcSignalMessage(msg);
    return;
  }
  _origHandleMessage3(msg);
};

/** Is this caller someone I blocked (app.js isBlockedKey, step C)? */
function callerBlocked(key) {
  return typeof isBlockedKey === 'function' && isBlockedKey(key);
}

/**
 * Would my own "who can reach me" setting for calls let `key` ring me (10c)?
 * The relay checks before it passes a ring on; this app checks again, so a
 * ring that an older or misconfigured server passes on anyway is ignored the
 * way a blocked caller's is. Until my settings and passes are loaded the
 * relay's check stands (the desktop app's engine/call_relay.rs on_ring).
 */
function callerAllowed(key) {
  if (typeof reachAllowsFrom !== 'function' || typeof reachStore !== 'function' || !reachStore()) return true;
  return reachAllowsFrom(key, 'call');
}

/** A ring nobody is told about: from someone I blocked, or someone my call setting refuses. */
function ringIgnored(key) {
  return callerBlocked(key) || !callerAllowed(key);
}

function handleVoiceCallMessage(msg) {
  // A ring from someone I blocked, or from someone my call setting refuses, is
  // ignored without a word: no screen, no chime, and no "reject" back, which
  // would tell them I am online (step C, docs/design/blocking-and-safe-mode.md
  // 4.7). It rings out on their side.
  if (msg.action === 'ring' && ringIgnored(msg.from)) return;
  const fromName = resolveSenderName(msg.from_name, msg.from);
  switch (msg.action) {
    case 'ring':
      if (callState !== 'idle') {
        // Busy: nothing goes back, and it rings out on the caller's side, the way a blocked
        // caller's ring does. An automatic "reject" used to go back, which told a caller who
        // cannot see us online (hidden status) that we were there after all (BUG-177,
        // 2026-10-10; the desktop app's engine/call_relay.rs `on_ring` does the same).
        addSystemMessage(i18n.t('chat.call_web.missed_busy', { name: shownName(fromName) }));
        return;
      }
      callState = 'ringing-in';
      callPeerKey = msg.from;
      callPeerName = fromName;
      document.getElementById('incoming-caller-name').textContent = fromName;
      document.getElementById('incoming-call-overlay').classList.add('open');
      // The call's notice and its ring, through THE rule (notifications rung 3): quiet hours hold it
      // unless the caller is on the always-allow list; the ringing screen shows either way.
      if (window.HosChatNotify) {
        const canShow = ('Notification' in window) && Notification.permission === 'granted';
        HosChatNotify.ring(msg.from, fromName, typeof windowFocused === 'undefined' ? !document.hidden : windowFocused, canShow);
      }
      break;
    case 'accept':
      if (callState === 'ringing-out' && msg.from === callPeerKey) {
        callState = 'in-call';
        stopRingWait(); // answered: the 30 s wait is over
        // Caller creates the offer
        createAndSendOffer();
      }
      break;
    case 'offline':
      // The server's answer to a ring for someone not connected who does not hide their presence
      // (BUG-456, 2026-12-01): the ring ends at once, in plain words, instead of 30 s of "calling".
      if (callState === 'ringing-out' && msg.from === callPeerKey) {
        if (window.i18n && typeof i18n.t === 'function') addSystemMessage(i18n.t('calls.not_online', { name: shownName(callPeerName) }));
        resetCallState();
      }
      break;
    case 'reject':
      if ((callState === 'ringing-out') && msg.from === callPeerKey) {
        addSystemMessage(i18n.t('chat.call_web.rejected', { name: shownName(callPeerName) }));
        resetCallState();
      }
      break;
    case 'resume':
      if (callState === 'in-call' && msg.from === callPeerKey) callResumed();
      break;
    case 'hangup':
      if (msg.from === callPeerKey) {
        addSystemMessage(i18n.t('chat.call_web.hung_up', { name: shownName(callPeerName) }));
        cleanupCall();
      }
      break;
  }
}

function handleWebrtcSignalMessage(msg) {
  // Device-to-device big files (2026-10-11, chat-file-transfer.js): the connection for a file I
  // offered someone, or accepted from them, is handled there; it answers only for a transfer it has.
  if (typeof fileTransferSignal === 'function' && fileTransferSignal(msg)) return;
  // DataChannel P2P signals are handled by chat-p2p.js; route them there first.
  // handleDCOffer answers only your own devices (mayAnswerDirectOffer): a direct
  // link to anyone else would show them your address (step E).
  if (msg.signal_type === 'dc_offer')  { handleDCOffer(msg);  return; }
  if (msg.signal_type === 'dc_answer') { handleDCAnswer(msg); return; }
  if (msg.signal_type === 'dc_ice')    { handleDCIce(msg);    return; }

  // Voice/video signals count only from the call peer, and only once the call
  // was accepted (2026-10-09). Before, they were taken from anyone who was just
  // RINGING you: a modified client could ring and then send an offer straight
  // away, and handleOffer turned the microphone on and answered while the
  // incoming-call screen was still asking, which gave the caller your network
  // address and, where the browser already had microphone permission, your
  // voice, without Accept ever being pressed. In both shipped clients (web and
  // native) the caller sends its offer only after the accept, when both sides
  // are already 'in-call', so a real call is unchanged.
  // Test: scripts/tests/p2p-direct-offers.test.js
  if (callState !== 'in-call' || msg.from !== callPeerKey) return;
  switch (msg.signal_type) {
    case 'offer':  handleOffer(msg.data);        break;
    case 'answer': handleAnswer(msg.data);       break;
    case 'ice':    handleIceCandidate(msg.data); break;
  }
}

// Leaving the page ends the call: the other side is told, rather than left waiting for it to connect
// again.
window.addEventListener('pagehide', () => { if (callState !== 'idle') hangupCall(); });

// The chat connection is gone: a call that has been connected goes on without it (resumeCall says so on
// the next one); a ring, and a call still connecting for the first time, end with it.
const _origOpenSocket = openSocket;
openSocket = function() {
  _origOpenSocket();
  const currentWs = ws;
  if (currentWs) {
    const origOnClose = currentWs.onclose;
    currentWs.onclose = function() {
      if (callState === 'in-call' && callWorked) callAway = true;
      else if (callState !== 'idle') {
        addSystemMessage(i18n.t('chat.call_web.ended'));
        cleanupCall();
      }
      if (origOnClose) origOnClose.apply(this, arguments);
    };
  }
};

// (Notifications rung 3, 2026-11-01: the service-worker notices that sat here, one for a ring and
// one for a 'private' frame, went. A ring's notice is THE rule's, HosChatNotify.ring above, which
// holds quiet hours, the mutes and what a notice shows; the relay sends 'private' as 'system', so
// the other never fired.)
