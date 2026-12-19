// ── P2P: inject overlay modal CSS (no style.css dependency) ──
(function () {
  if (document.getElementById('p2p-modal-styles')) return;
  const s = document.createElement('style');
  s.id = 'p2p-modal-styles';
  s.textContent = `
    .overlay-modal {
      display: none;
      position: fixed;
      inset: 0;
      background: rgba(0,0,0,0.7);
      z-index: var(--z-shade);
      align-items: center;
      justify-content: center;
    }
    .overlay-modal.open { display: flex; }
    .overlay-modal .overlay-content {
      background: var(--bg-panel, #1a1a1a);
      border: 1px solid var(--border, #333);
      border-radius: var(--radius-lg);
      padding: 1.2rem;
      width: 90%;
      max-width: 480px;
      box-shadow: 0 8px 32px rgba(0,0,0,0.6);
    }
    .overlay-modal .overlay-content h3 {
      margin: 0 0 0.5rem;
      font-size: 1rem;
      color: var(--text, #ddd);
    }
  `;
  document.head.appendChild(s);
})();

// ── P2P Contact Cards & DataChannel Messaging ──
// Goal: enable direct peer-to-peer messaging between users without routing
// message content through the central relay server.
//
// Phase 3a, Signed Contact Cards (REMOVED 2026-11-30): a signed JSON card shown as a QR code or
//   pasted, which followed its sender without asking. Its QR code (a Dilithium3 signature and a
//   key card, several kilobytes) was too dense for a phone's camera, and nobody could add a card
//   from one. My code (chat-people.js, web/shared/add-link.js) replaced it: a short link any
//   phone's camera opens, and a contact request the person accepts or ignores.
//
// Phase 3b, WebRTC DataChannel
//   A direct DataChannel is now opened ONLY between your own devices (step E,
//   2026-10-09, see "Direct links" below): one to anyone else would show them
//   your network address. DMs to contacts go through the relay mailbox, sealed
//   end to end as always; the channel code below carries own-device sync.
//
// Depends on (from app.js / crypto.js):
//   ws, myKey, myName, myIdentity, addSystemMessage, esc,
//   signData, importEd25519PublicKey, verifySignature (crypto.js helpers)

// ── Contact Card State ──
/** pubKeyHex → { name, ecdh_pub, added_at, dc_status }, persisted in IndexedDB */
let p2pContacts = {};
/** pubKeyHex → RTCPeerConnection, open DataChannel connections */
let p2pConnections = {};
/** pubKeyHex → RTCDataChannel, open DataChannels for DM routing */
let p2pDataChannels = {};
/** Messages queued while a DataChannel is negotiating. Array of { peerKey, ciphertext, nonce } */
let p2pSendQueue = [];

/**
 * Render a QR code onto a canvas element.
 * Uses the qrcode-generator library (loaded lazily from /shared/qrcode.js).
 * Falls back silently if the library isn't loaded.
 * @param {string} canvasId - ID of the <canvas> element
 * @param {string} text     - Text to encode
 */
function renderQrCode(canvasId, text) {
  if (typeof qrcode === 'undefined') return; // library not loaded yet
  try {
    const qr = qrcode(0, 'M');
    qr.addData(text);
    qr.make();
    const canvas = document.getElementById(canvasId);
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    const modules = qr.getModuleCount();
    const cellSize = Math.min(4, Math.floor(220 / modules));
    canvas.width  = modules * cellSize;
    canvas.height = modules * cellSize;
    ctx.fillStyle = '#fff';
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    ctx.fillStyle = '#000';
    for (let r = 0; r < modules; r++) {
      for (let c = 0; c < modules; c++) {
        if (qr.isDark(r, c)) {
          ctx.fillRect(c * cellSize, r * cellSize, cellSize, cellSize);
        }
      }
    }
  } catch {}
}

// ── Phase 3b: WebRTC DataChannel ──

// DIRECT LINKS: YOUR OWN DEVICES ONLY (step E, 2026-10-09). Calls and voice
// rooms now go through the server so that the other people see only the
// server's address (docs/design/blocking-and-safe-mode.md 10f). A direct link
// to another person would hand them your address all the same, so this browser
// neither opens one nor answers an offer of one, except between your own
// devices (the same identity key: devices signed in with your recovery phrase),
// which is what data sync needs. That ends what used to run here: the P2P group
// mesh (group messages reach members through the relay, polled every 4 seconds
// in chat-groups-p2p.js) and contact-card channels (DMs go through the relay
// mailbox). Design 7.2 and 7.4 step 3.
// Tests: scripts/tests/calls-through-server.test.js, p2p-direct-offers.test.js

/** The same key? Hex keys are compared without regard to letter case. */
function sameKeyHex(a, b) {
  return typeof a === 'string' && typeof b === 'string' && a !== '' && a.toLowerCase() === b.toLowerCase();
}

/** May this browser have a direct link with `peerKey`? Only another of my own devices. */
function mayLinkDirectly(peerKey) {
  return sameKeyHex(typeof myKey === 'string' ? myKey : '', peerKey);
}

/**
 * Settings for a link between my own devices: the address lookup this server
 * offers at /api/turn-credentials (its own STUN entry, 10f), so two of my
 * devices on different networks can still find each other. Showing my address
 * to my own device, and to my own server, gives nothing away. With no answer,
 * none: devices on one network still connect.
 */
async function ownDeviceRtcConfig() {
  try {
    const r = await fetch('/api/turn-credentials', { cache: 'no-store' });
    if (r.ok) {
      const data = await r.json();
      if (Array.isArray(data.iceServers)) return { iceServers: data.iceServers };
    }
  } catch (_) {}
  return { iceServers: [] };
}

/**
 * Open a WebRTC DataChannel to another of my own devices (for data sync).
 * The relay is used only for ICE signaling. Anyone else: nothing is opened.
 *
 * @param {string} peerPubKey - identity key hex of the target device (my own)
 */
async function initDataChannel(peerPubKey) {
  if (!mayLinkDirectly(peerPubKey)) {
    console.info('No direct link opened to ' + String(peerPubKey || '').slice(0, 12)
      + '…: direct links are between your own devices only.');
    return;
  }
  if (p2pDataChannels[peerPubKey]?.readyState === 'open') return; // already open

  const pc = new RTCPeerConnection(await ownDeviceRtcConfig());
  p2pConnections[peerPubKey] = pc;

  const dc = pc.createDataChannel('dm', { ordered: true });
  p2pDataChannels[peerPubKey] = dc;
  bindDataChannel(dc, peerPubKey);

  pc.onicecandidate = ({ candidate }) => {
    if (candidate && ws && ws.readyState === WebSocket.OPEN) {
      ws.send(JSON.stringify({
        type: 'webrtc_signal',
        to: peerPubKey,
        signal_type: 'dc_ice',
        data: JSON.stringify(candidate),
      }));
    }
  };

  const offer = await pc.createOffer();
  await pc.setLocalDescription(offer);

  if (ws && ws.readyState === WebSocket.OPEN) {
    const signal = { type: 'webrtc_signal', to: peerPubKey, signal_type: 'dc_offer', data: JSON.stringify(offer) };
    // The target's friendship pass, when we hold one (passes v2, chat-social.js).
    const pass = typeof friendPassFor === 'function' ? friendPassFor(peerPubKey) : null;
    if (pass) signal.friend_cert = pass;
    ws.send(JSON.stringify(signal));
  }
}

// WHO MAY OPEN A DIRECT CONNECTION TO THIS BROWSER. Answering a
// direct-connection offer hands the other side this device's network address
// (which gives away a rough location and the internet provider) and opens a
// channel to them, and the relay forwards an offer from more people than your
// own devices. Until 2026-10-09 handleDCOffer answered every offer (defects
// 3.7.1 and 3.7.2 in docs/design/blocking-and-safe-mode.md); later that day it
// answered contacts, group members and call or voice-room partners too, the
// people a call or the group mesh connected directly anyway. Now calls and
// rooms go through the server and the mesh is gone (step E, above), so only
// your own devices are answered. Anyone else, someone you blocked included,
// gets no answer at all, so they learn nothing, not even that the offer
// arrived. Tests: scripts/tests/p2p-direct-offers.test.js, block-web.test.js

/** May this browser answer a direct-connection offer from `peerKey`? Only from my own devices. */
function mayAnswerDirectOffer(peerKey) {
  if (typeof peerKey !== 'string' || peerKey === '') return false;
  return mayLinkDirectly(peerKey);
}

/**
 * Handle an incoming DataChannel offer from a peer.
 * Creates an answer and sends it back via the relay, but only to someone
 * mayAnswerDirectOffer allows; anyone else is ignored without an answer.
 * @param {object} signal - The webrtc_signal message from handleMessage
 */
async function handleDCOffer(signal) {
  const peerKey = signal.from;
  if (!mayAnswerDirectOffer(peerKey)) {
    // Silent on screen on purpose (a stranger could otherwise fill the chat
    // with notices); the console line is for whoever is debugging a connection.
    console.info('Ignored a direct-connection offer from ' + String(peerKey || '').slice(0, 12)
      + '…: direct links are between your own devices only.');
    return;
  }
  const offer = JSON.parse(signal.data);

  const pc = new RTCPeerConnection(await ownDeviceRtcConfig());
  p2pConnections[peerKey] = pc;

  pc.ondatachannel = ({ channel }) => {
    p2pDataChannels[peerKey] = channel;
    bindDataChannel(channel, peerKey);
  };

  pc.onicecandidate = ({ candidate }) => {
    if (candidate && ws && ws.readyState === WebSocket.OPEN) {
      ws.send(JSON.stringify({
        type: 'webrtc_signal',
        to: peerKey,
        signal_type: 'dc_ice',
        data: JSON.stringify(candidate),
      }));
    }
  };

  await pc.setRemoteDescription(new RTCSessionDescription(offer));
  const answer = await pc.createAnswer();
  await pc.setLocalDescription(answer);

  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({
      type: 'webrtc_signal',
      to: peerKey,
      signal_type: 'dc_answer',
      data: JSON.stringify(answer),
    }));
  }
}

/**
 * Handle an incoming DataChannel answer.
 * @param {object} signal - The webrtc_signal message
 */
async function handleDCAnswer(signal) {
  const pc = p2pConnections[signal.from];
  if (!pc) return;
  await pc.setRemoteDescription(new RTCSessionDescription(JSON.parse(signal.data)));
}

/**
 * Handle an incoming ICE candidate for a DataChannel connection.
 * @param {object} signal - The webrtc_signal message
 */
async function handleDCIce(signal) {
  const pc = p2pConnections[signal.from];
  if (!pc) return;
  try { await pc.addIceCandidate(new RTCIceCandidate(JSON.parse(signal.data))); }
  catch {}
}

/**
 * Attach open/close/message handlers to a DataChannel.
 * @param {RTCDataChannel} dc      - The channel to bind
 * @param {string}         peerKey - The remote peer's public key hex
 */
function bindDataChannel(dc, peerKey) {
  dc.onopen = () => {
    addSystemMessage(`🔗 P2P channel open with ${p2pContacts[peerKey]?.name || peerKey.substring(0, 12) + '…'}`);
    // Flush any queued messages.
    p2pSendQueue = p2pSendQueue.filter(item => {
      if (item.peerKey !== peerKey) return true;
      dc.send(JSON.stringify({ type: 'p2p_dm', ...item }));
      return false;
    });
  };
  dc.onclose = () => {
    delete p2pDataChannels[peerKey];
    delete p2pConnections[peerKey];
  };
  dc.onmessage = (event) => onDCMessage(event, peerKey);
}

/**
 * Send a DM over an open DataChannel, encrypted with ECDH+AES-256-GCM.
 * Falls back to sending via the relay WebSocket if no DataChannel is open
 * (mirrors the regular DM path in sendMessage in app.js).
 * @param {string} peerPubKey - Recipient's Ed25519 public key hex
 * @param {string} text       - Plaintext message
 */
async function sendP2PMessage(peerPubKey, text) {
  // Never my recovery phrase (step F, chat-warnings.js), on a direct channel or through the relay.
  if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(text)) return;
  const dc = p2pDataChannels[peerPubKey];
  // Only a key from their key card, checked and pinned here (key cards, 2026-10-22).
  const peerKyber = getPeerEcdhPublic(peerPubKey);

  if (dc && dc.readyState === 'open' && peerKyber) {
    // Happy path: sealed-sender v2 envelope over the open DataChannel.
    // Same signed-inner format as the relay path, so the receiver
    // verifies authorship identically (and can dedupe against relay
    // copies of the same message).
    try {
      const sentTs = Date.now();
      const preimage = `hum/dm/v2\n${myKey}\n${peerPubKey}\n${sentTs}\n${text}`;
      const sigBytes = await window.pqSignMessage(myDilithiumSecret, new TextEncoder().encode(preimage));
      if (sigBytes) {
        const inner = { v: 2, from: myKey, to: peerPubKey, ts: sentTs, text, sig: btoa(String.fromCharCode(...sigBytes)) };
        const sealed = await window.pqDmSeal(peerKyber, JSON.stringify(inner));
        if (sealed) {
          const env = JSON.stringify({ v: 2, ek_ct_b64: sealed.ek_ct_b64, nonce_b64: sealed.nonce_b64, ct_b64: sealed.ct_b64 });
          dc.send(JSON.stringify({ type: 'p2p_dm', env }));
          if (window.hosDmStore && hosDmStore.ready) await hosDmStore.insert(inner);
          return;
        }
      }
    } catch {}
  }

  // Fallback: relay mailbox deposit, FAIL CLOSED. Only ever send sealed
  // v2 envelopes; there is no plaintext field in the protocol at all.
  if (ws && ws.readyState === WebSocket.OPEN) {
    const sentTs = Date.now();
    let built = null;
    try { built = await pqBuildDmPuts(text, peerPubKey, sentTs); } catch {}
    if (!built) return;
    ws.send(JSON.stringify(built.recipientPut));
    ws.send(JSON.stringify(built.selfPut));
    if (window.hosDmStore && hosDmStore.ready) await hosDmStore.insert(built.inner);
  }
}

/**
 * Handle an incoming message on a DataChannel, decrypt and render it.
 * @param {MessageEvent} event   - The DataChannel message event
 * @param {string}       peerKey - Sender's public key hex
 */
async function onDCMessage(event, peerKey) {
  let msg;
  try { msg = JSON.parse(event.data); }
  catch { return; }
  if (msg.type !== 'p2p_dm') return;

  const contact = p2pContacts[peerKey];
  const name    = contact?.name || peerKey.substring(0, 12) + '…';

  // Sealed-sender v2: open with our own key, verify the inner Dilithium
  // signature, and REQUIRE the verified sender to match the DataChannel
  // peer — a spoofed inner never renders.
  if (!msg.env) return;
  let inner = null;
  try { inner = await pqOpenDmEnvelope(msg.env); } catch {}
  if (!inner || inner.from !== peerKey) return;
  // From someone I blocked (or a block note, which never comes this way):
  // dropped before it is stored or notified, as for mail (chat-privacy.js).
  if (typeof blockScreenDm === 'function' && blockScreenDm(inner)) return;
  // A choice note (10n) only ever goes to my own mailbox: one coming this way
  // is someone else's, dropped unread, and its text is never shown.
  if (typeof isChoiceNoteText === 'function' && isChoiceNoteText(inner.text)) return;
  // A file transfer's note (an offer, its answer, a cancel) only ever comes through the mailbox:
  // one coming this way is dropped unread, its text never shown.
  if (window.HosFileTransfer && HosFileTransfer.isFileNoteText(inner.text)) return;
  // A household permit (ship homes 5b) is for the desktop app's game and only ever comes through
  // the mailbox: one coming this way is dropped unread, its text never shown.
  if (typeof inner.text === 'string' && typeof CTL_PERMIT === 'string' && inner.text.startsWith(CTL_PERMIT)) return;
  // A contact request, or a DM from someone my "who can reach me" settings
  // refuse (step B): a request, name only, its text dropped, as for mail
  // (chat-privacy.js ingestContactRequest, reachScreenDm).
  if (typeof ingestContactRequest === 'function' && await ingestContactRequest(inner, true)) return;
  // A report about a group (10j, chat-reports.js ingestGroupReport): never stored as a message.
  if (typeof ingestGroupReport === 'function' && await ingestGroupReport(inner)) return;
  if (typeof reachScreenDm === 'function' && reachScreenDm(inner, true)) return;
  if (window.hosDmStore && hosDmStore.ready) {
    const isNew = await hosDmStore.insert(inner);
    if (!isNew) return; // already have it (relay copy arrived first)
  }

  // Render in the DM thread if it's active; otherwise show a notification.
  if (typeof addDmMessage === 'function' && activeDmPartner === peerKey) {
    addDmMessage(name, inner.text, inner.ts || Date.now(), peerKey, myKey, true);
  } else if (typeof notifyNewMessage === 'function') {
    // A file's marker (whose text holds the key that opens it) is shown by its name, never as it is.
    const preview = (typeof dmSafePreview === 'function') ? dmSafePreview(inner.text) : '';
    const fromFriend = !!(window.hosDmStore && hosDmStore.ready && hosDmStore.isFriendPeer(peerKey));
    notifyNewMessage(name, preview, true, { conversation: 'dm:' + peerKey, from_friend: fromFriend });
  }
  if (typeof loadDmListFromStore === 'function') loadDmListFromStore();
}

// ══════════════════════════════════════════════════════════════════════════════
// Multi-Device Data Sync over DataChannel
// ══════════════════════════════════════════════════════════════════════════════
// Goal: when two trusted devices (same user or close contact) are connected via
// DataChannel, let them exchange and merge localStorage data blobs so homes,
// todos, notes, and inventory stay consistent across devices. The calendar is
// not among them (organisations rung 3b, 2026-12-14): my own events are sealed
// in this browser and travel as notes to myself through my own mailbox
// (/shared/calendar-mine.js notesOn, docs/design/organisations.md 8c.6), so the
// old localStorage key hos_calendar_v1 is neither offered nor merged.
//
// Sync protocol (all frames go as DataChannel text messages):
//   A → B: { type:'sync_offer',   keys:['hos_homes_v2','hos_home_todos','hos_home_notes', ...] }
//   B → A: { type:'sync_accept',  keys:[<subset B is willing to share>] }
//   A → B: { type:'sync_data',    data:{...}, ts:Date.now() }
//   B → A: { type:'sync_data',    data:{...}, ts:Date.now() }
// Merge: newest-event-wins for array stores; last-writer-wins for blobs.
// ══════════════════════════════════════════════════════════════════════════════

/** localStorage keys that are syncable, mapped to their merge strategy. The Notes page's notes and log
 * are not among them: since BUG-534 they are sealed in IndexedDB under your key (/shared/notes-store.js),
 * and they travel as that sealed record (NOTES_SYNC_KEY below). */
const SYNC_STORES = {
  'hos_homes_v2':    'array_by_id',   // merge by home.id → rooms merge by room.id
  'hos_home_todos':  'array_by_id',   // merge by todo.id
  'hos_home_notes':  'blob',          // last-write-wins
  'hos_inventory_v1':'array_by_id',   // merge by item.id
  'hos_skills_v1':   'skill_merge',   // skills XP/level map, merge by taking max(level, xp) per skill
  'hos_quests_v1':   'array_by_id',   // quests by id
  'hos_equipment_v1':'array_by_id',   // equipment items by id
  'map_pins_v1':     'blob',          // map pins array (no id field; last-write-wins)
  'map_polygons_v1': 'array_by_id',   // map zone polygons by id
};

/** YOUR NOTES AND LOG BETWEEN YOUR OWN DEVICES, STILL SEALED (2026-12-18). BUG-534 took them out of
 * this sync with their old plain keys. They travel again as this identity's sealed record, its bytes as
 * they are (HosNotes.exportSealed), and the other device, the same identity, opens it with its own key
 * and merges it into its record by the store's read-merge-write (HosNotes.importSealed). A frame holds
 * no word of them. Test: scripts/tests/p2p-sync-own-devices.test.js. */
const NOTES_SYNC_KEY = 'hos_notes_sealed';

/** The keys a sync offers: the localStorage stores and the sealed notes. */
function syncKeys() {
  return Object.keys(SYNC_STORES).concat(NOTES_SYNC_KEY);
}

/** Read all syncable stores into a bundle object, with this identity's sealed notes when it keeps any. */
async function buildSyncBundle() {
  const bundle = {};
  for (const key of Object.keys(SYNC_STORES)) {
    try { bundle[key] = JSON.parse(localStorage.getItem(key) || 'null'); }
    catch { bundle[key] = null; }
  }
  try {
    if (typeof HosNotes !== 'undefined' && typeof indexedDB !== 'undefined') {
      const { me } = await HosNotes.here();
      bundle[NOTES_SYNC_KEY] = await HosNotes.exportSealed(me, indexedDB);
    }
  } catch (e) { console.warn('Sync: your notes could not be read', e); }
  bundle._ts = Date.now();
  bundle._name = typeof myName !== 'undefined' ? myName : '';
  return bundle;
}

/** Your other device's sealed notes merged into this browser's (the same identity's key opens them). */
async function applySyncNotes(sealed) {
  if (!sealed || typeof HosNotes === 'undefined' || typeof indexedDB === 'undefined') return;
  const { me, key } = await HosNotes.here();
  const result = await HosNotes.importSealed(me, key, indexedDB, sealed);
  if (result === 'merged' || result === 'kept') return;
  const said = 'chat.p2p_sync_notes_' + (result === 'closed' ? 'closed' : 'failed');
  addSystemMessage(typeof i18n !== 'undefined' && i18n && typeof i18n.t === 'function' ? i18n.t(said) : said);
}

/**
 * Merge a received sync bundle into localStorage, and its sealed notes into their store.
 * Array-by-id stores: insert any item whose id isn't local, or replace if
 * remote updatedAt/ts is strictly newer. Blob stores: replace if remote _ts is newer.
 */
async function applySyncBundle(remote) {
  try { await applySyncNotes(remote[NOTES_SYNC_KEY]); } catch (e) { console.warn('Sync merge error for your notes', e); }
  for (const [key, strategy] of Object.entries(SYNC_STORES)) {
    try {
      const remoteVal = remote[key];
      if (remoteVal === null || remoteVal === undefined) continue;

      if (strategy === 'blob') {
        const localRaw = localStorage.getItem(key);
        // Keep whichever was written more recently, only replace if local is absent
        if (!localRaw) { localStorage.setItem(key, JSON.stringify(remoteVal)); }
        continue;
      }

      if (strategy === 'skill_merge') {
        // Skills data: { skill_id: { level, xp } }, take the higher level+xp per skill.
        if (typeof remoteVal !== 'object' || Array.isArray(remoteVal)) continue;
        let local = {};
        try { local = JSON.parse(localStorage.getItem(key) || '{}'); } catch {}
        if (typeof local !== 'object' || Array.isArray(local)) local = {};
        let changed = false;
        for (const [id, remoteSkill] of Object.entries(remoteVal)) {
          if (!remoteSkill) continue;
          const localSkill = local[id];
          if (!localSkill) {
            local[id] = remoteSkill;
            changed = true;
          } else {
            const rl = remoteSkill.level || 0, ll = localSkill.level || 0;
            const rx = remoteSkill.xp || 0,    lx = localSkill.xp || 0;
            if (rl > ll || (rl === ll && rx > lx)) {
              local[id] = { ...localSkill, level: Math.max(rl, ll), xp: Math.max(rx, lx) };
              changed = true;
            }
          }
        }
        if (changed) localStorage.setItem(key, JSON.stringify(local));
        continue;
      }

      // array_by_id merge
      if (!Array.isArray(remoteVal)) continue;
      let local = [];
      try { local = JSON.parse(localStorage.getItem(key) || '[]'); } catch {}
      if (!Array.isArray(local)) local = [];
      const localMap = new Map(local.map(item => [item.id, item]));
      let changed = false;
      for (const remoteItem of remoteVal) {
        if (!remoteItem || !remoteItem.id) continue;
        const localItem = localMap.get(remoteItem.id);
        if (!localItem) {
          localMap.set(remoteItem.id, remoteItem);
          changed = true;
        } else {
          // Replace if remote is strictly newer (by updatedAt or ts field)
          const rt = remoteItem.updatedAt || remoteItem.ts || remoteItem.createdAt || 0;
          const lt = localItem.updatedAt  || localItem.ts  || localItem.createdAt  || 0;
          if (rt > lt) { localMap.set(remoteItem.id, remoteItem); changed = true; }
        }
      }
      if (changed) localStorage.setItem(key, JSON.stringify([...localMap.values()]));
    } catch (e) { console.warn('Sync merge error for', key, e); }
  }
}

// DATA SYNC IS BETWEEN YOUR OWN DEVICES ONLY (2026-10-09). Your devices share one
// identity (the same recovery phrase gives the same key), so "own device" means the
// peer's key is yours. Until this date ANY peer who opened a direct connection could
// send a sync_offer and get back the whole bundle above (then the calendar too, home
// records, notes, inventory, map pins, which can locate a real home), and any sync_data it
// sent was merged into this browser's storage unasked. Now: a sync frame from anyone
// else is ignored and said so in chat; data from your own device is merged only if
// this browser asked for it, and only after you confirm.
// (docs/design/blocking-and-safe-mode.md, defect 3.7.1; test: scripts/tests/p2p-sync-own-devices.test.js)

/** Is `peerKey` this identity's own key, that is, another of your own devices? */
function isOwnDevice(peerKey) {
  return typeof myKey === 'string' && myKey !== '' && peerKey === myKey;
}

/** Own devices this browser asked to sync with, or agreed to sync with, this session. */
const syncAskedFrom = new Set();

/** Ask before your other device's data is merged into this browser (the words by key, data/i18n/en.json). */
function confirmSyncMerge(name) {
  if (typeof confirm !== 'function') return false;
  const words = (typeof i18n !== 'undefined' && i18n && typeof i18n.t === 'function')
    ? i18n.t('chat.p2p_sync_confirm', { name })
    : 'chat.p2p_sync_confirm';
  return confirm(words);
}

/** Initiate a data-sync offer over an existing DataChannel (your own devices only). */
function offerDataSync(peerKey) {
  const dc = p2pDataChannels[peerKey];
  if (!dc || dc.readyState !== 'open') {
    addSystemMessage('⚠️ No open P2P channel to that peer.');
    return;
  }
  if (!isOwnDevice(peerKey)) {
    addSystemMessage('Data sync works only between your own devices (the ones signed in with your recovery phrase).');
    return;
  }
  syncAskedFrom.add(peerKey);
  dc.send(JSON.stringify({ type: 'sync_offer', keys: syncKeys() }));
  addSystemMessage(`🔄 Sync offer sent to ${p2pContacts[peerKey]?.name || peerKey.slice(0,12) + '…'}`);
}

/** Handle an incoming sync frame on a DataChannel. Called from onDCMessage. */
async function handleSyncFrame(msg, peerKey) {
  const dc = p2pDataChannels[peerKey];
  if (!dc) return;
  const name = p2pContacts[peerKey]?.name || peerKey.slice(0,12) + '…';

  if (!isOwnDevice(peerKey)) {
    if (msg.type === 'sync_offer' || msg.type === 'sync_data') {
      addSystemMessage(`Ignored a data-sync request from ${name}: sync works only between your own devices, and nothing was sent or changed.`);
    }
    return;
  }

  if (msg.type === 'sync_offer') {
    // Your own other device asked: share with it, and take its data back (after
    // you confirm) since this is a two-way sync.
    syncAskedFrom.add(peerKey);
    const accepted = (msg.keys || []).filter(k => syncKeys().includes(k));
    dc.send(JSON.stringify({ type: 'sync_accept', keys: accepted }));
    dc.send(JSON.stringify({ type: 'sync_data', data: await buildSyncBundle() }));
    addSystemMessage(`🔄 Sync request from your other device (${name}), sending data…`);
    return;
  }

  if (msg.type === 'sync_accept') {
    if (!syncAskedFrom.has(peerKey)) return;
    dc.send(JSON.stringify({ type: 'sync_data', data: await buildSyncBundle() }));
    return;
  }

  if (msg.type === 'sync_data') {
    if (!syncAskedFrom.has(peerKey)) return;
    syncAskedFrom.delete(peerKey);
    if (!confirmSyncMerge(name)) {
      addSystemMessage(`Sync from ${name} not merged.`);
      return;
    }
    await applySyncBundle(msg.data || {});
    addSystemMessage(`✅ Sync from ${name} complete. Data merged.`);
  }
}

/**
 * Offer a data sync to every open DataChannel to one of your own devices.
 * Triggered by the "🔄 Sync" button in the identity sidebar.
 */
function syncAllPeers() {
  const openKeys = Object.keys(p2pDataChannels).filter(k => p2pDataChannels[k]?.readyState === 'open' && isOwnDevice(k));
  if (openKeys.length === 0) {
    addSystemMessage('ℹ️ No open connection to another of your own devices. Data sync works only between devices signed in with your recovery phrase.');
    return;
  }
  openKeys.forEach(offerDataSync);
  addSystemMessage(`🔄 Sync initiated with ${openKeys.length} of your device${openKeys.length > 1 ? 's' : ''}…`);
}

// ── Patch onDCMessage to handle sync frames ──
const _onDCMessageOrig = onDCMessage;
onDCMessage = async function(event, peerKey) {
  let msg;
  try { msg = JSON.parse(event.data); } catch { return; }
  // Phase 3: P2P group messages, a signed group_msg_v1 object pushed by a
  // group peer. chat-groups-p2p.js verifies + decrypts + renders it.
  if (msg.type === 'p2p_group_obj') {
    if (typeof window.handleP2pGroupObj === 'function') await window.handleP2pGroupObj(msg, peerKey);
    return;
  }
  if (msg.type && msg.type.startsWith('sync_')) {
    await handleSyncFrame(msg, peerKey);
    return;
  }
  return _onDCMessageOrig.call(this, event, peerKey);
};

// hexToBuf and bufToHex are defined in crypto.js and available globally.
