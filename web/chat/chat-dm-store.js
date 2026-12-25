// ── chat-dm-store.js ──────────────────────────────────────────────────────
// Local encrypted DM history (sealed-sender cutover, 2026-08-23).
//
// The relay's dm_mailbox is a delivery window: envelopes carry no sender
// and expire after the server's TTL. Long-term DM history therefore lives
// HERE, in IndexedDB, with every record body AES-GCM-encrypted under a
// seed-derived key (crypto.js getDmStoreKey) — a copied IndexedDB is
// unreadable without the seed, which genuinely protects wrapped-key users.
//
// Scope: one logical store per (identity, server), keyed by a SHA-256 tag
// so neither the identity nor the server URL appears in IndexedDB in the
// clear. The mailbox fetch high-water mark is per scope (row ids are
// per-relay).
//
// Depends on: crypto.js (getDmStoreKey). Loaded before app.js so the
// message handlers can use it. All methods are safe to call before
// init() — they no-op / return empties. The Recovery page loads this file
// without crypto.js: it reads the store read-only (init's `readOnly`) and
// supplies window.getDmStoreKey itself, the same key derived from the same
// seed (/shared/pq-relay-auth.js getPqDmStoreKey).
// ─────────────────────────────────────────────────────────────────────────

// Passes kept per friend whose answer never came (10l, passSending); older
// ones are withdrawn. The desktop app's UNANSWERED_KEPT in src/net/dm_store.rs.
const PASSES_UNSURE_KEPT = 4;
// Choice notes (10n) remembered by signature hash, so each is applied once.
// They come from the person's own clicks, so this is years of them.
const SELF_NOTES_REMEMBERED = 4096;
// The scratch pad's notes kept (10n N8; the desktop app's SCRATCHPAD_KEPT).
const SCRATCH_KEPT = 500;

const hosDmStore = {
  _db: null,
  _key: null,          // CryptoKey (AES-GCM, non-extractable)
  scope: null,         // SHA-256 hex tag of `${me}\n${server}`
  me: null,            // our identity hex
  highWater: 0,        // last fetched mailbox row id for this scope
  conversations: new Map(), // peer -> [{from,to,ts,text,sig,dedupe}] sorted by ts
  lastRead: {},        // peer -> ts
  _seen: new Set(),    // dedupe tags in memory
  // ── Client-side social graph (follows removal, 2026-08-24): the server
  // stores no edges; these sets ARE the user's social state, persisted in
  // the encrypted meta box and built from sealed control messages.
  following: new Set(),
  followers: new Set(),
  // peer -> when I last made them a friend (a follow or a contact request), here or on another device
  // of mine: a block since lifted takes back nothing given since (chat-privacy.js takeBackFrom). A pass
  // alone sets no date: my devices renew passes by themselves.
  befriendedAt: {},
  // ── Friendship passes v3 (v2 2026-10-09, blocking-and-safe-mode.md 10b; v3
  // 2026-11-21). Saved under new names each time (passesFromV3 / passesSentV3 /
  // passesUnsureV3): the v1 certsFrom / certsSent and the v2 passesFrom /
  // passesSent / passesUnsure a store from before holds (passes naming the
  // server's did:hum, which no relay takes now: a pass names the address the
  // page opened) are not read, so they are gone on the next save and the pass
  // sweep (chat-social.js sweepFriendPasses) mints v3 for every mutual follow. A
  // withdrawal still waiting (serials only) keeps its name and still goes out.
  passServer: '',      // did:hum of the server these passes were given on (a changed one voids them)
  certsFrom: {},       // peer -> the pass THEY gave ME (v3 JSON), presented whenever I reach them
  certsSent: {},       // peer -> [{serial, may, at}] passes I gave them that still stand (`at`: when each was signed, ms)
  withdrawalsPending: [], // serials I withdrew that the relay has not confirmed yet
  // ── A pass counts as given only once the server took it (10l, 2026-10-10).
  // A pass is in certsSent only after the relay's `dm_put_ok`. Until then it
  // waits here: sent, perhaps given. The relay may have stored it without the
  // answer reaching this page (30 seconds of silence, a closed socket, a
  // reload), and a pass nobody knows was given could never be withdrawn: after
  // an Unfollow that friend could still reach me with it. So each one is kept
  // until the server answers or it is withdrawn: Unfollow and Block withdraw
  // these too, and a pass the server did take withdraws every other one still
  // waiting for that friend (they hold the taken one, so none is needed).
  passesUnsure: {},    // peer -> [{serial, may, at}] passes sent that the relay has not said it took
  // ── The choice for each friend (10n, 2026-10-10, blocking-and-safe-mode.md) ──
  // What I chose each friend's pass to let them do (the ticks on "People I
  // choose", 10c-ii), with when it was made (ms). The same on every device of
  // mine: a choice made here goes to my other devices as a sealed note to
  // myself (chat-social.js), one made there arrives the same way, and the
  // newest wins everywhere (friend-pass.js choiceWins). The passes follow it:
  // a pass granting beyond it is withdrawn, and the sweep gives a friend who
  // holds none carrying it a new one. It stays when a pass carrying it is
  // taken (until 10n it was cleared then, and rebuilt from echoes of passes,
  // which arrive late, out of order, or never). Unfollow and Block clear it: an
  // empty `may` with the time they were made, kept so an older note cannot
  // bring it back, and a friendship begun again starts from the defaults. No
  // entry means the defaults.
  passChoice: {},      // peer -> {may, at}
  // Choice notes not sent yet (made while not connected, or before the
  // identity could seal one), at most one per friend, a newer replacing an
  // older: [{peer, may, at}]. They go first on the next connection, before
  // that friend's withdrawals and passes.
  choiceNotesPending: [],
  // Follows and unfollows not sent yet (made while not connected): both copies, to
  // them and to my own mailbox for my other devices, wait: [{peer, on, at}].
  followsPending: [],
  // Signature hashes of the choice notes applied or sent here, newest last, at
  // most SELF_NOTES_REMEMBERED: each note is applied once.
  selfNotesSeen: [],
  // ── Passes across my own devices (10m R3, 2026-10-10) ──
  // Friends whose pass another of my devices withdrew (the relay's
  // `cert_revoked` for a serial this device held and did not withdraw itself),
  // leaving them none from me (withdrawalConfirmed). That device made a choice
  // this one may not have seen yet, so this one gives them no pass by itself
  // until it hears what it was (its choice note, or the echo of a pass to
  // them) or the person decides here (ticks, follow, accept): nothing
  // withdrawn is ever given back by a device that did not see the choice.
  passChangedElsewhere: {}, // peer -> when it was marked (ms)
  // ── Contact requests ("who can reach me", step B, 2026-10-09, 10c): people
  // who asked to reach me, shown by name only with Accept and Ignore, keyed by
  // their (signed) key. `pass` is the pass their request carried, which my
  // reply presents to their relay on Accept; null for a DM my settings refused
  // (no pass came with it). Never holds any text.
  contactRequests: {}, // key -> {key, name, pass, ts}
  // ── Blocked people (step C, 2026-10-09, blocking-and-safe-mode.md 10d): one
  // mark for each person ever blocked, the same on every device of mine
  // (/shared/block.js, which every rule about them is in). Kept here, encrypted;
  // chat-privacy.js exchanges a sealed copy with the server.
  blockMarks: {},      // id -> [when blocked, when unblocked, name]
  blocksLost: false,   // what this browser kept could not be read, so the marks started again
  // ── The scratch pad (10n N8, 2026-10-10): its notes, oldest first, at most
  // SCRATCH_KEPT, each {content, timestamp, replyTo?} (every note is mine, so
  // no key is kept on each: a key is 3,904 characters). Kept here, encrypted,
  // for this identity on this server, in their own record beside the meta box
  // (so the box written on every pass change does not carry them). Until 10n
  // they sat in localStorage `hos_scratch_msgs`, in the clear, file keys and
  // all, shared by every identity in the browser.
  scratch: [],
  _scratchSaving: null, // the save in progress (one at a time; changes meanwhile go in the next)
  _scratchDirty: false,
  // ── Warnings on messages (step F, 2026-10-10, blocking-and-safe-mode.md
  // 10g): the Safety switch, On unless the person turned it off. Kept here,
  // encrypted, with the block list.
  warningsOn: true,
  // ── Reports about my groups (10j, 2026-10-10, blocking-and-safe-mode.md):
  // reports members of a group I created sent me, each item already checked
  // against my own copy of the group. Kept here, encrypted, until I dismiss
  // them; never sent to any server.
  groupReports: {},    // id -> {id, from, ts, group_id, group_name, target, reason, note, items, removed}
  // ── The outbox (2026-11-30, chat-outbox.js): direct messages written that the server has not
  // taken yet, oldest first, as their two SEALED puts only ({ref, peer, ts, toThem, toMe}); and
  // why the server refused one of mine ("peer\nts" -> its reason word), so it still says so.
  outbox: [],
  notSent: {},
  // ── Key cards (2026-10-22, docs/design/key-cards.md): the Kyber768 key of
  // each person I sealed anything to, from a key card I checked myself
  // (signed by their own identity key), and keys that changed and wait for me
  // to accept them (/shared/key-card.js take). For this IDENTITY, not this
  // server (a card is good on every server): its own encrypted record, scope
  // SHA-256 of `${me}\nkey-pins`. The desktop app's src/net/key_pins.rs.
  keyCards: { pins: {}, changes: {} },
  // Bumped whenever the messages a search reads change (loaded, a message kept, a conversation
  // deleted, a scratch pad note kept or cleared): the search on this device (chat-local-search.js)
  // tags what it found with it and searches again when it moves, as the app's DmStore::version.
  version: 0,
  _pinsScope: null,
  _pinsSaving: null,
  _pinsDirty: false,
  // The meta box's save in progress: one at a time, each of the state as it is when it starts,
  // the scratch pad's way (changes meanwhile go in one more save after it). Each save waits on its
  // own encryption, and WebCrypto promises no order between its calls, so two at once could land
  // in either order, and an older box landing last put old state back on the next load (every
  // connection loads the store again): a waiting choice note sent after Block had dropped it, a
  // block's note never sent, a withdrawal lost (BUG-528; scripts/tests/choice-web.test.js).
  _metaSaving: null,
  _metaDirty: false,
  // Counts every change made here, so init() can tell whether one was made while it read the records.
  _changes: 0,

  async _sha256hex(s) {
    const d = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(s));
    return Array.from(new Uint8Array(d)).map((b) => b.toString(16).padStart(2, '0')).join('');
  },

  _openDb() {
    return new Promise((resolve, reject) => {
      const req = indexedDB.open('humanity_dms', 1);
      req.onupgradeneeded = () => {
        const db = req.result;
        if (!db.objectStoreNames.contains('msgs')) {
          const msgs = db.createObjectStore('msgs', { keyPath: 'k' });
          msgs.createIndex('scope', 'scope', { unique: false });
        }
        if (!db.objectStoreNames.contains('meta')) {
          db.createObjectStore('meta', { keyPath: 'scope' });
        }
      };
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => reject(req.error);
    });
  },

  async _encrypt(obj) {
    const iv = crypto.getRandomValues(new Uint8Array(12));
    const ct = new Uint8Array(await crypto.subtle.encrypt(
      { name: 'AES-GCM', iv }, this._key,
      new TextEncoder().encode(JSON.stringify(obj))));
    return { iv: Array.from(iv), ct: Array.from(ct) };
  },

  async _decrypt(box, key = this._key) {
    try {
      const plain = await crypto.subtle.decrypt(
        { name: 'AES-GCM', iv: new Uint8Array(box.iv) }, key,
        new Uint8Array(box.ct));
      return JSON.parse(new TextDecoder().decode(plain));
    } catch { return null; } // wrong seed / corrupt record → skip
  },

  /**
   * Seal a small record with this store's key, and open one (device-to-device
   * big files keep each transfer's record this way, chat-file-transfer.js):
   * null when the store is not ready or the box does not open.
   */
  async sealBox(obj) {
    if (!this.ready || this.readOnly) return null;
    try { return await this._encrypt(obj); } catch { return null; }
  },
  async openBox(box) {
    if (!this.ready || !box) return null;
    return this._decrypt(box);
  },

  _tx(store, mode) {
    return this._db.transaction(store, mode).objectStore(store);
  },

  _idb(req) {
    return new Promise((resolve, reject) => {
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => reject(req.error);
    });
  },

  // True when this page only reads the store (init's `readOnly`): nothing is ever written.
  readOnly: false,

  /** Everything stored for this identity on this server, read to the side: the store's fields as init() puts
   *  them in, together. */
  async _read(key, meHex, scope, pinsScope) {
    const next = {
      _key: key, me: meHex, scope, _pinsScope: pinsScope,
      conversations: new Map(), _seen: new Set(), lastRead: {}, highWater: 0,
      following: new Set(), followers: new Set(), befriendedAt: {}, passServer: '', certsFrom: {}, certsSent: {},
      withdrawalsPending: [], passesUnsure: {}, passChoice: {}, choiceNotesPending: [], followsPending: [],
      selfNotesSeen: [], passChangedElsewhere: {}, contactRequests: {}, blockMarks: {}, blocksLost: false,
      warningsOn: true, groupReports: {}, outbox: [], notSent: {}, scratch: [], keyCards: { pins: {}, changes: {} },
    };
    const record = (of) => this._idb(this._tx('meta', 'readonly').get(of)).catch(() => null);
    const isMap = (v) => !!v && typeof v === 'object';
    // Meta first (high-water + read marks + social sets).
    const meta = await record(scope);
    if (meta) {
      next.highWater = Number(meta.hw) || 0;
      const m = meta.box ? await this._decrypt(meta.box, key) : null;
      next.blocksLost = !!meta.box && !m;
      if (m) {
        if (m.lastRead) next.lastRead = m.lastRead;
        if (Array.isArray(m.following)) next.following = new Set(m.following);
        if (Array.isArray(m.followers)) next.followers = new Set(m.followers);
        if (typeof m.passServer === 'string') next.passServer = m.passServer;
        if (isMap(m.passesFromV3)) next.certsFrom = m.passesFromV3;
        if (isMap(m.passesSentV3)) next.certsSent = m.passesSentV3;
        if (isMap(m.passesUnsureV3)) next.passesUnsure = m.passesUnsureV3;
        if (typeof m.warningsOn === 'boolean') next.warningsOn = m.warningsOn;
        for (const list of ['withdrawalsPending', 'choiceNotesPending', 'followsPending', 'selfNotesSeen', 'outbox']) {
          if (Array.isArray(m[list])) next[list] = m[list];
        }
        for (const map of ['befriendedAt', 'passChoice', 'passChangedElsewhere', 'contactRequests', 'blockMarks', 'groupReports', 'notSent']) {
          if (isMap(m[map])) next[map] = m[map];
        }
      }
    }
    // The key cards I pinned, this identity's on every server (read-only pages read them too:
    // the Recovery page seals to them).
    const pinned = await record(pinsScope);
    const p = pinned && pinned.box ? await this._decrypt(pinned.box, key) : null;
    if (p && isMap(p.pins)) next.keyCards.pins = p.pins;
    if (p && isMap(p.changes)) next.keyCards.changes = p.changes;
    if (this.readOnly) return next;
    // The scratch pad's notes (10n N8), in their own encrypted record.
    const pad = await record(`${scope}:scratch`);
    const notes = pad && pad.box ? await this._decrypt(pad.box, key) : null;
    if (Array.isArray(notes)) next.scratch = notes.slice(-SCRATCH_KEPT);
    // All records in this scope.
    const rows = await this._idb(this._tx('msgs', 'readonly').index('scope').getAll(scope)).catch(() => []);
    for (const row of rows || []) {
      const m = await this._decrypt(row, key);
      if (!m || !m.dedupe || next._seen.has(m.dedupe)) continue;
      next._seen.add(m.dedupe);
      const peer = m.from === meHex ? m.to : m.from;
      if (!next.conversations.has(peer)) next.conversations.set(peer, []);
      next.conversations.get(peer).push(m);
    }
    for (const list of next.conversations.values()) list.sort((a, b) => a.ts - b.ts);
    return next;
  },

  /**
   * Load (or start empty) the store for this identity on this server. Everything is read to the side
   * (_read) and put in at once, so nothing done meanwhile is wiped: until 2026-12-25 the state was emptied
   * first, and a message written in that moment never went, though it read as sent (BUG-750).
   *
   * `opts.readOnly` (the Recovery page): load only the encrypted meta
   * box (the passes, follows and settings), never the message records, and
   * never write. Chat owns the store; a write from another page would put that
   * page's older copy of the meta box over Chat's newer one, and a page that
   * only needs a friend's pass has no business decrypting the messages.
   */
  async init(meHex, serverUrl, opts) {
    try {
      this.readOnly = !!(opts && opts.readOnly);
      const keyPromise = (typeof window.getDmStoreKey === 'function') ? window.getDmStoreKey() : null;
      if (!keyPromise || !meHex) return false;
      const key = await keyPromise;
      if (!key) { this._key = key; return false; }
      const scope = await this._sha256hex(`${meHex}\n${serverUrl || ''}`);
      const pinsScope = await this._sha256hex(`${meHex}\nkey-pins`);
      this._db = this._db || await this._openDb();
      // Read what the last save stored: wait for the saves still going.
      while (this._metaSaving || this._pinsSaving || this._scratchSaving) {
        await Promise.all([this._metaSaving, this._pinsSaving, this._scratchSaving].map((p) => p && p.catch(() => {})));
      }
      const before = this._changes;
      const next = await this._read(key, meHex, scope, pinsScope);
      // Changed here while that was read (a message written, somebody blocked): what this page holds is
      // the newest, and its save goes out by itself.
      if (this.ready && this._key === key && this.scope === scope && this._changes !== before) return true;
      Object.assign(this, next);
      this.version += 1;
      return true;
    } catch (e) {
      console.warn('hosDmStore.init failed:', e && e.message);
      return false;
    }
  },

  get ready() { return !!(this._db && this._key && this.scope); },

  /** Write the meta box, one write at a time (see `_metaSaving`). The promise ends once a write
   *  holding every change made so far is stored (a save already going loops until it has one). */
  _persistMeta() {
    if (!this.ready || this.readOnly) return Promise.resolve();
    this._changes += 1;
    if (this._metaSaving) {
      this._metaDirty = true;
      return this._metaSaving || Promise.resolve();
    }
    const run = async () => {
      try {
        do {
          this._metaDirty = false;
          if (!this.ready || this.readOnly) break;
          const scope = this.scope;
          const hw = this.highWater;
          const box = await this._metaBox();
          await this._idb(this._tx('meta', 'readwrite').put({ scope, hw, box })).catch(() => {});
        } while (this._metaDirty);
      } finally {
        this._metaSaving = null;
      }
    };
    this._metaSaving = run();
    return this._metaSaving;
  },

  /** The meta box's sealed record of the state as it is now. */
  _metaBox() {
    return this._encrypt({
      lastRead: this.lastRead,
      following: Array.from(this.following),
      followers: Array.from(this.followers),
      befriendedAt: this.befriendedAt,
      passServer: this.passServer,
      passesFromV3: this.certsFrom,
      passesSentV3: this.certsSent,
      withdrawalsPending: this.withdrawalsPending,
      passesUnsureV3: this.passesUnsure,
      passChoice: this.passChoice,
      choiceNotesPending: this.choiceNotesPending,
      followsPending: this.followsPending,
      selfNotesSeen: this.selfNotesSeen,
      passChangedElsewhere: this.passChangedElsewhere,
      contactRequests: this.contactRequests,
      blockMarks: this.blockMarks,
      warningsOn: this.warningsOn,
      groupReports: this.groupReports,
      outbox: this.outbox,
      notSent: this.notSent,
    });
  },

  // ── Social graph API (follows removal, 2026-08-24) ──
  /** `at`: the signed time of the follow or contact request (default now). */
  setFollowing(peer, on, at) {
    if (on) {
      this.following.add(peer);
      // The latest time counts, whatever order they are read in.
      this.befriendedAt[peer] = Math.max(Number(at) || this.dateFor(peer), this.befriendedAt[peer] || 0);
    } else {
      this.following.delete(peer);
      delete this.befriendedAt[peer];
    }
    this._persistMeta();
  },
  setFollower(peer, on) {
    if (on) this.followers.add(peer); else this.followers.delete(peer);
    this._persistMeta();
  },
  isFriendPeer(peer) { return this.following.has(peer) && this.followers.has(peer); },

  // ── Friendship passes v2 (2026-10-09), mirroring native net/dm_store.rs ──
  /**
   * Record the server's did:hum. A different one than before voids every pass
   * held or given here and every withdrawal still waiting (they name the old
   * identity). Returns true when it changed.
   */
  setPassServer(did) {
    if (!did || this.passServer === did) return false;
    if (this.passServer) {
      this.certsFrom = {};
      this.certsSent = {};
      this.withdrawalsPending = [];
      // Passes still waiting for an answer named the old identity too.
      this.passesUnsure = {};
      // And what my other devices did with them (10m R3) is about the old
      // passes. What I chose for each friend (10n) is not: it is mine, not the
      // server's, my other devices keep theirs, and the sweep gives each
      // friend a new pass carrying it.
      this.passChangedElsewhere = {};
    }
    this.passServer = did;
    this._persistMeta();
    return true;
  },
  certFor(peer) { return this.certsFrom[peer] || null; },
  storeCertFrom(peer, cert) { this.certsFrom[peer] = cert; this._persistMeta(); },
  forgetCertFrom(peer) { delete this.certsFrom[peer]; this._persistMeta(); },
  certSentTo(peer) { return Array.isArray(this.certsSent[peer]) && this.certsSent[peer].length > 0; },
  /** Record a pass I gave `peer` (minted here or echoed from my other device), signed at `at`, once per serial. */
  recordPassSent(peer, serial, may, at) {
    const list = this.certsSent[peer] || (this.certsSent[peer] = []);
    if (!list.some((p) => p.serial === serial)) list.push({ serial, may, at: Number(at) || 0 });
    // A pass to them stands again on record here: this device knows what they hold (10m R3).
    delete this.passChangedElsewhere[peer];
    this._persistMeta();
  },
  /**
   * Take back every pass I gave `peer`: their serials wait for the relay to
   * confirm. That includes the ones sent whose answer has not come (10l): one
   * of them may be standing on the server. The choice of what they may do is
   * cleared too (10n N3, clearChoice, as of `at`: the Unfollow's own time
   * when it has one), so a friendship begun again starts from the defaults.
   */
  withdrawPassesTo(peer, at) {
    const gone = this.withdrawPassesWhere(peer, () => true);
    this.clearChoice(peer, at);
    delete this.passChangedElsewhere[peer];
    this._persistMeta();
    return gone;
  },
  /** Withdraw one pass of mine by its serial: one from before a block (chat-privacy.js). */
  withdrawSerial(serial) {
    if (!this.withdrawalsPending.includes(serial)) this.withdrawalsPending.push(serial);
    this._persistMeta();
  },
  /**
   * Replace every pass I gave `peer` with this one (the server took a pass
   * carrying my choice for them: passTaken). The old serials wait for the
   * relay to confirm their withdrawal.
   */
  replacePassTo(peer, serial, may, at) {
    const old = (this.certsSent[peer] || []).map((p) => p.serial).filter((s) => s !== serial);
    this.certsSent[peer] = [{ serial, may, at: Number(at) || 0 }];
    delete this.passChangedElsewhere[peer];
    for (const s of old) if (!this.withdrawalsPending.includes(s)) this.withdrawalsPending.push(s);
    this._persistMeta();
    return old;
  },
  /**
   * A pass I gave `peer`, echoed from another of my devices (its self-copy,
   * sent once the server took it, 10l). Since 10n the choice travels in its
   * own note, so an echo is only a pass: it is recorded as standing, unless it
   * grants beyond my choice for them (then it is withdrawn at once: the choice
   * is newer than that pass) or this device is already withdrawing it (10m R5:
   * this device's own pass echoing back after a newer one replaced it). An
   * echo never changes the choice and never withdraws another pass. It does
   * clear a mark "changed on my other device" (10m R3): a pass of mine stands
   * with them again. `at`: when it was signed. Returns the serials withdrawn
   * (this one, or none).
   */
  adoptEchoedPass(peer, serial, may, at) {
    if (this.withdrawalsPending.includes(serial)) return [];
    // Already on record here: this device's own pass coming back, or one
    // recorded before. It says nothing new.
    if ((this.certsSent[peer] || []).some((p) => p.serial === serial)) return [];
    // This device's own pass still waiting for the server's answer: the answer
    // decides here, never the echo.
    if ((this.passesUnsure[peer] || []).some((p) => p.serial === serial)) return [];
    if (this.grantsBeyondChoice(peer, may)) {
      this.withdrawalsPending.push(serial);
      this._persistMeta();
      return [serial];
    }
    this.recordPassSent(peer, serial, may, at);
    return [];
  },
  /**
   * Would a pass allowing `may` let `peer` through for something my choice for
   * them does not (a kind the relay checks: message, call, give)? The rule is
   * /shared/reach.js reachGrantsBeyond, the desktop app's `grants_beyond`.
   */
  grantsBeyondChoice(peer, may) {
    const want = this.choiceMay(peer);
    if (typeof reachGrantsBeyond === 'function') return reachGrantsBeyond(may, want);
    // (Without reach.js, any word the choice lacks counts: never less safe.)
    const have = String(want || '').split(',');
    return String(may || '').split(',').some((w) => w && !have.includes(w));
  },
  // ── Passes on their way (10l) ──
  /**
   * A pass put is going out to `peer`: perhaps given from now until the server
   * answers. At most PASSES_UNSURE_KEPT wait per friend: beyond that the
   * oldest are withdrawn (the desktop app's UNANSWERED_KEPT), so a server that
   * never answers cannot grow the list without end. Returns the serials
   * withdrawn, for the caller to send.
   */
  passSending(peer, serial, may, at) {
    const list = this.passesUnsure[peer] || (this.passesUnsure[peer] = []);
    if (!list.some((p) => p.serial === serial)) list.push({ serial, may, at: Number(at) || 0 });
    const over = list.splice(0, Math.max(0, list.length - PASSES_UNSURE_KEPT)).map((p) => p.serial);
    for (const s of over) if (!this.withdrawalsPending.includes(s)) this.withdrawalsPending.push(s);
    this._persistMeta();
    return over;
  },
  /**
   * The friends on the "People I choose" list: a pass from me standing, one
   * on its way or never answered, or a choice of mine for someone I follow
   * (10n: the choice stays, so a friend whose pass carrying it was refused, or
   * whose pass a tick taken away withdrew, stays on the list). Not anyone I
   * blocked.
   */
  passFriends() {
    const keys = new Set();
    for (const map of [this.certsSent, this.passesUnsure]) {
      for (const p of Object.keys(map)) if (Array.isArray(map[p]) && map[p].length) keys.add(p);
    }
    for (const p of Object.keys(this.passChoice)) {
      // (A marked friend only while still a mutual follow, below: 10n N6.)
      if (this.choiceOf(p) && this.following.has(p) && !this.passChangedOnOtherDevice(p)) keys.add(p);
    }
    // And a friend whose pass my other device just changed (10m R3): still mine
    // to choose for, while they are a friend here (an Unfollow made there
    // clears the mark when its note arrives, withdrawPassesTo).
    for (const p of Object.keys(this.passChangedElsewhere)) if (this.isFriendPeer(p)) keys.add(p);
    return Array.from(keys).filter((p) => !this.isBlocked(p));
  },
  /** Did another of my devices withdraw `peer`'s pass, leaving them none from me (10m R3)? */
  passChangedOnOtherDevice(peer) {
    return Object.prototype.hasOwnProperty.call(this.passChangedElsewhere, peer);
  },
  /**
   * The person decided for `peer` on this device (ticks, follow, accept), or
   * this device heard my other device's choice: the mark goes. Returns true
   * when there was one.
   */
  clearPassChangedElsewhere(peer) {
    if (!this.passChangedOnOtherDevice(peer)) return false;
    delete this.passChangedElsewhere[peer];
    this._persistMeta();
    return true;
  },
  /**
   * Withdraw at once every pass to `peer`, standing or still unanswered, for
   * which `pred({serial, may})` is true: a tick taken away takes effect now,
   * whether or not the re-issued pass goes out (10l; the desktop app's
   * src/engine/dm.rs reissue_pass). Their serials wait for the relay to
   * confirm. Returns the serials withdrawn.
   */
  withdrawPassesWhere(peer, pred) {
    const gone = [];
    for (const map of [this.certsSent, this.passesUnsure]) {
      const list = map[peer] || [];
      const kept = list.filter((p) => !pred(p));
      for (const p of list) if (pred(p)) gone.push(p.serial);
      if (kept.length) map[peer] = kept; else delete map[peer];
    }
    for (const s of gone) if (!this.withdrawalsPending.includes(s)) this.withdrawalsPending.push(s);
    if (gone.length) this._persistMeta();
    return gone;
  },
  _dropUnsure(peer, serial) {
    const list = this.passesUnsure[peer] || [];
    const kept = list.filter((p) => p.serial !== serial);
    if (kept.length === list.length) return false;
    if (kept.length) this.passesUnsure[peer] = kept; else delete this.passesUnsure[peer];
    return true;
  },
  /**
   * The server refused the put (`dm_put_refused`): the pass was never given,
   * so nothing about it is kept and nothing is withdrawn. Their pass, if one
   * stands, stands; my choice for them stays, for the next sweep. (Its
   * self-copy never went: every pass's self-copy waits for `dm_put_ok`, 10n N5.)
   */
  passRefused(peer, serial) {
    if (this._dropUnsure(peer, serial)) this._persistMeta();
  },
  /**
   * The server took the put (`dm_put_ok`): from now the pass is given. One
   * carrying my choice for them replaces every pass to them, whose serials are
   * withdrawn (10l: only now are the passes it replaces withdrawn); one that
   * does not (the choice changed while it was on its way, adding something) is
   * recorded beside them, and the sweep sends one carrying the choice. Every
   * other pass still waiting for them is withdrawn too: they hold this one, so
   * none of those is needed. Returns false, recording nothing, for a pass no
   * longer waiting: withdrawn meanwhile (Unfollow, Block, a choice that took
   * away what it allows) or voided by a new server identity.
   */
  passTaken(peer, serial, may) {
    const { at } = (this.passesUnsure[peer] || []).find((p) => p.serial === serial) || {};
    if (!this._dropUnsure(peer, serial)) return false;
    const others = (this.passesUnsure[peer] || []).map((p) => p.serial);
    delete this.passesUnsure[peer];
    for (const s of others) if (!this.withdrawalsPending.includes(s)) this.withdrawalsPending.push(s);
    if (this._canonMay(may) === this.choiceMay(peer)) this.replacePassTo(peer, serial, may, at);
    else this.recordPassSent(peer, serial, may, at);
    return true;
  },
  /**
   * What the passes `peer` may hold from me let them do: the ones that stand
   * and the ones whose answer has not come, either of which the relay honours
   * if it stored it (sorted, comma-joined), or null for none. For deciding
   * whether a message from them got through as the relay would: a friend whose
   * pass went unanswered must not have their words dropped as a stranger's.
   */
  passMayHeld(peer) {
    const words = new Set();
    for (const p of (this.certsSent[peer] || []).concat(this.passesUnsure[peer] || [])) {
      for (const w of String(p.may || '').split(',')) if (w) words.add(w);
    }
    return words.size ? Array.from(words).sort().join(',') : null;
  },
  // ── The choice for each friend (10n) ──
  /** `may` (words, or comma-joined text) in the pass's canonical form, or null when it is not a pass's. */
  _canonMay(may) {
    const words = Array.isArray(may) ? may : String(may || '').split(',').filter(Boolean);
    if (typeof friendPassMay === 'function') return friendPassMay(words);
    return words.length ? Array.from(new Set(words)).sort().join(',') : null;
  },
  /** Does a choice allowing `may`, made at `at`, replace the one kept (friend-pass.js choiceWins)? */
  _choiceWins(may, at, kept) {
    return typeof choiceWins === 'function' && choiceWins(may, at, kept || null);
  },
  /** The choice kept for `peer`, {may, at}; null for none (or one Unfollow or Block cleared). */
  choiceOf(peer) {
    const c = this.passChoice[peer];
    return (c && typeof c.may === 'string' && c.may) ? { may: c.may, at: Number(c.at) || 0 } : null;
  },
  /** What `peer`'s pass should let them do: my choice, else the defaults for two new friends (canonical). */
  choiceMay(peer) {
    const c = this.choiceOf(peer);
    if (c) return c.may;
    return this._canonMay(typeof FRIEND_PASS_DEFAULT_MAY !== 'undefined' ? FRIEND_PASS_DEFAULT_MAY : ['give', 'invite', 'message', 'voice_message']);
  },
  /**
   * The time for a change about `peer` made on this device now: never earlier
   * than the one kept, so it wins here (a tick and an Unfollow within the same
   * millisecond still land in the order they were made).
   */
  choiceTimeNow(peer) {
    const kept = this.passChoice[peer];
    return Math.max(this.dateFor(peer), kept ? (Number(kept.at) || 0) + 1 : 0);
  },
  /** The date of something I give `peer` now: now, or just after the last time I blocked them, when a
   *  device of mine whose clock runs ahead made that block (blockedSince would void it). */
  dateFor(peer) { return HosBlockList.afterBlock(this.blockMarks, peer, Date.now()); },
  /**
   * The person chose here (N1): `may` for `peer`, made at `at` (default now).
   * Kept, and queued as a note for my other devices (replacing an older one
   * still waiting). A mark "changed on my other device" goes: this is the
   * person's own word. Returns the canonical `may`, or null for words that
   * are not a pass's.
   */
  makeChoice(peer, may, at) {
    const canonical = this._canonMay(may);
    if (!peer || !canonical) return null;
    const when = Number(at) || this.choiceTimeNow(peer);
    this.passChoice[peer] = { may: canonical, at: when };
    this.choiceNotesPending = this.choiceNotesPending.filter((n) => n.peer !== peer);
    this.choiceNotesPending.push({ peer, may: canonical, at: when });
    delete this.passChangedElsewhere[peer];
    this._persistMeta();
    return canonical;
  },
  /**
   * A choice note from my other device (N2), already checked to be mine and
   * seen here for the first time: it replaces the choice kept only when it
   * wins (newer; at an equal time the larger `may` text). Win or lose, it is
   * that device's word, so a mark "changed on my other device" goes (N6). A
   * note still waiting here that it beats is dropped (it would lose on every
   * device). Returns true when what they may do changed.
   */
  applyChoiceNote(peer, may, at) {
    const canonical = this._canonMay(may);
    if (!peer || !canonical) return false;
    const kept = this.passChoice[peer] || null;
    let changed = false;
    if (this._choiceWins(canonical, at, kept)) {
      changed = this.choiceMay(peer) !== canonical;
      this.passChoice[peer] = { may: canonical, at: Number(at) || 0 };
      this.choiceNotesPending = this.choiceNotesPending.filter((n) => n.peer !== peer);
    }
    delete this.passChangedElsewhere[peer];
    this._persistMeta();
    return changed;
  },
  /**
   * Unfollow or Block (N3): the choice for `peer` is cleared as of `at` (their
   * own time, the same on every device: the unfollow's signed time, or when
   * they were blocked), kept as an empty one so an older note cannot bring it back.
   * Without `at`, a time that wins here now, and nothing when there is no
   * choice to clear. An Unfollow clears it only when it is the newer word, as
   * any choice note would (so a tick made on my other device after it, before
   * that device heard of it, ends the same on every device); a Block clears
   * what was chosen up to `until`: its own date once it has been lifted, no
   * end (Infinity) while it stands, because a choice note about someone I
   * blocked is ignored (N2), so every device ends cleared. A choice note still
   * waiting for them goes with it. Returns true when it cleared one.
   */
  clearChoice(peer, at, until) {
    if (!peer) return false;
    if (until !== undefined) this.choiceNotesPending = this.choiceNotesPending.filter((n) => n.peer !== peer || n.at > until);
    const kept = this.passChoice[peer] || null;
    let when = Number(at) || 0;
    if (!when) {
      if (!this.choiceOf(peer)) return false;
      when = this.choiceTimeNow(peer);
    }
    if (until !== undefined) {
      if (kept && kept.at > until) return false;
      when = Math.max(when, kept ? Number(kept.at) || 0 : 0);
      if (kept && kept.may === '' && (Number(kept.at) || 0) === when) return false;
    } else if (!this._choiceWins('', when, kept)) {
      return false;
    }
    this.passChoice[peer] = { may: '', at: when };
    if (until === undefined) this.choiceNotesPending = this.choiceNotesPending.filter((n) => n.peer !== peer);
    this._persistMeta();
    return true;
  },
  /** A queued choice note went out (one made since stays queued). */
  choiceNoteSent(peer, at) {
    const before = this.choiceNotesPending.length;
    this.choiceNotesPending = this.choiceNotesPending.filter((n) => !(n.peer === peer && n.at === at));
    if (this.choiceNotesPending.length !== before) this._persistMeta();
  },
  /**
   * A choice note's signature (one sent here, or one received): true the
   * first time, and it is remembered (by hash, the newest
   * SELF_NOTES_REMEMBERED), so each note is applied once.
   */
  async selfNoteFirstSight(sig) {
    if (typeof sig !== 'string' || !sig) return false;
    // 128 bits of the hash: plenty to tell my notes apart, and half the room
    // in the meta box, which is written on every change.
    const h = (await this._sha256hex(sig)).slice(0, 32);
    if (this.selfNotesSeen.includes(h)) return false;
    this.selfNotesSeen.push(h);
    this.selfNotesSeen.splice(0, Math.max(0, this.selfNotesSeen.length - SELF_NOTES_REMEMBERED));
    this._persistMeta();
    return true;
  },
  /**
   * Does `peer` hold no standing pass from me carrying my choice for them (so
   * the sweep owes them one, N4)?
   */
  passOwed(peer) {
    const want = this.choiceMay(peer);
    return !(this.certsSent[peer] || []).some((p) => this._canonMay(p.may) === want);
  },
  /**
   * The people the sweep owes a pass carrying my choice (N4): every mutual
   * follow, and anyone who holds a standing pass of mine, so it keeps up with
   * my choice for them; each holding no standing pass carrying it, not
   * blocked. (Not one marked "changed on my other device", nor one with a pass
   * on its way: the sweep checks those.) A pass sent and never answered
   * (passesUnsure) makes no one owed by itself (10o O2, the desktop app's
   * rule): a contact request that timed out is never followed by an ordinary
   * pass to someone I do not follow.
   */
  passesOwed() {
    const keys = new Set();
    for (const p of this.following) if (this.followers.has(p)) keys.add(p);
    for (const p of Object.keys(this.certsSent)) {
      if (Array.isArray(this.certsSent[p]) && this.certsSent[p].length) keys.add(p);
    }
    return Array.from(keys)
      .filter((p) => !this.isBlocked(p) && this.passOwed(p))
      .sort();
  },
  // ── Follows and unfollows made while not connected (N3) ──
  /** Queue a follow (`on`) or an unfollow of `peer` made at `at` (one per person, the last). */
  queueFollow(peer, on, at) {
    this.followsPending = this.followsPending.filter((u) => u.peer !== peer);
    this.followsPending.push({ peer, on: !!on, at: Number(at) || Date.now() });
    this._persistMeta();
  },
  /** Does what I said of `peer` later than `ts` still wait to go? Then an echo from that time is no news. */
  saidLater(peer, ts) { return this.followsPending.some((u) => u.peer === peer && u.at > (Number(ts) || 0)); },
  /** A queued one went (both copies), or a later word replaced it. Returns true when one was queued. */
  dropQueuedFollow(peer) {
    const before = this.followsPending.length;
    this.followsPending = this.followsPending.filter((u) => u.peer !== peer);
    if (this.followsPending.length === before) return false;
    this._persistMeta();
    return true;
  },
  /** What the passes I gave `peer` that still stand let them do (sorted, comma-joined), or null when none stands. */
  passMayTo(peer) {
    const words = new Set();
    for (const p of this.certsSent[peer] || []) for (const w of String(p.may || '').split(',')) if (w) words.add(w);
    return words.size ? Array.from(words).sort().join(',') : null;
  },
  /**
   * The relay confirmed a withdrawal. The serial also leaves the passes I gave,
   * so another of my devices that still listed it (it learns of a withdrawal
   * made elsewhere only from this answer) stops counting it as standing.
   *
   * A serial this device did not withdraw itself was withdrawn by another of
   * my devices (10m R3). When that leaves the friend with no pass from me, on
   * record or on its way, they are marked "changed on my other device"
   * (passChangedElsewhere): that device may have made a choice this one has
   * not heard yet, so this one gives them nothing by itself until its note
   * (or an echo of its pass) arrives or the person decides here. Returns the
   * friends marked now.
   */
  withdrawalConfirmed(serial) {
    let changed = false;
    const mine = this.withdrawalsPending.includes(serial);
    const before = this.withdrawalsPending.length;
    this.withdrawalsPending = this.withdrawalsPending.filter((s) => s !== serial);
    if (this.withdrawalsPending.length !== before) changed = true;
    const touched = [];
    for (const peer of Object.keys(this.certsSent)) {
      const list = this.certsSent[peer] || [];
      const kept = list.filter((p) => p.serial !== serial);
      if (kept.length !== list.length) {
        changed = true;
        touched.push(peer);
        if (kept.length) this.certsSent[peer] = kept; else delete this.certsSent[peer];
      }
    }
    // A withdrawn pass is not waiting for anything any more (10l).
    for (const peer of Object.keys(this.passesUnsure)) {
      if (this._dropUnsure(peer, serial)) { changed = true; touched.push(peer); }
    }
    const marked = [];
    if (!mine) {
      for (const peer of touched) {
        if (this.certSentTo(peer)) continue; // another pass of mine still stands with them
        if (this.isBlocked(peer) || this.passChangedOnOtherDevice(peer)) continue;
        // A pass of mine still on its way to them was minted without that
        // device's choice: it is withdrawn too, so it cannot give back what
        // the other device took away (the desktop app's withdrawal_confirmed
        // does the same). The caller sends the withdrawals.
        for (const p of (this.passesUnsure[peer] || [])) {
          if (!this.withdrawalsPending.includes(p.serial)) this.withdrawalsPending.push(p.serial);
        }
        delete this.passesUnsure[peer];
        changed = true;
        this.passChangedElsewhere[peer] = Date.now();
        marked.push(peer);
      }
    }
    if (changed) this._persistMeta();
    return marked;
  },

  // ── Contact requests (step B) ──
  /**
   * Add or refresh a request ({key, name, pass?, ts}); returns true when it is
   * new. A pass already held for them is kept when a later one comes without.
   * Never stores text.
   */
  addContactRequest(req) {
    if (!req || !req.key) return false;
    const old = this.contactRequests[req.key];
    this.contactRequests[req.key] = {
      key: req.key,
      name: String(req.name || ''),
      pass: req.pass || (old && old.pass) || null,
      ts: Number(req.ts) || Date.now(),
    };
    this._persistMeta();
    return !old;
  },
  removeContactRequest(id) {
    if (!this.contactRequests[id]) return false;
    delete this.contactRequests[id];
    this._persistMeta();
    return true;
  },
  /** The requests, newest first, each with its id (their key). */
  contactRequestList() {
    return Object.entries(this.contactRequests)
      .map(([id, r]) => ({ id, key: r.key || id, name: r.name, hasPass: !!r.pass, ts: Number(r.ts) || 0 }))
      .sort((a, b) => b.ts - a.ts);
  },
  /**
   * Mutual follows with no standing pass from me, and not blocked: the ones the
   * sweep mints for (it skips one whose pass my other device withdrew, 10m R3,
   * chat-social.js sweepFriendPasses; they are still friends, so the protected
   * setup's review lists them from here).
   */
  friendsWithoutPass() {
    return Array.from(this.following).filter((p) => this.followers.has(p) && !this.certSentTo(p) && !this.isBlocked(p)).sort();
  },

  // ── Blocked people (step C) ──
  isBlocked(key) { return HosBlockList.blockedAt(this.blockMarks, key) !== null; },
  /** Blocked at any time since `ts`: a note of mine from before then gives them nothing. */
  blockedSince(key, ts) { return HosBlockList.blockedSince(this.blockMarks, key, ts); },
  /** The latest date of anything I gave `peer` that this store knows of: the follow, a pass, a choice (0
   *  for nothing). A block is dated after it, or one made here would leave standing what a device whose
   *  clock runs ahead gave them (the desktop's DmStore::given_at). */
  givenAt(peer) {
    const passes = [...(this.certsSent[peer] || []), ...(this.passesUnsure[peer] || [])].map((p) => p.at || 0);
    const choice = this.passChoice[peer];
    return Math.max(0, this.befriendedAt[peer] || 0, choice ? Number(choice.at) || 0 : 0, ...passes);
  },
  /** Change the marks with `change` (a HosBlockList function that says whether it did), and keep them. */
  changeBlocks(change) {
    const changed = change(this.blockMarks);
    if (changed) this._persistMeta();
    return changed;
  },
  /** Everyone blocked, newest first: [{id, name, ts}]. */
  blockedList() { return HosBlockList.people(this.blockMarks); },
  /** Everyone I keep something for that Block takes back (chat-privacy.js takeBackFrom): people
   *  followed, given a pass or a choice, or waiting in Requests. The desktop's DmStore::people. */
  peopleGiven() {
    const some = (kept) => Object.keys(kept).filter((k) => kept[k].length);
    return [...this.following, ...some(this.certsSent), ...some(this.passesUnsure),
      ...Object.keys(this.passChoice).filter((k) => this.passChoice[k].may),
      ...this.choiceNotesPending.map((n) => n.peer), ...this.followsPending.map((u) => u.peer),
      ...Object.keys(this.contactRequests)];
  },

  // ── Warnings on messages (step F) ──
  /** Turn the warnings switch on or off. Returns true when it changed. */
  setWarningsOn(on) {
    const v = !!on;
    if (this.warningsOn === v) return false;
    this.warningsOn = v;
    this._persistMeta();
    return true;
  },

  // ── Reports about my groups (10j) ──
  /** Keep a report (a checked record with its own id). Returns true when it is new. */
  // ── The outbox (chat-outbox.js). Each change is persisted by its caller (_persistMeta). ──
  keepOutgoing(e) { this.outbox.push(e); this._persistMeta(); },
  takeOutgoing(ref) {
    const at = this.outbox.findIndex((e) => e.ref === ref);
    return at < 0 ? null : this.outbox.splice(at, 1)[0];
  },
  waitingToSend(peer, ts) { return this.outbox.some((e) => e.peer === peer && e.ts === ts); },
  markNotSent(peer, ts, reason) { this.notSent[peer + '\n' + ts] = String(reason || 'other'); },
  notSentReason(peer, ts) { return this.notSent[peer + '\n' + ts] || null; },

  addGroupReport(rec) {
    if (!rec || !rec.id || this.groupReports[rec.id]) return false;
    this.groupReports[rec.id] = rec;
    this._persistMeta();
    return true;
  },
  /** Dismiss: the report is gone from this device. */
  removeGroupReport(id) {
    if (!this.groupReports[id]) return false;
    delete this.groupReports[id];
    this._persistMeta();
    return true;
  },
  /** Mark that the reported person was removed from the group. */
  setGroupReportRemoved(id) {
    const r = this.groupReports[id];
    if (!r) return false;
    r.removed = true;
    this._persistMeta();
    return true;
  },
  /** Every kept report, newest first. */
  groupReportList() {
    return Object.values(this.groupReports).filter((r) => r && r.id).sort((a, b) => (Number(b.ts) || 0) - (Number(a.ts) || 0));
  },

  // ── Key cards (2026-10-22): the pins ──
  /**
   * Take a key card I have CHECKED (/shared/key-card.js cardFor) by the pin
   * rule, saving when anything changed. Returns 'first' | 'same' | 'changed' |
   * 'stale', or null when the store is not ready.
   */
  takeKeyCard(card) {
    if (!this.ready || typeof HosKeyCard === 'undefined' || !card) return null;
    const { seen, dirty } = HosKeyCard.take(this.keyCards, card);
    if (dirty) this._persistPins();
    return seen;
  },
  /** The key to seal to `person` (pinned, no change waiting), or null. */
  keySealing(person) {
    return typeof HosKeyCard === 'undefined' ? null : HosKeyCard.sealingKey(this.keyCards, person);
  },
  /** The changed key waiting for `person` ({kyber, at}), or null. */
  keyChange(person) {
    return Object.prototype.hasOwnProperty.call(this.keyCards.changes, person) ? this.keyCards.changes[person] : null;
  },
  /** Accept `person`'s changed key. Returns the new key, or null when none waited. */
  acceptKey(person) {
    if (!this.ready || typeof HosKeyCard === 'undefined') return null;
    const kyber = HosKeyCard.accept(this.keyCards, person);
    if (kyber) this._persistPins();
    return kyber;
  },
  /** Write the pins' record, one write at a time (the scratch pad's way). */
  _persistPins() {
    if (!this.ready || this.readOnly || !this._pinsScope) return Promise.resolve();
    this._changes += 1;
    if (this._pinsSaving) {
      this._pinsDirty = true;
      return this._pinsSaving || Promise.resolve();
    }
    const run = async () => {
      try {
        do {
          this._pinsDirty = false;
          if (!this.ready || this.readOnly) break;
          const scope = this._pinsScope;
          const box = await this._encrypt({ pins: this.keyCards.pins, changes: this.keyCards.changes });
          await this._idb(this._tx('meta', 'readwrite').put({ scope, box })).catch(() => {});
        } while (this._pinsDirty);
      } finally {
        this._pinsSaving = null;
      }
    };
    this._pinsSaving = run();
    return this._pinsSaving;
  },

  // ── The scratch pad (10n N8) ──
  /** The scratch pad's own record, beside the meta box: this identity on this server. */
  _scratchScope() { return `${this.scope}:scratch`; },
  /**
   * Write the scratch pad's record. One write at a time: notes kept while one
   * is being written go in one more write after it, never one write each (a
   * burst of notes would otherwise encrypt the whole pad once per note, all
   * at once). Each write takes the notes and the scope as they are when it
   * starts.
   */
  _persistScratch() {
    if (!this.ready || this.readOnly) return Promise.resolve();
    this._changes += 1;
    if (this._scratchSaving) {
      this._scratchDirty = true;
      return this._scratchSaving || Promise.resolve();
    }
    const run = async () => {
      try {
        do {
          this._scratchDirty = false;
          if (!this.ready || this.readOnly) break;
          const scope = this._scratchScope();
          const box = await this._encrypt(this.scratch.slice());
          await this._idb(this._tx('meta', 'readwrite').put({ scope, box })).catch(() => {});
        } while (this._scratchDirty);
      } finally {
        this._scratchSaving = null;
      }
    };
    this._scratchSaving = run();
    return this._scratchSaving;
  },
  /** The scratch pad's notes, oldest first (a copy). */
  scratchNotes() { return this.scratch.slice(); },
  /** Keep a note ({content, timestamp, replyTo?}); past SCRATCH_KEPT the oldest go. */
  addScratchNote(note) {
    if (!this.ready || this.readOnly || !note) return false;
    this.scratch.push(note);
    this.scratch.splice(0, Math.max(0, this.scratch.length - SCRATCH_KEPT));
    this.version += 1;
    this._persistScratch();
    return true;
  },
  /** The scratch pad's /clear. */
  clearScratch() {
    if (!this.ready || this.readOnly) return false;
    this.scratch = [];
    this.version += 1;
    this._persistScratch();
    return true;
  },

  // ── Private files kept on this device (2026-10-11, docs/design/files-showcase.md,
  // "Files on the sender's device and in messages, exact", part 4) ──
  // A file opened in a DM or a group is kept here, encrypted under this
  // store's own key (the seed-derived key of the DM history), in its own
  // database (/shared/kept-files.js, HosKeptFiles), so it still opens after
  // the server removes its copy. chat-dms.js openPrivateFile looks here
  // before fetching. Nothing is kept by a page that only reads the store.
  /** The kept copy of a private file (its marker's meta), or null. */
  async keptFileGet(meta) {
    const K = window.HosKeptFiles;
    if (!K || !this.ready || this.readOnly || !meta) return null;
    try {
      return await K.get({ indexedDB: window.indexedDB, key: this._key, scope: this.scope, meta });
    } catch (e) {
      return null;
    }
  },
  /** Keep an opened private file's bytes here, within this device's cap (Settings > Storage). */
  async keptFilePut(meta, bytes) {
    const K = window.HosKeptFiles;
    if (!K || !this.ready || this.readOnly || !meta || !bytes) return false;
    let storage = null;
    try { storage = window.localStorage; } catch (e) { storage = null; }
    try {
      return await K.put({ indexedDB: window.indexedDB, key: this._key, scope: this.scope, meta, bytes, cap: K.capBytes(storage) });
    } catch (e) {
      return false;
    }
  },

  setHighWater(id) {
    const n = Number(id) || 0;
    if (n > this.highWater) {
      this.highWater = n;
      this._persistMeta();
    }
  },

  /**
   * Read this server's mailbox from its beginning again: the account was erased here
   * (BUG-259's review, 2026-11-06; the desktop's DmStore::reset_read_position). The erase
   * deletes every row of the mailbox, the marker holding its last number included, so a
   * sign-up here again the same day numbers its first envelopes from the day's base, below
   * where this browser had read to; kept, it would never fetch them. Fetching again from 0 is
   * harmless: a message already kept is dropped by its signature (insert).
   */
  resetReadPosition() {
    if (!this.ready) return Promise.resolve();
    this.highWater = 0;
    return this._persistMeta();
  },

  peerOf(inner) { return inner.from === this.me ? inner.to : inner.from; },

  /** Insert a VERIFIED inner payload. Returns false on duplicate. */
  async insert(inner) {
    if (!this.ready || this.readOnly || !inner || !inner.sig) return false;
    const dedupe = await this._sha256hex(inner.sig);
    if (this._seen.has(dedupe)) return false;
    this._seen.add(dedupe);
    // The signature is kept: it is what lets me hand a message to this server's
    // admins as evidence they can check (Report, step D, blocking-and-safe-mode.md 10e).
    const rec = { from: inner.from, to: inner.to, ts: Number(inner.ts) || 0, text: String(inner.text ?? ''), sig: inner.sig, dedupe };
    const peer = this.peerOf(inner);
    if (!this.conversations.has(peer)) this.conversations.set(peer, []);
    const list = this.conversations.get(peer);
    list.push(rec);
    list.sort((a, b) => a.ts - b.ts);
    this.version += 1;
    this._changes += 1;
    const scope = this.scope; // whose it is, whoever is loaded by the time it is sealed
    const box = await this._encrypt(rec);
    await this._idb(this._tx('msgs', 'readwrite').put({
      k: `${scope}:${dedupe}`, scope, iv: box.iv, ct: box.ct,
    })).catch(() => {});
    this._changes += 1; // again, now it is stored: a load may have read the records before it was
    return true;
  },

  conversation(peer) { return this.conversations.get(peer) || []; },

  markRead(peer, ts) {
    const cur = Number(this.lastRead[peer]) || 0;
    if (ts > cur) {
      this.lastRead[peer] = ts;
      this._persistMeta();
    }
  },

  hasUnread(peer) {
    const readTs = Number(this.lastRead[peer]) || 0;
    return this.conversation(peer).some((m) => m.from !== this.me && m.ts > readTs);
  },

  /** Sidebar summaries, newest first. */
  summaries() {
    const out = [];
    for (const [peer, msgs] of this.conversations) {
      const last = msgs[msgs.length - 1];
      if (!last) continue;
      out.push({
        peer,
        lastText: last.text,
        lastTs: last.ts,
        lastFromMe: last.from === this.me,
        unread: this.hasUnread(peer),
      });
    }
    out.sort((a, b) => b.lastTs - a.lastTs);
    return out;
  },

  /** Delete one whole conversation locally. */
  async deleteConversation(peer) {
    if (this.readOnly) return;
    const msgs = this.conversations.get(peer) || [];
    this.conversations.delete(peer);
    this.version += 1;
    delete this.lastRead[peer];
    for (const m of msgs) {
      this._seen.delete(m.dedupe);
      await this._idb(this._tx('msgs', 'readwrite').delete(`${this.scope}:${m.dedupe}`)).catch(() => {});
    }
    await this._persistMeta();
  },
};

window.hosDmStore = hosDmStore;
