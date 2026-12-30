// chat-groups-p2p.js, P2P groups create / invite / join (Phase 1).
//
// Wires the chat UI to the sovereign signed-object group model
// (docs/design/p2p-groups.md): create a group_v1, mint a creator-signed invite
// (a copyable ticket carrying a secret), and join by revealing that secret, no
// creator/relay-owner online required for the join to be authorized.
//
// Crypto is the KAT-locked web object layer (web/shared/{canonical-cbor,pq-object}.js)
// + the vendored post-quantum bundle (blake3 + the chat's own Dilithium signer).
// The ESM modules are dynamic-imported lazily so non-group sessions don't pay for
// them. Depends on app.js globals: myKey (Dilithium pubkey hex), myDilithiumSecret,
// window.pqSignMessage, addSystemMessage, addNotice, renderGroupList.
//
// Phase 1 = identity + membership + invites. End-to-end group MESSAGING is Phase 2
// (E2EE epoch keys); a P2P group here shows its roster + invite controls.
(function () {
  let _mods = null;
  async function mods() {
    if (_mods) return _mods;
    const [obj, noble] = await Promise.all([
      import('/shared/pq-object.js'),
      import('/shared/vendor/noble-pq.bundle.js'),
    ]);
    if (!noble.blake3) throw new Error('vendored PQ bundle missing blake3');
    const blake3 = (data) => noble.blake3.create({ dkLen: 32 }).update(data).digest();
    _mods = { obj, blake3 };
    return _mods;
  }

  function hexToBytes(hex) {
    const a = new Uint8Array(hex.length / 2);
    for (let i = 0; i < a.length; i++) a[i] = parseInt(hex.substr(i * 2, 2), 16);
    return a;
  }
  function pqReady() {
    return typeof myKey === 'string' && myKey.length > 0
      && typeof myDilithiumSecret !== 'undefined' && myDilithiumSecret
      && typeof window.pqSignMessage === 'function';
  }
  // A group's rows are read by its members alone, each read signed (BUG-284, 2026-11-07; until
  // then the server gave a group's name, members, messages and epoch keys to anyone with its id).
  // POST with { key, timestamp, sig }, a signed request over 'p2p_group_read' (crypto.js
  // pqSignMyRequest: hum/request/v2, the server's address, the purpose, the time), in the body: a key and a signature in an address would pass nginx's 8 KB
  // limit on a request line. Answers a fetch Response, as the GETs it replaces did.
  // `target` is the group or object read, or 'mine' for one's own groups (the relay's
  // group_read_purpose, 2026-11-21: a signature to read one group reads no other).
  async function groupRead(path, target) {
    // A signed request (pq.js), each at its own millisecond: the relay takes each signature once.
    const timestamp = (typeof pqRequestTimestamp === 'function') ? pqRequestTimestamp() : Date.now();
    const sig = typeof pqSignMyRequest === 'function' ? await pqSignMyRequest('p2p_group_read\n' + target, timestamp) : null;
    return fetch(path, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ key: myKey, timestamp, sig: sig || '' }),
    });
  }
  function authorPub() { return hexToBytes(myKey); }
  function signer() { return async (bytes) => window.pqSignMessage(myDilithiumSecret, bytes); }
  function notReady() {
    if (typeof addNotice === 'function') addNotice(i18n.t('chat.groups_web.not_ready'), 'red', 6);
    return false;
  }

  async function postObject(submission) {
    const res = await fetch('/api/v2/objects', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(submission),
    });
    const data = await res.json().catch(() => ({}));
    // The server's reason is ITS words: one short line, marked "From this server:", in a notice
    // that carries no app mark (the owner branch's eighth review, M3).
    if (!res.ok) {
      const said = String(data.error == null ? '' : data.error).replace(/\s+/g, ' ').trim().slice(0, 200);
      throw new Error(said && window.i18n ? i18n.t('chat.from_server', { text: said }) : 'HTTP ' + res.status);
    }
    return data;
  }

  // ── Phase 2 helpers (E2EE messages) ──────────────────────────────────────
  async function myFingerprint() {
    const { blake3 } = await mods();
    const pub = hexToBytes(myKey);
    const h = blake3(pub);                  // 32 bytes
    let s = '';
    for (let i = 0; i < 16; i++) s += h[i].toString(16).padStart(2, '0');
    return s;                                // matches author_fingerprint() in Rust
  }
  function b64ToBytes(b64) {
    const bin = atob(b64);
    const u = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) u[i] = bin.charCodeAt(i);
    return u;
  }
  /** Fetch + open the group's latest epoch key. Returns `{epoch, epochKey}` or null. */
  async function fetchEpochKey(groupId) {
    if (!pqReady() || typeof window.pqDmOpen !== 'function' || !myKyberSecret) return null;
    try {
      const res = await groupRead('/api/v2/groups/' + encodeURIComponent(groupId) + '/epoch', groupId);
      if (!res.ok) return null;
      const epochObj = await res.json();
      const { obj } = await mods();
      const fp = await myFingerprint();
      return await obj.openGroupEpochKey(b64ToBytes(epochObj.payload_b64), fp, window.pqDmOpen, myKyberSecret);
    } catch (e) { console.warn('fetchEpochKey:', e); return null; }
  }
  /** Fetch + open EVERY epoch key the caller was sealed into. Returns
   *  `{ map: Map<epoch,key>, latestEpoch, latestKey }` or null. The message log
   *  spans multiple epochs after a re-key (each message is encrypted under the
   *  epoch current WHEN SENT), so the latest key alone can't open older history.
   *  An existing member is sealed into every epoch (full history); a member who
   *  joined later is only sealed from their join epoch on (forward secrecy, they
   *  simply can't open pre-join epochs, which is the intended default). */
  async function fetchAllEpochKeys(groupId) {
    if (!pqReady() || typeof window.pqDmOpen !== 'function' || !myKyberSecret) return null;
    try {
      const res = await groupRead('/api/v2/groups/' + encodeURIComponent(groupId) + '/epochs', groupId);
      if (!res.ok) return null;
      const data = await res.json();
      const { obj } = await mods();
      const fp = await myFingerprint();
      const map = new Map();
      let latestEpoch = -1, latestKey = null;
      for (const epochObj of (data.epochs || [])) {
        const opened = await obj.openGroupEpochKey(b64ToBytes(epochObj.payload_b64), fp, window.pqDmOpen, myKyberSecret);
        if (!opened) continue;                 // not sealed to me (e.g., an epoch before I joined)
        map.set(opened.epoch, opened.epochKey);
        if (opened.epoch > latestEpoch) { latestEpoch = opened.epoch; latestKey = opened.epochKey; }
      }
      if (!map.size) return null;
      return { map, latestEpoch, latestKey };
    } catch (e) { console.warn('fetchAllEpochKeys:', e); return null; }
  }
  /** GET the group's raw (still-encrypted) message log, NO decryption. Kept
   *  separate from decryption so the network fetch can run CONCURRENTLY with the
   *  roster + epoch-key fetches on open (decryption only needs the epoch key,
   *  which is resolved locally afterward). Returns the raw `messages` array. */
  async function _fetchGroupMessagesRaw(groupId) {
    try {
      const res = await groupRead('/api/v2/groups/' + encodeURIComponent(groupId) + '/messages', groupId);
      if (!res.ok) return [];
      const data = await res.json();
      return data.messages || [];
    } catch (e) { console.warn('fetchGroupMessagesRaw:', e); return []; }
  }
  /** Decrypt a raw message array (from `_fetchGroupMessagesRaw`). `keyForEpoch`
   *  is `(epoch) => Uint8Array|null`, each message is opened under the key for
   *  ITS OWN epoch, because the log spans multiple epochs after a re-key (a
   *  message is encrypted under the epoch key current when it was sent). */
  async function _decryptGroupMessages(rawMessages, keyForEpoch) {
    const out = [];
    const { obj } = await mods();
    for (const m of (rawMessages || [])) {
      const parsed = obj.parseGroupMsgPayload(b64ToBytes(m.payload_b64));
      if (!parsed) continue;
      const key = keyForEpoch(parsed.epoch);
      if (!key) continue;                       // no key for this epoch (e.g. an epoch before we joined)
      const text = await obj.aesGcmDecrypt(key, parsed.nonce, parsed.ct);
      if (text === null) continue;
      // The signed-object id goes with the words: a report to the group's
      // creator names the message by it (10j).
      out.push({ object_id: m.object_id, author_fp: m.author_fp, created_at: m.created_at, text });
    }
    return out;
  }
  /** Fetch + decrypt the group's message log under a SINGLE epoch key
   *  (convenience wrapper for callers that only hold the latest key). */
  async function fetchGroupMessages(groupId, epochKey) {
    return _decryptGroupMessages(await _fetchGroupMessagesRaw(groupId), () => epochKey);
  }
  /** Encrypt + post a message into a P2P group.
   *
   * Phase 3: ALSO push the signed object directly to connected group peers over
   * their WebRTC DataChannels (low-latency P2P delivery). The relay POST stays
   * as the durable cache + the backfill for offline members ("relay = optional
   * accelerator"). A `group_msg_v1` is self-validating, so the peer-pushed copy
   * and the relay-polled copy dedup by object_id, pushing it is safe. */
  async function sendGroupMessage(groupId, epoch, epochKey, plaintext) {
    const { obj, blake3 } = await mods();
    const built = await obj.buildGroupMsgV1({
      groupId, epoch, epochKey, plaintext,
      authorPublicKey: authorPub(), sign: signer(), blake3,
    });
    // Push P2P first (instant for connected members); then the relay POST
    // (cache + offline backfill). Mark our own object as seen so the echo loop
    // / next poll doesn't double-handle it.
    if (built.objectId) _p2pGroupSeenObjIds.add(built.objectId);
    broadcastGroupObj(groupId, built.submission);
    await postObject(built.submission);
  }

  // ── Phase 3: P2P group-object replication over WebRTC DataChannels ──
  // Pushes over chat-p2p.js's per-peer DataChannels (the global p2pDataChannels
  // map, multiplexed by msg.type) to any roster member with one open.
  // group_msg_v1 is a self-validating signed object, so a peer-pushed copy is
  // verified locally + deduped by object_id against the relay-polled copy,
  // pushing it carries zero trust risk.
  //
  // There is no group MESH any more (step E, 2026-10-09,
  // docs/design/blocking-and-safe-mode.md 10f and 7.4 step 3): opening a
  // direct channel to every online member showed each of them your network
  // address, which calls no longer do. Direct channels are now between your
  // own devices only (chat-p2p.js), and every group message reaches the other
  // members through the relay, whose log _p2pRefresh polls every 4 seconds.
  // Test: scripts/tests/calls-through-server.test.js

  // object_ids already handled (sent or received over P2P) so a push + the 4s
  // relay poll don't double-render the same message. Reset on group switch.
  const _p2pGroupSeenObjIds = new Set();

  /** fp = first 16 bytes of BLAKE3(pubkey), hex, matches author_fingerprint. */
  function fpFromPubHex(pubHex, blake3) {
    try {
      const h = blake3(hexToBytes(pubHex));
      let s = '';
      for (let i = 0; i < 16; i++) s += h[i].toString(16).padStart(2, '0');
      return s;
    } catch (_e) { return ''; }
  }

  /** Push a signed group object to every connected roster member. */
  function broadcastGroupObj(groupId, submission) {
    if (typeof p2pDataChannels === 'undefined') return;
    const ag = window.activeP2pGroup;
    if (!ag || ag.id !== groupId || !ag.fpToKey) return; // only the active group (we have its roster)
    const frame = JSON.stringify({ type: 'p2p_group_obj', submission });
    for (const peerKey of Object.values(ag.fpToKey)) {
      const dc = p2pDataChannels[peerKey];
      if (dc && dc.readyState === 'open') {
        try { dc.send(frame); } catch (_e) {}
      }
    }
  }

  /** Handle a `p2p_group_obj` frame arriving on a DataChannel (called from
   * chat-p2p.js's onDCMessage dispatch). Verifies the signed object locally
   * (the same ML-DSA check the relay runs), dedups by object_id, gates on
   * roster membership, decrypts under the current epoch key, and renders it
   * immediately. The 4s relay poll later reconciles the full history. */
  async function handleP2pGroupObj(msg, _peerKey) {
    try {
      const ag = window.activeP2pGroup;
      if (!ag || !msg || !msg.submission) return;
      const submission = msg.submission;
      // Only the active group; only messages (epoch keys still ride the poll).
      if (submission.object_type !== 'group_msg_v1') return;
      if (!Array.isArray(submission.references) || submission.references[0] !== ag.id) return;

      const { obj, blake3 } = await mods();
      const res = await obj.verifyObjectSubmission(submission, { blake3, pqVerify: window.pqVerifyMessage });
      if (!res.ok) return;                                // forged/malformed → drop
      if (_p2pGroupSeenObjIds.has(res.objectId)) return;  // already handled (push or poll)

      // Membership gate (mirror the relay's index_group_msg): author must be an
      // active roster member. fpToKey's values are the roster pubkey hexes.
      const rosterPubkeys = new Set(Object.values(ag.fpToKey || {}));
      if (!rosterPubkeys.has(res.authorPubHex)) return;

      // Decrypt under the current epoch key. Missing/wrong key → drop; the relay
      // poll backfills once openGroupEpochKey provides it.
      if (!ag.epochKey) return;
      const parsed = obj.parseGroupMsgPayload(res.payload);
      if (!parsed) return;
      // Pushed messages are normally current-epoch, but open under the key for
      // the message's OWN epoch to stay correct across a re-key.
      const msgKey = (ag.epochKeys && ag.epochKeys.get(parsed.epoch)) || ag.epochKey;
      const text = await obj.aesGcmDecrypt(msgKey, parsed.nonce, parsed.ct);
      if (text === null || text === undefined) return;

      _p2pGroupSeenObjIds.add(res.objectId);

      const authorFp = fpFromPubHex(res.authorPubHex, blake3);
      const isMe = authorFp && ag.myFp && authorFp === ag.myFp;
      const name = isMe ? (window.myName || i18n.t('chat_find.you'))
        : ((ag.fpToName && ag.fpToName[authorFp]) || (res.authorPubHex || '').slice(0, 12) + '…');
      const fromKey = (ag.fpToKey && ag.fpToKey[authorFp]) || res.authorPubHex;
      if (typeof addChatMessage === 'function') {
        const ts = res.createdAt || Date.now();
        const el = addGroupMessage(name, text, ts, fromKey, true);
        markGroupObjectId(el, res.objectId);
        if (!isMe) groupMessageWarnings(el, text, fromKey, ts, name);
      }
    } catch (_e) { /* never let a bad frame break the channel */ }
  }

  /**
   * If I am the creator AND new members have joined since the last epoch key
   * was issued, mint a fresh epoch key sealed to the FULL current roster +
   * post it. Returns `{epoch, epochKey, addedCount}` on rekey, null otherwise.
   *
   * This is what unblocks cross-identity chat: the create-time epoch is sealed
   * only to the creator; without this, new joiners can never decrypt anything.
   * Runs once when the dialog first opens, and again on manual refresh.
   */
  async function rekeyIfCreatorNeeds(groupId) {
    if (!pqReady()) return null;
    if (typeof window.pqDmSeal !== 'function') return null;
    if (typeof myKyberPublicBase64 === 'undefined' || !myKyberPublicBase64) return null;

    // (1) Am I the creator? Fetch group_v1 and compare author_public_key_b64.
    let groupObj;
    try {
      const r = await groupRead('/api/v2/objects/' + encodeURIComponent(groupId), groupId);
      if (!r.ok) return null;
      groupObj = await r.json();
    } catch (e) { return null; }
    // btoa of the raw bytes of myKey (hex pubkey), same encoding the relay used.
    const myPubB64 = (function() {
      const bytes = hexToBytes(myKey);
      let s = ''; for (let i = 0; i < bytes.length; i++) s += String.fromCharCode(bytes[i]);
      return btoa(s);
    })();
    if (groupObj.author_public_key_b64 !== myPubB64) return null;

    const { obj, blake3 } = await mods();

    // (1b) Does this group share history with members who join later?
    // (signed flag in group_v1; absent → false = private default.)
    let shareHistory = false;
    try { shareHistory = obj.groupSharesHistory(b64ToBytes(groupObj.payload_b64)); } catch (_e) {}

    // (2) Current epoch + already-covered recipient fingerprints. Keep the raw
    //     payload bytes so a SHARED-history re-seal can unseal the current key.
    //     Only the server's plain "no key yet" (404) counts as epoch 0; any
    //     other failure, or a key that cannot be read, skips the re-key this
    //     time rather than minting a key numbered 1 over the group's real one.
    const current = await _currentEpochOf(groupId, obj);
    if (!current) return null;
    const currentEpoch = current.epoch;
    const currentEpochPayloadBytes = current.payloadBytes;
    const coveredFps = new Set();
    for (const rcp of (current.parsed && Array.isArray(current.parsed.recipients)) ? current.parsed.recipients : []) {
      if (rcp && rcp.fp) coveredFps.add(rcp.fp);
    }

    // (3) Current roster with each member's Kyber public key.
    let allMembers = [];
    try {
      const readNo = _rosterReadStart();
      const r = await groupRead('/api/v2/groups/' + encodeURIComponent(groupId) + '/members', groupId);
      if (!r.ok) return null;
      const data = await r.json();
      allMembers = data.members || [];
      // Someone this device removed whom the server no longer lists has left:
      // if they come back with a new ticket, they are sealed to again.
      _rosterSeen(groupId, allMembers.map((m) => m && m.pubkey), readNo);
    } catch (e) { return null; }

    // (4) Compute each member's fingerprint; identify gaps. Members without a
    // key card that checks out as theirs are skipped (they cannot be sealed to
    // until their app publishes one; key cards, 2026-10-22).
    const sealable = [];
    let hasGap = false;
    for (const m of allMembers) {
      const kyber = (typeof hosKeyCards !== 'undefined' && m) ? await hosKeyCards.memberKey(m) : null;
      if (!kyber || !m.pubkey) continue;
      // Someone this device removed is never sealed to again, even while the
      // server still lists them (between the new key and the removal).
      if (_wasRemoved(groupId, m.pubkey)) continue;
      const pubBytes = hexToBytes(m.pubkey);
      const h = blake3(pubBytes);
      let fp = '';
      for (let i = 0; i < 16; i++) fp += h[i].toString(16).padStart(2, '0');
      sealable.push({ fp, kyber_public: kyber });
      if (!coveredFps.has(fp)) hasGap = true;
    }

    if (!hasGap) return null; // all current members already covered
    // The members the current key does not cover (not a difference of counts:
    // someone removed is covered by the old key and left out of the new one).
    const addedCount = sealable.filter((s) => !coveredFps.has(s.fp)).length;

    // (5) Cover the new member(s).
    if (shareHistory && currentEpoch >= 1 && currentEpochPayloadBytes) {
      // SHARED: do NOT rotate, re-seal the SAME (current) epoch key to the
      // expanded roster so the new member decrypts the existing single-epoch
      // history. Unseal our own copy of the current key to re-seal it.
      try {
        const myFp = await myFingerprint();
        const opened = await obj.openGroupEpochKey(currentEpochPayloadBytes, myFp, window.pqDmOpen, myKyberSecret);
        if (opened && opened.epochKey) {
          const ek = await obj.buildGroupEpochKeyV1({
            groupId, epoch: opened.epoch, epochKey: opened.epochKey,
            members: sealable, seal: window.pqDmSeal,
            authorPublicKey: authorPub(), sign: signer(), blake3,
          });
          await postObject(ek.submission);
          return { epoch: opened.epoch, epochKey: opened.epochKey, addedCount };
        }
      } catch (e) { console.warn('share-history re-seal:', e); /* fall through to mint */ }
    }

    // PRIVATE (default): mint a NEW epoch sealed to the full roster, members who
    // joined since the last epoch read from here forward only (forward secrecy).
    const newEpoch = currentEpoch + 1;
    const newEpochKey = obj.randomEpochKey();
    const ek = await obj.buildGroupEpochKeyV1({
      groupId, epoch: newEpoch, epochKey: newEpochKey,
      members: sealable,
      seal: window.pqDmSeal,
      authorPublicKey: authorPub(), sign: signer(), blake3,
    });
    await postObject(ek.submission);
    return { epoch: newEpoch, epochKey: newEpochKey, addedCount };
  }

  async function createP2pGroup(name, shareHistory) {
    // With the protected setup on, starting a group needs the PIN (its
    // members can post to this device, and the status line says so).
    if (typeof protectedTake === 'function' && !protectedTake('start_group')) {
      return protectedAskThen('start_group', () => createP2pGroup(name, shareHistory));
    }
    if (!pqReady()) return notReady();
    name = (name || '').trim();
    if (!name) return;
    const { obj, blake3 } = await mods();
    const { objectId: groupId, submission } = await obj.buildGroupV1({ name, shareHistory: !!shareHistory, authorPublicKey: authorPub(), sign: signer(), blake3 });
    await postObject(submission);
    // Auto-issue an initial epoch key sealed to the creator so chat works
    // immediately, without this the group is identity+membership only and
    // you cannot send anything. Sealed to ourselves (and any future joiners
    // get re-keyed via a manual "rotate", Phase-2 follow-up).
    if (typeof window.pqDmSeal === 'function' && typeof myKyberPublicBase64 !== 'undefined' && myKyberPublicBase64) {
      try {
        const fp = await myFingerprint();
        const epochKey = obj.randomEpochKey();
        const ek = await obj.buildGroupEpochKeyV1({
          groupId, epoch: 1, epochKey,
          members: [{ fp, kyber_public: myKyberPublicBase64 }],
          seal: window.pqDmSeal,
          authorPublicKey: authorPub(), sign: signer(), blake3,
        });
        await postObject(ek.submission);
      } catch (e) {
        console.warn('initial epoch key failed:', e);
        if (typeof addNotice === 'function') addNotice(i18n.t('chat.groups_web.created_no_key'), 'orange', 8);
      }
    }
    if (typeof addSystemMessage === 'function') addSystemMessage('✅ ' + i18n.t('chat.groups_web.created', { name }));
    await loadP2pGroups();
    // Auto-switch into the new group so the creator lands in it right away and
    // the epoch key is live immediately (forces the keygen path now, so a
    // joiner won't hit "no epoch key yet" while the creator sits elsewhere).
    if (typeof openP2pGroup === 'function') openP2pGroup(groupId, name);
  }

  // Mint a creator-signed invite for `groupId`, returning a shareable ticket string.
  async function createP2pInvite(groupId, groupName) {
    // With the protected setup on, making (or copying) an invite ticket needs
    // the PIN: each ticket lets someone into a group with this device in it.
    // Resolves null when the PIN is not given.
    if (typeof protectedTake === 'function' && !protectedTake('group_invite')) {
      const t = await protectedAskThen('group_invite', () => createP2pInvite(groupId, groupName));
      return t || null;
    }
    if (!pqReady()) { notReady(); return null; }
    const { obj, blake3 } = await mods();
    const secret = obj.randomInviteSecret();
    const expiresAt = Date.now() + 7 * 24 * 3600 * 1000; // 7-day invite
    const { objectId: inviteId, submission } =
      await obj.buildGroupInviteV1({ groupId, secret, expiresAt, authorPublicKey: authorPub(), sign: signer(), blake3 });
    await postObject(submission);
    return obj.encodeInviteTicket({ groupId, groupName, inviteId, secret });
  }

  async function joinP2pGroupByTicket(ticketStr) {
    // With the protected setup on, joining a group needs the PIN (10h,
    // /shared/protected.js). Leaving one never does.
    if (typeof protectedTake === 'function' && !protectedTake('join_group')) {
      return protectedAskThen('join_group', () => joinP2pGroupByTicket(ticketStr));
    }
    if (!pqReady()) return notReady();
    const { obj, blake3 } = await mods();
    let t;
    try { t = obj.decodeInviteTicket((ticketStr || '').trim()); }
    catch (e) { if (typeof addNotice === 'function') addNotice(i18n.t('chat.groups_web.bad_ticket'), 'red', 6); return; }
    const { submission } =
      await obj.buildGroupJoinV1({ groupId: t.groupId, inviteId: t.inviteId, secret: t.secret, authorPublicKey: authorPub(), sign: signer(), blake3 });
    await postObject(submission);
    if (typeof addSystemMessage === 'function') addSystemMessage('✅ ' + i18n.t('chat.groups_web.joined', { name: t.groupName || t.groupId.slice(0, 8) }));
    await loadP2pGroups();
  }

  // The one remove path: a signed group_member_v1 {action:"remove", subject}.
  // The relay honours it from the subject themselves (leaving) or from the
  // group's creator (removing someone).
  async function postMemberRemove(groupId, subjectBytes) {
    const { obj, blake3 } = await mods();
    const { submission } = await obj.buildGroupMemberV1({
      groupId, action: 'remove', subjectPubkey: subjectBytes,
      authorPublicKey: authorPub(), sign: signer(), blake3,
    });
    await postObject(submission);
  }

  // Leave a group I'm in: post a group_member_v1 {action:"remove", subject:me}.
  // The relay authorizes self-removal for any member (you can always leave).
  async function leaveP2pGroup(groupId) {
    if (!pqReady()) return notReady();
    await postMemberRemove(groupId, authorPub());
    // If I'm currently viewing it, drop back to a normal channel.
    if (window.activeP2pGroup && window.activeP2pGroup.id === groupId) {
      if (typeof closeP2pGroup === 'function') closeP2pGroup();
      if (typeof switchChannel === 'function') switchChannel('global');
    }
    if (typeof addSystemMessage === 'function') addSystemMessage(i18n.t('chat.groups_web.left'));
    await loadP2pGroups();
  }

  // Disband a group I created: post a creator-signed group_disband_v1. The
  // relay hides it for EVERY member. Only honored if I'm the creator.
  async function disbandP2pGroup(groupId) {
    if (!pqReady()) return notReady();
    const { obj, blake3 } = await mods();
    const { submission } = await obj.buildGroupDisbandV1({
      groupId, authorPublicKey: authorPub(), sign: signer(), blake3,
    });
    await postObject(submission);
    if (window.activeP2pGroup && window.activeP2pGroup.id === groupId) {
      if (typeof closeP2pGroup === 'function') closeP2pGroup();
      if (typeof switchChannel === 'function') switchChannel('global');
    }
    if (typeof addSystemMessage === 'function') addSystemMessage(i18n.t('chat.groups_web.disbanded'));
    await loadP2pGroups();
  }

  // ── A report about a group reaches its creator (10j, 2026-10-10) ──────────
  // docs/design/blocking-and-safe-mode.md 10j; the words and rules are in
  // /shared/group-report.js, the dialog and the Safety section in
  // chat-reports.js. What lives here is what needs the group's signed objects.

  // Group id -> its creator's key (lowercase hex), once found. A group's
  // creator never changes, so it is asked for once per page.
  const _creatorOf = new Map();

  /**
   * The group's creator: the author of its group_v1 object, whose signature is
   * checked here and whose bytes hash to the group's id, so the server cannot
   * name someone else. Null when it cannot be found out.
   */
  async function p2pGroupCreatorKey(groupId) {
    if (typeof groupId !== 'string' || !groupId) return null;
    if (_creatorOf.has(groupId)) return _creatorOf.get(groupId);
    try {
      const r = await groupRead('/api/v2/objects/' + encodeURIComponent(groupId), groupId);
      if (!r.ok) return null;
      const groupObj = await r.json();
      const { obj, blake3 } = await mods();
      const v = await obj.verifyObjectSubmission(groupObj, { blake3, pqVerify: window.pqVerifyMessage });
      if (!v || !v.ok || v.objectId !== groupId || groupObj.object_type !== 'group_v1') return null;
      const key = String(v.authorPubHex || '').toLowerCase();
      if (!key) return null;
      _creatorOf.set(groupId, key);
      return key;
    } catch (e) {
      return null;
    }
  }

  /**
   * Check a report's items against MY copy of the group (the creator's side,
   * /shared/group-report.js groupReportCheck): the group's message objects,
   * each signature checked here, opened with the group keys I hold. Returns the
   * items with `found` and `signer`; every item "not found" when the copy
   * cannot be read.
   */
  async function checkGroupReportItems(report) {
    const notFound = () => (report.items || []).map((it) => ({ ...it, found: false, signer: '' }));
    if (typeof groupReportCheck !== 'function') return notFound();
    try {
      const { obj, blake3 } = await mods();
      const [raw, keys] = await Promise.all([_fetchGroupMessagesRaw(report.group_id), fetchAllEpochKeys(report.group_id)]);
      return await groupReportCheck(report, raw, {
        verify: (o) => obj.verifyObjectSubmission(o, { blake3, pqVerify: window.pqVerifyMessage }),
        open: async (payload) => {
          const parsed = obj.parseGroupMsgPayload(payload);
          const key = parsed && keys && keys.map ? keys.map.get(parsed.epoch) : null;
          if (!key) return null;
          return obj.aesGcmDecrypt(key, parsed.nonce, parsed.ct);
        },
      });
    } catch (e) {
      console.warn('checkGroupReportItems:', e && e.message);
      return notFound();
    }
  }

  /**
   * A new group key sealed to everyone in the group now except `without`, so
   * someone being removed cannot read what is said from here on: they keep
   * the keys to what they already saw. Only the creator's key is accepted by
   * the server, as for every group key. The open view sends under it at once.
   * Returns {epoch, epochKey}, or null when it could not be made.
   */
  async function rotateP2pGroupKey(groupId, without) {
    if (!pqReady() || typeof window.pqDmSeal !== 'function') return null;
    const { obj, blake3 } = await mods();
    // The group's current key number. Only the server's plain "no key yet"
    // (404) means this is the first; any other failure, or a key that cannot
    // be read, makes no key at all: guessing 0 would post a key numbered 1
    // over the group's real one (the batch review, 2026-10-10).
    const current = await _currentEpochOf(groupId, obj);
    if (!current) return null;
    const currentEpoch = current.epoch;
    let members = [];
    try {
      const readNo = _rosterReadStart();
      const r = await groupRead('/api/v2/groups/' + encodeURIComponent(groupId) + '/members', groupId);
      if (!r.ok) return null;
      members = ((await r.json()).members) || [];
      _rosterSeen(groupId, members.map((m) => m && m.pubkey), readNo);
    } catch (e) { return null; }
    const gone = String(without || '').toLowerCase();
    const sealable = [];
    for (const m of members) {
      if (!m || !m.pubkey) continue;
      if (gone && String(m.pubkey).toLowerCase() === gone) continue; // even if the server still lists them
      if (_wasRemoved(groupId, m.pubkey)) continue; // nor anyone else this device removed
      // Only a key from a card that checks out as theirs (key cards, 2026-10-22).
      const kyber = typeof hosKeyCards !== 'undefined' ? await hosKeyCards.memberKey(m) : null;
      if (!kyber) continue;
      sealable.push({ fp: fpFromPubHex(m.pubkey, blake3), kyber_public: kyber });
    }
    const epoch = currentEpoch + 1;
    const epochKey = obj.randomEpochKey();
    // A key that cannot be built, or that the server refuses, is a key that
    // could not be made (the desktop app counts it the same way).
    try {
      const ek = await obj.buildGroupEpochKeyV1({
        groupId, epoch, epochKey, members: sealable, seal: window.pqDmSeal,
        authorPublicKey: authorPub(), sign: signer(), blake3,
      });
      await postObject(ek.submission);
    } catch (e) {
      console.warn('rotateP2pGroupKey:', e && e.message);
      return null;
    }
    const ag = window.activeP2pGroup;
    if (ag && ag.id === groupId) {
      ag.epoch = epoch;
      ag.epochKey = epochKey;
      if (!ag.epochKeys) ag.epochKeys = new Map();
      ag.epochKeys.set(epoch, epochKey);
      ag.fpToName = null; // the roster changed: reload the names next refresh
    }
    return { epoch, epochKey };
  }

  /**
   * Remove someone from a group I created ("Remove them from the group", 10j):
   * a new group key for everyone else first, then the same signed remove a
   * leave posts, with them as the subject. The key goes first so that a key
   * which cannot be made changes nothing: no one is removed yet still able to
   * read. Throws (saying what failed) when either step does not go through.
   */
  async function removeP2pMember(groupId, memberKey) {
    if (!pqReady()) { notReady(); return false; }
    const key = String(memberKey || '').toLowerCase();
    if (!/^[0-9a-f]+$/.test(key) || key.length % 2 !== 0) return false;
    // Counted as removed from the moment their key is being replaced, so the
    // creator's own rekey on open (rekeyIfCreatorNeeds, which seals to the
    // server's list) cannot seal to them while the server still lists them
    // between the new key and the removal.
    const already = _wasRemoved(groupId, key);
    _markRemoved(groupId, key);
    let rotated = null;
    try { rotated = await rotateP2pGroupKey(groupId, key); } catch (e) { rotated = null; }
    if (!rotated) {
      if (!already) _removedMarks(groupId).delete(key); // no one was removed, so they are not left out of later keys
      throw _removeError('no_key', 'a new group key could not be made');
    }
    try {
      await postMemberRemove(groupId, hexToBytes(key));
    } catch (e) {
      // Never the server's own words ("HTTP 500"): the desktop app's sentence.
      // They stay out of every key this device makes: the new one already left them out.
      console.warn('removeP2pMember:', e && e.message);
      throw _removeError('refused', 'the server refused it');
    }
    await loadP2pGroups();
    return true;
  }

  /** An error saying why a removal did not go through: `removeReason`, 'no_key' or 'refused', chooses
   *  the report's line (chat-reports.js groupReportRemove); `message` is for the log. */
  function _removeError(reason, message) {
    const e = new Error(message);
    e.removeReason = reason;
    return e;
  }

  // ── Who this device removed, until the server's list catches up ──
  // Group id -> Map(key (lowercase hex) -> the roster read count when it was
  // marked). Never sealed to by any key this device makes while the server
  // still lists them (between the new key and the removal landing). Once a
  // roster read that began after the mark no longer lists them, the removal
  // has landed and they leave this list: from then the server's roster is the
  // truth, so someone the creator lets back in with a new ticket is sealed to
  // like any new member. (Until 2026-10-10 the mark lasted the whole page
  // visit, so a person let back in was left out of every key this device made
  // until the page was loaded again.) In memory only.
  const _removedFrom = new Map();
  // Counts roster reads (and marks), so a list fetched before someone was
  // marked can never count as the removal having landed.
  let _rosterReads = 0;
  function _removedMarks(groupId) {
    let m = _removedFrom.get(groupId);
    if (!m) { m = new Map(); _removedFrom.set(groupId, m); }
    return m;
  }
  function _wasRemoved(groupId, pubkey) {
    const m = _removedFrom.get(groupId);
    return !!(m && typeof pubkey === 'string' && m.has(pubkey.toLowerCase()));
  }
  /** Mark `key` removed from `groupId` by this device. */
  function _markRemoved(groupId, key) {
    _removedMarks(groupId).set(String(key).toLowerCase(), ++_rosterReads);
  }
  /** A roster read is starting: its number, for _rosterSeen. */
  function _rosterReadStart() {
    return ++_rosterReads;
  }
  /**
   * The server's roster for `groupId`, from a read numbered `readNo`: anyone
   * marked removed before that read began whom it no longer lists has left the
   * group, so the mark goes. `keys` are member keys (hex). A list that does not
   * name me is not one to learn from (the server answers an empty roster when
   * it cannot read its own), so it changes nothing.
   */
  function _rosterSeen(groupId, keys, readNo) {
    const marks = _removedFrom.get(groupId);
    if (!marks || !marks.size || !Array.isArray(keys)) return;
    const listed = new Set(keys.filter((k) => typeof k === 'string').map((k) => k.toLowerCase()));
    if (typeof myKey !== 'string' || !listed.has(myKey.toLowerCase())) return;
    for (const [key, markedAt] of marks) {
      if (readNo > markedAt && !listed.has(key)) marks.delete(key);
    }
  }

  /**
   * The group's current key number, from the server: {epoch, payloadBytes}, with
   * {epoch: 0, payloadBytes: null} only for the server's plain "no key yet"
   * (404). Null for any other failure, or for a key that cannot be read: then
   * nobody may guess the number (a guessed 0 would post a key numbered 1 over
   * the group's real one).
   */
  async function _currentEpochOf(groupId, obj) {
    try {
      const r = await groupRead('/api/v2/groups/' + encodeURIComponent(groupId) + '/epoch', groupId);
      if (r.status === 404) return { epoch: 0, payloadBytes: null, parsed: null };
      if (!r.ok) return null;
      const epochObj = await r.json();
      const payloadBytes = b64ToBytes(epochObj.payload_b64);
      const parsed = obj.parseGroupEpochKeyPayload(payloadBytes);
      const epoch = parsed ? Number(parsed.epoch) : NaN;
      if (!parsed || !Number.isSafeInteger(epoch) || epoch < 1) return null;
      return { epoch, payloadBytes, parsed };
    } catch (e) {
      return null;
    }
  }

  // Fetch my P2P groups + rosters from the relay projection and re-render.
  // Sets `_p2pGroupsFetched` only once a real fetch is attempted (myKey ready)
  //, otherwise the lazy trigger in renderGroupList would burn the flag before
  // identity loads and the groups would never appear until the user interacted
  // (the "no groups on first load" bug).
  // A reply that is not a list (an HTTP error, which fetch does not throw for,
  // or a body without `groups`) keeps the last list: setting it empty would
  // make a group report arriving meanwhile look like one about a group I do
  // not hold, and it would be dropped for good (chat-reports.js).
  async function loadP2pGroups() {
    if (typeof myKey !== 'string' || !myKey) return;
    window._p2pGroupsFetched = true;
    try {
      const readNo = _rosterReadStart();
      const res = await groupRead('/api/v2/groups', 'mine');
      const data = res && res.ok ? await res.json() : null;
      if (data && Array.isArray(data.groups)) {
        window._p2pGroups = data.groups;
        // Each group's roster, as the removal check reads it (removeP2pMember
        // ends here, so a removal that landed is seen at once).
        for (const g of data.groups) if (g && g.group_id) _rosterSeen(g.group_id, g.members, readNo);
      } else {
        window._p2pGroups = window._p2pGroups || [];
      }
    } catch (e) {
      window._p2pGroups = window._p2pGroups || [];
    }
    if (typeof renderGroupList === 'function') renderGroupList();
  }

  // ── Inline group conversation (NO modal) ─────────────────────────────────
  // openP2pGroup loads the group INTO the existing chat center panel, the same
  // way switchChannel loads a channel: header → group name; messages → decrypted
  // E2EE history rendered via the standard addChatMessage; composer → sends to
  // the group via the per-epoch AES-GCM key. No popup, no parallel UI; the
  // chat reuses everything (renderer, styling, scroll, identicons, theme).
  //
  // The modal version (openP2pGroupDialog) is removed, it duplicated the chat
  // UI inside a constrained window AND was hitting an egui-like z-order bug
  // where the backdrop kept landing in front of the modal. Inline is the
  // correct mental model: switching from "#global" to "My Group" is one
  // context change, not a popup.

  // Active P2P-group conversation lives on `window` so the cross-file
  // monkey-patches below can see it without import gymnastics.
  window.activeP2pGroup = null;

  let _p2pPollTimer = null;
  // Dedup key to skip re-rendering identical history (otherwise 4s polling
  // flickers + breaks scroll position).
  let _p2pRenderedKey = '';
  let _p2pRefreshing = false;

  function _stopP2pPoll() {
    if (_p2pPollTimer) { clearInterval(_p2pPollTimer); _p2pPollTimer = null; }
  }

  function _renderP2pPlaceholder(text) {
    if (!window.activeP2pGroup) return;
    const msgsEl = document.getElementById('messages');
    if (!msgsEl) return;
    msgsEl.innerHTML = '<div style="text-align:center;color:var(--text-muted);padding:var(--space-xl);font-size:0.8rem;">' + esc(text) + '</div>';
  }

  function _renderP2pMessages(msgs) {
    if (!window.activeP2pGroup) return;
    const ag = window.activeP2pGroup;
    const msgsEl = document.getElementById('messages');
    if (!msgsEl) return;
    msgsEl.innerHTML = '';
    if (typeof resetMsgStripe === 'function') resetMsgStripe();
    if (typeof seenTimestamps !== 'undefined' && seenTimestamps && typeof seenTimestamps.clear === 'function') seenTimestamps.clear();
    if (typeof messageReactions !== 'undefined' && messageReactions) {
      Object.keys(messageReactions).forEach((k) => delete messageReactions[k]);
    }
    // The lines as drawn, for the search on this device (chat-local-search.js), with a version.
    ag.shown = [];
    ag.shownVersion = (ag.shownVersion || 0) + 1;
    if (msgs.length === 0) {
      msgsEl.innerHTML = '<div style="text-align:center;color:var(--text-muted);padding:var(--space-xl);font-size:0.8rem;">' + esc(i18n.t('chat.groups_web.empty')) + '</div>';
      return;
    }
    for (const m of msgs) {
      const isMe = ag.myFp && m.author_fp === ag.myFp;
      // For non-me messages, all we have on hand is the fingerprint. The author
      // map (member key → display name) is loaded as part of refresh below.
      const labelFromMap = !isMe && ag.fpToName ? ag.fpToName[m.author_fp] : null;
      const authorName = isMe
        ? (window.myName || i18n.t('chat_find.you'))
        : (labelFromMap || (m.author_fp || '').slice(0, 12) + '…');
      const fromKey = isMe ? myKey : (ag.fpToKey && ag.fpToKey[m.author_fp]) || m.author_fp;
      const el = addGroupMessage(authorName, m.text, m.created_at, fromKey, true);
      if (el) ag.shown.push({ from: fromKey, name: authorName, text: m.text, ts: m.created_at });
      markGroupObjectId(el, m.object_id);
      if (!isMe) groupMessageWarnings(el, m.text, fromKey, m.created_at, authorName);
    }
  }

  /**
   * Draw one group message through the channel renderer (app.js
   * addChatMessage), with a file's [[hum:file:v1]] marker drawn as a DM's is
   * (10k, chat-dms.js privateFileHtml): never as its text, which holds the
   * file's key. Returns the row.
   */
  function addGroupMessage(name, text, ts, fromKey, isHistory) {
    if (typeof addChatMessage !== 'function') return null;
    return addChatMessage(name, text, ts, fromKey, isHistory, false, null, null, false, null, { privateFiles: true, privateRow: true });
  }

  /**
   * Put a group message's signed-object id on its row (10j): the author menu's
   * Report reads it there (app.js), so a report to the group's creator names
   * the message the creator can look up in their own copy.
   */
  function markGroupObjectId(el, objectId) {
    if (el && el.dataset && typeof objectId === 'string' && objectId) el.dataset.groupObjectId = objectId;
  }

  /**
   * The warnings a group message matches, under it (step F, 2026-10-10,
   * chat-warnings.js): by whether its author is a friend. Never on my own.
   */
  function groupMessageWarnings(el, text, fromKey, ts, name) {
    if (!el || typeof addMessageSafetyLines !== 'function') return;
    addMessageSafetyLines(el, { text, from: fromKey, ts, context: 'group', name });
  }

  // Populate ag.fpToName + ag.fpToKey by fetching the roster + matching each
  // member's fingerprint. Best-effort: failures are silent (fall back to short fp).
  async function _loadRosterIndex(ag) {
    try {
      const readNo = _rosterReadStart();
      const r = await groupRead('/api/v2/groups/' + encodeURIComponent(ag.id) + '/members', ag.id);
      if (!r.ok) return;
      const data = await r.json();
      _rosterSeen(ag.id, (data.members || []).map((m) => m && m.pubkey), readNo);
      const { blake3 } = await mods();
      ag.fpToName = {};
      ag.fpToKey = {};
      for (const m of (data.members || [])) {
        if (!m.pubkey) continue;
        const h = blake3(hexToBytes(m.pubkey));
        let fp = '';
        for (let i = 0; i < 16; i++) fp += h[i].toString(16).padStart(2, '0');
        ag.fpToKey[fp] = m.pubkey;
        // For now we don't have a name lookup here, peerData might have one
        // if they've been seen on the relay. Fall back to short pubkey.
        const peer = (typeof peerData !== 'undefined' && peerData) ? peerData[m.pubkey] : null;
        ag.fpToName[fp] = (peer && peer.display_name) || (m.pubkey.slice(0, 8) + '…');
      }
    } catch (e) { /* best effort */ }
  }

  /**
   * Is there a newer group key than the one `ag` sends under (the creator
   * made one, as after removing someone)? When it is sealed to me, switch to
   * it: sending uses it from now on, and it joins the keys history is opened
   * with. True when it switched. A newer key not sealed to me (I was removed)
   * changes nothing here; the server refuses my posts then anyway.
   */
  async function _adoptNewerEpoch(ag) {
    if (!ag || !pqReady() || typeof window.pqDmOpen !== 'function' || !myKyberSecret) return false;
    try {
      const r = await groupRead('/api/v2/groups/' + encodeURIComponent(ag.id) + '/epoch', ag.id);
      if (!r.ok) return false;
      const epochObj = await r.json();
      const { obj } = await mods();
      const payload = b64ToBytes(epochObj.payload_b64);
      const parsed = obj.parseGroupEpochKeyPayload(payload);
      const newer = parsed ? Number(parsed.epoch) : NaN;
      if (!Number.isSafeInteger(newer) || newer <= (Number(ag.epoch) || 0)) return false;
      const fp = ag.myFp || await myFingerprint();
      const opened = await obj.openGroupEpochKey(payload, fp, window.pqDmOpen, myKyberSecret);
      if (!opened || !opened.epochKey || !(Number(opened.epoch) > (Number(ag.epoch) || 0))) return false;
      if (window.activeP2pGroup !== ag) return false; // the view changed meanwhile
      ag.epoch = Number(opened.epoch);
      ag.epochKey = opened.epochKey;
      if (!ag.epochKeys) ag.epochKeys = new Map();
      ag.epochKeys.set(ag.epoch, opened.epochKey);
      ag.fpToName = null; // the roster changed with it: reload the names next refresh
      return true;
    } catch (e) {
      return false;
    }
  }

  async function _p2pRefresh() {
    const ag = window.activeP2pGroup;
    if (!ag || _p2pRefreshing) return;
    _p2pRefreshing = true;
    try {
      // === Fire every independent load CONCURRENTLY ===
      // Previously this ran as 3–4 sequential relay round-trips (roster → key →
      // messages, + a creator's group_v1 + rekey check), that serial chain is
      // the 1–3s "Loading…" stall on first open. They have NO fetch-layer
      // dependency; only *decryption* needs the epoch key, and that's local.
      if (!ag.myFp) ag.myFp = (await myFingerprint().catch(() => '')) || '';

      const rosterP = ag.fpToName ? Promise.resolve() : _loadRosterIndex(ag);
      const rawP = _fetchGroupMessagesRaw(ag.id);            // GET messages (no decrypt yet)
      // With a key in hand, still ask on every refresh whether there is a newer
      // one (as the desktop app does on each load): after the creator removes
      // someone, everyone else must send under the new key at once, never on
      // under the old one the removed person still holds.
      const keyP = ag.epochKey
        ? _adoptNewerEpoch(ag)
        : fetchAllEpochKeys(ag.id).then((all) => {
            if (all) {
              ag.epochKeys = all.map;        // epoch → key, for decrypting the full multi-epoch history
              ag.epoch = all.latestEpoch;    // latest epoch + key, for sending new messages
              ag.epochKey = all.latestKey;
            }
          });

      await rosterP;
      await keyP;

      // Creator-only re-key (seals the epoch to members who joined since the last
      // rotation). Rare churn event + only the creator acts, so run it as a
      // NON-BLOCKING follow-up, it must never delay the first paint. The
      // creator's OWN key always exists from group creation, so deferring this
      // can't blank the creator's own view; it only (re)issues the key so new
      // joiners can read. Self-gates via ag.rekeyChecked (once per open).
      if (!ag.rekeyChecked) {
        ag.rekeyChecked = true;
        rekeyIfCreatorNeeds(ag.id).then((rekey) => {
          if (!rekey || !window.activeP2pGroup || window.activeP2pGroup.id !== ag.id) return;
          ag.epoch = rekey.epoch;
          ag.epochKey = rekey.epochKey;
          if (!ag.epochKeys) ag.epochKeys = new Map();
          ag.epochKeys.set(rekey.epoch, rekey.epochKey);  // new epoch joins the decrypt map
          ag.fpToName = null;     // roster changed → reload the name map next tick
          _p2pRenderedKey = '';   // repaint under the new key
          if (typeof addSystemMessage === 'function') {
            addSystemMessage(i18n.tn('chat.groups_web.rotated', rekey.addedCount));
          }
        }).catch((e) => console.warn('rekey check:', e));
      }

      if (!ag.epochKey) {
        try { await rawP; } catch {}   // drain the in-flight messages fetch
        _renderP2pPlaceholder(i18n.t('chat.groups_web.no_key'));
        _p2pRenderedKey = ''; // so the next refresh repaints when the key shows up
        return;
      }
      // No direct channels to the members here (step E: they would show each
      // member your address); the fetch below is how their messages arrive.
      // (3) Decrypt + render (the log was fetched concurrently above; skip the
      //     repaint if nothing changed). Each message opens under the key for its
      //     OWN epoch (history spans epochs after a re-key); fall back to the
      //     latest key for any epoch not in the map.
      const msgs = await _decryptGroupMessages(await rawP, (epoch) => (ag.epochKeys && ag.epochKeys.get(epoch)) || ag.epochKey);
      msgs.sort((a, b) => (a.created_at || 0) - (b.created_at || 0));
      const key = msgs.map((m) => (m.author_fp || '') + ':' + (m.created_at || 0)).join('|');
      if (key === _p2pRenderedKey) return;
      _p2pRenderedKey = key;
      _renderP2pMessages(msgs);
    } finally {
      _p2pRefreshing = false;
    }
  }

  /**
   * Switch the main chat to the given P2P group as if it were a channel.
   * Returns immediately (no awaits before view changes), the data load
   * runs in the background and populates the panel when it arrives.
   */
  function openP2pGroup(groupId, name) {
    if (!pqReady()) { notReady(); return; }
    // A reply belongs to the view it was made in: a new view starts without
    // one (app.js), so a reply begun elsewhere never rides a group message
    // and one begun here never rides a post elsewhere.
    if (typeof clearReplyTarget === 'function') clearReplyTarget();
    // (a) Clear competing contexts (DM, legacy group). Leave `activeChannel`
    //     untouched so switching back to a channel restores it.
    if (typeof activeDmPartner !== 'undefined') { activeDmPartner = null; activeDmPartnerName = ''; }
    if (typeof activeGroupId !== 'undefined') { activeGroupId = null; activeGroupName = ''; }
    window.activeP2pGroup = { id: groupId, name: name || '', epoch: 0, epochKey: null, epochKeys: null, myFp: '', fpToName: null, fpToKey: null };
    _p2pGroupSeenObjIds.clear(); // fresh dedup set per opened group
    // The address names no group (app.js syncChatAddress, docs/design/navigation.md 10.1): /chat.
    if (typeof syncChatAddress === 'function') syncChatAddress();

    // (b) Sidebar: switch to Groups tab + redraw lists so highlights reflect state.
    if (typeof switchSidebarTab === 'function') switchSidebarTab('groups', true);
    if (typeof renderChannelList === 'function') renderChannelList();
    if (typeof renderDmList === 'function') renderDmList();
    if (typeof renderGroupList === 'function') renderGroupList();

    // (c) What belongs to the room left behind goes: its pins, and who can read it (chat-messages.js).
    if (typeof leaveRoomForPrivateView === 'function') leaveRoomForPrivateView();

    // (d) Header, name + invite link (no parallel modal, just a tiny inline link).
    const header = document.getElementById('channel-header');
    if (header) {
      const displayName = name || groupId.slice(0, 8);
      header.style.display = 'block';
      // Native's group header (chat.rs draw_center_panel): Back, the group's name in the group
      // ink at the heading size, "end-to-end encrypted" small and muted, and Copy invite.
      header.innerHTML = '<button type="button" class="hos-button ghost ch-back" ' + hosOn.attr('click', 'switchChannel(\'global\')') + ' data-tip-desc="' + esc(i18n.t('chat.groups_web.back_hint')) + '">' + esc(i18n.t('chat.page.back')) + '</button>' +
        '<span class="ch-name ch-group">' + esc(displayName) + '</span>' +
        '<span class="ch-desc">' + esc(i18n.t('chat.phone.encrypted')) + ' · ' +
        '<a href="#" id="p2pg-header-invite" style="color:var(--accent);text-decoration:none;">' + esc(i18n.t('chat.left_panel.copy_invite_ticket')) + '</a></span>';
      const inv = header.querySelector('#p2pg-header-invite');
      if (inv) inv.onclick = async (e) => {
        e.preventDefault();
        inv.textContent = i18n.t('chat.groups_web.minting');
        try {
          const ticket = await createP2pInvite(groupId, displayName);
          if (ticket) {
            try {
              await navigator.clipboard.writeText(ticket);
              if (typeof addSystemMessage === 'function') addSystemMessage(i18n.t('chat.groups_web.ticket_on_clipboard'));
            } catch {
              window.prompt(i18n.t('chat.groups_web.copy_prompt'), ticket);
            }
          }
        } catch (err) {
          if (typeof addNotice === 'function') addNotice(i18n.t('chat.p2p_groups.invite_failed', { error: err.message }), 'red', 6);
        } finally {
          inv.textContent = i18n.t('chat.left_panel.copy_invite_ticket');
        }
      };
    }

    // (e) Clear messages, set group context (group tint), show Loading until
    //     the first refresh paints (or the placeholder if no key yet).
    const msgsEl = document.getElementById('messages');
    if (msgsEl) {
      msgsEl.innerHTML = '<div style="text-align:center;color:var(--text-muted);padding:var(--space-xl);font-size:0.8rem;">' + esc(i18n.t('chat.rows.group_loading')) + '</div>';
      msgsEl.dataset.ctx = 'group';
    }
    if (typeof resetMsgStripe === 'function') resetMsgStripe();

    // (f) Composer.
    const input = document.getElementById('msg-input');
    const sendBtn = document.getElementById('send-btn');
    if (input) {
      input.disabled = false;
      input.placeholder = i18n.t('chat.composer_hint.group_encrypted', { name: name || i18n.t('chat.composer_hint.group') }); // native's hint
      try { input.focus(); } catch {}
    }
    if (sendBtn) sendBtn.disabled = false;
    // The attach button follows Files in messages (chat-messages.js).
    if (typeof updateAttachButton === 'function') updateAttachButton();

    // (g) Reset dedup so the first refresh paints.
    _p2pRenderedKey = '';

    // (h) Kick off the first refresh in the background + start polling.
    _p2pRefresh();
    _stopP2pPoll();
    _p2pPollTimer = setInterval(_p2pRefresh, 4000);

    if (typeof closeSidebars === 'function' && typeof isMobile === 'function' && isMobile()) closeSidebars();
  }

  /** Called when switching away from a P2P group (channel, DM, legacy group). */
  function closeP2pGroup() {
    _stopP2pPoll();
    _p2pRenderedKey = '';
    // A reply made in the group stays in the group (app.js clearReplyTarget).
    if (window.activeP2pGroup && typeof clearReplyTarget === 'function') clearReplyTarget();
    if (window.activeP2pGroup) window.activeP2pGroup = null;
  }

  // ── Cross-file hooks ────────────────────────────────────────────────────
  // chat-groups-p2p.js loads AFTER chat-social.js (see index.html), so our
  // wrappers run BEFORE chat-social's already-wrapped versions and close the
  // P2P context before any channel/DM/legacy-group switch happens.
  if (typeof switchChannel === 'function') {
    const _origSwitchChannelP2p = switchChannel;
    // eslint-disable-next-line no-global-assign
    switchChannel = function (channelId) {
      closeP2pGroup();
      return _origSwitchChannelP2p(channelId);
    };
  }
  if (typeof openDmConversation === 'function') {
    const _origOpenDmP2p = openDmConversation;
    // eslint-disable-next-line no-global-assign
    openDmConversation = function () {
      closeP2pGroup();
      return _origOpenDmP2p.apply(this, arguments);
    };
  }
  if (typeof openGroup === 'function') {
    const _origOpenGroupP2p = openGroup;
    // eslint-disable-next-line no-global-assign
    openGroup = function () {
      closeP2pGroup();
      return _origOpenGroupP2p.apply(this, arguments);
    };
  }
  /** Can the group on screen take a message now? Says why not (no group key yet). */
  function p2pGroupCanSend(ag = window.activeP2pGroup) {
    if (!ag) return false;
    if (!ag.epochKey) {
      if (typeof addNotice === 'function') addNotice(i18n.t('chat.groups_web.waiting_key'), 'orange', 6);
      return false;
    }
    return true;
  }

  /**
   * Send `text` as an encrypted message in the group on screen, or in `ag`, the
   * one that was as Send was pressed (BUG-749): a typed message, or a file's
   * [[hum:file:v1]] marker (chat-ui.js sendComposedContent routes the attachment
   * paths here, 10k). True when it was sent; false (having said why) when it was not.
   */
  async function sendToActiveP2pGroup(text, ag = window.activeP2pGroup) {
    if (!ag || !text) return false;
    if (!p2pGroupCanSend(ag)) return false;
    try {
      await sendGroupMessage(ag.id, ag.epoch || 1, ag.epochKey, text);
    } catch (e) {
      if (typeof addNotice === 'function') addNotice(i18n.t('chat.p2p_groups.send_failed', { error: e.message }), 'red', 6);
      return false;
    }
    // A group message carries no reply: the reply bar, if one was open, has
    // done its job here and never goes on to a post anywhere else (app.js).
    if (typeof clearReplyTarget === 'function') clearReplyTarget();
    // Optimistic local echo so the user sees their message land
    // immediately, the next poll-refresh reconciles with what the relay
    // stored (dedup by author_fp + created_at).
    if (window.activeP2pGroup && window.activeP2pGroup.id === ag.id) addGroupMessage(window.myName || i18n.t('chat_find.you'), text, Date.now(), myKey, false);
    _p2pRefresh();
    return true;
  }

  // sendMessage routing: when a P2P group is active, the composer sends to it.
  if (typeof sendMessage === 'function') {
    const _origSendMsgP2p = sendMessage;
    // eslint-disable-next-line no-global-assign
    sendMessage = async function () {
      const ag = window.activeP2pGroup;
      if (!ag) return _origSendMsgP2p.apply(this, arguments);
      const input = document.getElementById('msg-input');
      const sendBtn = document.getElementById('send-btn');
      if (!input) return;
      const text = (input.value || '').trim();
      if (!text) return;
      // A typed /claim goes to the server alone, never to the group (app.js takeTypedClaim, loaded
      // before this file, the owner review's finding 6; were it missing, this throws and nothing
      // is sent).
      if (takeTypedClaim(text)) {
        input.value = '';
        input.style.height = 'auto';
        return;
      }
      // Nor does any other command: the website's own runs here, the rest are for rooms.
      if (takeWebsiteCommand(text) || stopPrivateCommand(text)) return;
      // Never my recovery phrase (step F, chat-warnings.js): stopped, the text stays to edit.
      if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(text)) return;
      if (!p2pGroupCanSend(ag)) return;
      input.disabled = true;
      if (sendBtn) sendBtn.disabled = true;
      try {
        if (await sendToActiveP2pGroup(text, ag) && input.value.trim() === text) {
          input.value = '';
          input.style.height = 'auto';
        }
      } finally {
        input.disabled = false;
        if (sendBtn) sendBtn.disabled = false;
        try { input.focus(); } catch {}
      }
    };
  }

  window.createP2pGroup = createP2pGroup;
  window.createP2pInvite = createP2pInvite;
  window.joinP2pGroupByTicket = joinP2pGroupByTicket;
  window.leaveP2pGroup = leaveP2pGroup;
  window.disbandP2pGroup = disbandP2pGroup;
  window.removeP2pMember = removeP2pMember;
  window.p2pGroupCreatorKey = p2pGroupCreatorKey;
  window.checkGroupReportItems = checkGroupReportItems;
  window.loadP2pGroups = loadP2pGroups;
  window.openP2pGroup = openP2pGroup;
  window.closeP2pGroup = closeP2pGroup;
  // 10k: chat-ui.js sendComposedContent sends a file's marker to the group on
  // screen through these (and chat-messages.js asks before uploading).
  window.sendToActiveP2pGroup = sendToActiveP2pGroup;
  window.p2pGroupCanSend = p2pGroupCanSend;
  // Phase 3: chat-p2p.js's onDCMessage dispatches `p2p_group_obj` frames here.
  window.handleP2pGroupObj = handleP2pGroupObj;
  // Back-compat alias: anything still calling the old name gets routed into
  // the inline flow (no modal). Members arg ignored, roster is fetched
  // server-side now.
  window.openP2pGroupDialog = function (groupId, name) { return openP2pGroup(groupId, name); };
})();
