// The website's organisation engine (rung 3w, 2026-12-10; docs/design/organisations.md section 8c.8):
// the store, delivery and door code the Organisations page ran in web/pages/orgs-app.js until
// 2026-12-10, shared so the Organisations, Calendar and Chat pages keep, sign and send through one
// engine. It draws nothing and touches no page element (scripts/tests/org-engine-web.test.js loads it
// with no document): a page reads its state and subscribes to its changes.
//
// What it keeps and how it sends. The logs are kept in this browser, encrypted (IndexedDB
// `humanity_orgs`, /shared/org-store.js), never on a server; the rules are /shared/org-log.js (the
// twin of crates/humanity-protocol/src/org.rs), and every change is signed with the person's own
// Dilithium3 key (window.pqSignMessage). Rung 2 (2026-11-15): every change goes to each member as a
// sealed DM and my mailbox's organisation notes are taken in (the Delivery section; the rules are
// /shared/org-mail.js). Rung 0, the organisation door (2026-12-09): members' notes come in through
// passes this browser gives them (the Door section; the rules are /shared/org-door.js, the twin of the
// desktop's src/gui/org_door.rs).
//
// ONE KEEPING TAB, ANY TAB SIGNS (8c.8; X5 of the round-8 design; BUG-514). The tab holding the Web
// Locks lock `orgs:<identity>` keeps the organisations: it alone writes the state record (the outbox,
// the pinned key cards, the read positions) and the door's record, and it alone sends. Any other tab of
// this site may still sign: the change is signed against the copy the keeping tab has written, and its
// entry's record and a handoff record (`h:<when>:<id>`) are put in one transaction. The keeping tab
// takes each handoff (told over a BroadcastChannel, and once a minute), queues its entries' deliveries
// as for an entry it signed itself, writes them with the state record and deletes the handoff in ONE
// transaction, and only then sends them: so a change signed in another tab is sent once.
//
// The interface, window.HosOrgEngine (one engine per page, loaded as a classic script):
//   start({session, importer})  Begin, once: take the lock when it is free, read the kept copy, take
//       what other tabs handed over, and deliver on `session` (a /shared/relay-session.js session the
//       page already has, which the page starts; the engine only listens and sends on it, so no second
//       socket opens) or, with none, on a session of the engine's own. `importer` loads the ES modules
//       (a test's; the browser's import() otherwise).
//   subscribe(fn) -> unsubscribe   fn(ev): {type: 'changed'} this tab's copy changed, draw again;
//       {type: 'stored'} the keeping tab (another tab) wrote, read again; {type: 'say', key, vars} a
//       line for the page to show, by i18n key; {type: 'invited', orgId, inviteId, org} an invitation
//       for me came in the mail.
//   me(), deps()              my identity ({id, pub, hex, did, sign}) and the modules (org, om, door, ...)
//   keepsHere(did)            whether this tab keeps the organisations (the lock asked once)
//   moveHere(did)             wait until the lock is free, then keep them here
//   logs(did)                 the logs ({id: [submission]}): the kept copy here, else read from the store
//   stateOf(logs, id), viewFor(logs, id, act)   a member's fold; the fold an act is signed against
//   sign(orgId, act)          sign a change -> {built, refused}
//   found(founding), open(orgId, objects), forget(orgId)   a new organisation, a pasted text, forget one
//   sendPassAgain(orgId, who), setSwitch(orgId, who, off), pump()   the door's actions; send what waits
//   door, writer              the door's state and the lock's state, read by a page (never replaced)
//   waiting(orgId), unreachable(orgId), unreadable(), persist(), hexToBytes
//   answer(orgId, event, n, say)  answer occurrence n of an event Going ('yes'), Maybe or Can't go
//       ('no') (rung 3e): kept, and sent to every other member and my own mailbox
//   answerBook(orgId)         the answers to the organisation's events this browser keeps
//       (/shared/org-answers.js book): this tab's copy, else read from the store now
//   peek()                    what the store holds, read only, never keeping the organisations
//       (rung 3f: the Chat tab's Calendar reminders): {did, me, logs, ids, books}
//   sayLine(orgId, text, re)  say a line in the organisation's chat (rung 3g): kept as mine, sent to
//       every other member and my own mailbox -> the line, or throws with why (an i18n key)
//   chatLines(orgId), unread(orgId), markSeen(orgId), linesWaiting(orgId)   the chat this browser
//       keeps (/shared/org-chat.js kept lines, in order), how many lines of others are unread, read
//       them, and how many of my lines wait to go. Events {type: 'lines', orgId, from, lines, live} and
//       {type: 'news', orgId, from, text, live} tell a page what came in (`live`: a note that arrived
//       now, which may ring; a mailbox page's do not)
(function () {
  'use strict';
  const DAY = 86400000;
  // A handoff record's part name starts so (`h:<when>:<id>`, under the identity's prefix).
  const HANDOFF = 'h:';

  // How the engine loads its ES modules: the browser's import(), or the importer start() was given.
  let importer = (p) => import(p);
  let mods = null;
  async function deps() {
    if (mods) return mods;
    const [org, om, noble, door, ostore, ans, ch] = await Promise.all([importer('/shared/org-log.js'), importer('/shared/org-mail.js'), importer('/shared/vendor/noble-pq.bundle.js'), importer('/shared/org-door.js'), importer('/shared/org-store.js'), importer('/shared/org-answers.js'), importer('/shared/org-chat.js')]);
    const blake3 = (d) => noble.blake3.create({ dkLen: 32 }).update(d).digest();
    const pqVerify = async (pub, msg, sig) => { try { return !!noble.ml_dsa65.verify(sig, msg, pub); } catch (_e) { return false; } };
    mods = { org, om, blake3, pqVerify, noble, door, ostore, ans, ch };
    return mods;
  }

  function hexToBytes(hex) {
    const a = new Uint8Array(hex.length / 2);
    for (let i = 0; i < a.length; i++) a[i] = parseInt(hex.substr(i * 2, 2), 16);
    return a;
  }

  // Who is signed in here, or null; a key once found is kept. A look under way is shared, but not its
  // "nobody": that was true when it began, and somebody may have signed in since. So whoever joined it
  // late takes the word of the look after it (BUG-657).
  async function me() {
    const joined = !!meP;
    return (await look()) || (joined ? look() : null);
  }
  let meP = null;
  async function look() {
    if (!meP) {
      meP = (async () => {
        if (typeof window.getPqIdentity !== 'function') return null;
        const id = await window.getPqIdentity();
        if (!id) return null;
        const { org, blake3 } = await deps();
        const pub = hexToBytes(id.dilithiumPublicHex);
        return { id, pub, hex: id.dilithiumPublicHex, did: org.didFor(pub, blake3), sign: (bytes) => window.pqSignMessage(id.dilithiumSecret, bytes) };
      })().catch(() => null);
      meP.then((r) => { if (!r) meP = null; });
    }
    return meP;
  }

  // ── What a page hears: draw again (`render`, the name the delivery code has always called), a line
  // to show by key (`say`), an invitation that came in the mail. ──
  const listeners = new Set();
  function emit(ev) {
    for (const fn of [...listeners]) {
      try { fn(ev); } catch (e) { console.warn('[orgs] a page listener failed:', e && e.message); }
    }
  }
  function subscribe(fn) { listeners.add(fn); return () => listeners.delete(fn); }
  function render() { emit({ type: 'changed' }); }
  function say(key, vars) { emit({ type: 'say', key, vars }); }

  // ── The logs kept in this browser, encrypted: AES-256-GCM under window.getPqOrgsKey (HKDF of
  // the seed, info hum/orgs-web/v1), in IndexedDB (/shared/org-store.js: database humanity_orgs,
  // store parts, each {v: 1, iv, ct} with the bytes as Uint8Array). `<did>:body` holds the small
  // changing state (the outbox, the pinned key cards, the read positions); `<did>:answers` the answers
  // to the organisations' events (rung 3e), written only when they changed; `<did>:s:<org tag>:<line tag>`
  // ONE RECORD PER CHAT LINE (rung 3g), put once when taken, the read positions in the body;
  // `<did>:o:<org tag>:<id>` ONE
  // RECORD PER OBJECT, sealed and put once (2026-12-09, BUG-494: X5 and section 6 of the round-8
  // design, v16, "nothing ever rewrites the whole copy"); `<did>:door` the door's record;
  // `<did>:h:<when>:<id>` a handoff from a tab that does not keep the organisations (8c.8).
  // SAVED ONCE PER BATCH (BUG-494): a change marks the copy; the write comes after a 2-second quiet
  // spell (or 10 s after the first change, for a stream that never pauses): the objects stored since
  // the last write, each once, and the small state, in ONE IndexedDB transaction. A mailbox page and
  // the person's own acts write at once (`saveNow`), so an entry is saved before it is sent. Before,
  // every note taken sealed and wrote the whole copy: a join of 8,200 entries spent 10.2 minutes
  // sealing and wrote 143 GB; one record per object writes about the copy once (v16-store-parts).
  // A value that does not open is never written over: this session then saves nothing and the page
  // says so. The door's record is its own part, so it survives a body that cannot be opened. ──
  let unreadable = null;
  let saving = Promise.resolve();
  function b64(u8) { let s = ''; for (let i = 0; i < u8.length; i++) s += String.fromCharCode(u8[i]); return btoa(s); }
  async function storeKey() { return typeof window.getPqOrgsKey === 'function' ? window.getPqOrgsKey() : null; }
  // What this tab keeps, for the identity `keptFor`: {logs, outbox, pins: {pins, changes}, hw, answers:
  // {orgId: book}, chats: {orgId: chat}, seen: {orgId: ms}}.
  let kept = null;
  let keptFor = null;
  let loading = null;
  let db = null;
  // The object ids of each organisation's log the store holds, in order (the rest are put with the batch).
  let savedLen = new Map();
  let doorDirty = false;
  let answersDirty = false;
  // Chat lines taken since the last write ([part, value]), each put once (rung 3g).
  let linesOwed = [];
  let saveTimer = null;
  let firstChange = 0;
  // Handoff records this tab took (never taken twice), and those to delete with the next write.
  const handed = new Set();
  let handedGone = [];
  async function storeDb() { if (!db) db = await mods.ostore.openDb(window.indexedDB); return db; }
  // ONE WRITER (X5, v17; BUG-514): the tab holding the Web Locks lock `orgs:<identity>` keeps the
  // organisations (reads and writes the store, runs delivery); another tab of this browser shows that
  // they are open elsewhere, with a button that moves them here once that tab is closed. Two tabs
  // each writing their own copy lost each other's objects (records named by position) and outbox
  // items (the state record, last writer wins). Since rung 3w another tab may sign (`signElsewhere`).
  const writer = { held: null, did: null, ask: null, waiting: false };
  function ensureWriter(did) {
    // Asked once per identity (render and delivery both ask at start; one request, one answer).
    if (!writer.ask || writer.did !== did) {
      writer.did = did;
      writer.ask = deps().then(() => mods.ostore.holdWriter(navigator, mods.ostore.writerLock(did))).then((h) => (writer.held = h));
    }
    return writer.ask;
  }
  async function moveHere(did) {
    writer.waiting = true;
    render();
    await deps();
    writer.held = await mods.ostore.holdWriter(navigator, mods.ostore.writerLock(did), true);
    writer.ask = Promise.resolve(writer.held);
    writer.waiting = false;
    kept = null; // read the copy the other tab left
    await load(did);
    await inOrder(() => takeHandoffs());
    render();
    startMail();
  }
  async function load(did) {
    if (writer.held !== true) return {}; // another tab keeps them: nothing read or written here
    if (loading && keptFor === did) return loading; // one read, however many ask at once
    if (kept && keptFor === did) return kept.logs;
    loading = readKept(did);
    try { return await loading; } finally { loading = null; }
  }
  /** Read the kept copy (the keeping tab only, through `load`). */
  async function readKept(did) {
    kept = { logs: {}, outbox: [], pins: { pins: {}, changes: {} }, hw: {}, answers: {}, chats: {}, seen: {} };
    keptFor = did;
    linesOwed = [];
    savedLen = new Map();
    await deps();
    door.rec = mods.door.newRecord();
    door.noSave = false;
    let base = null;
    let key = null;
    try { base = await storeDb(); key = await storeKey(); } catch (e) { unreadable = String((e && e.message) || e); door.noSave = true; return kept.logs; }
    try {
      const box = await mods.ostore.getPart(base, did, 'door');
      if (box) door.rec = mods.door.recordFromJson(await mods.ostore.unseal(key, box)) || mods.door.newRecord();
    } catch (_e) { door.noSave = true; } // does not open: never written over
    try {
      // Every object record (one record per object, named by its object id, BUG-494, BUG-514). This
      // tab is the one writer of the state record (it holds the writer lock, `ensureWriter`).
      const parts = { recs: await mods.ostore.getRange(base, did, 'o:'), body: await mods.ostore.getPart(base, did, 'body') };
      const { logs, ids } = await logsOf(parts.recs, key);
      for (const id of Object.keys(ids)) savedLen.set(id, ids[id]);
      const v = parts.body ? (await mods.ostore.unseal(key, parts.body)) || {} : {};
      kept = { logs, outbox: v.outbox || [], pins: v.pins || { pins: {}, changes: {} }, hw: v.hw || {}, answers: await answersStored(base, did, key), chats: await chatsStored(base, did, key), seen: v.seen || {} };
    } catch (e) {
      unreadable = String((e && e.message) || e);
    }
    return kept.logs;
  }
  /** The chat line records as chats ({orgId: chat}). A record that does not read is left out (it is
   *  never written over: each line is its own record). */
  async function chatsStored(base, did, key, prefix = 's:') {
    const out = {};
    for (const [, rec] of await mods.ostore.getRange(base, did, prefix)) {
      try {
        const v = (await mods.ostore.unseal(key, rec)) || {};
        const k = typeof v.org === 'string' ? mods.ch.keptFromJson(v) : null;
        if (k) mods.ch.keep((out[v.org] = out[v.org] || mods.ch.newChat()), k);
      } catch (_e) { /* does not open: left out */ }
    }
    return out;
  }
  /** A chat line's record name: the organisation's tag, then a tag of its sender and id (so a key
   *  names neither). */
  function lineRecord(orgId, k) { return 's:' + orgTag(orgId) + ':' + mods.org.hex(mods.blake3(new TextEncoder().encode('org line\n' + k.from + '\n' + k.line.id))).slice(0, 32); }
  /** The answers part as books ({orgId: book}); none when there is none. A part that does not open
   *  throws, as the body's does, so it is never written over. */
  async function answersStored(base, did, key) {
    const box = await mods.ostore.getPart(base, did, 'answers');
    const v = box ? (await mods.ostore.unseal(key, box)) || {} : {};
    const out = {};
    for (const id of Object.keys(v)) out[id] = mods.ans.bookFromJson(v[id]);
    return out;
  }
  /** Object records ([part, sealed {org, sub}]) as logs: records come in id order; each log is put
   *  back in the order signed (then by id), the nearest to the order stored. {logs, ids}. */
  async function logsOf(recs, key) {
    const logs = {};
    const ids = {};
    for (const [part, rec] of recs) {
      const o = (await mods.ostore.unseal(key, rec)) || {};
      if (typeof o.org !== 'string' || !o.sub) continue;
      (logs[o.org] = logs[o.org] || []).push([o.sub, mods.ostore.recordId(part)]);
    }
    for (const id of Object.keys(logs)) {
      logs[id].sort((a, b) => (a[0].created_at || 0) - (b[0].created_at || 0) || (a[1] < b[1] ? -1 : a[1] > b[1] ? 1 : 0));
      ids[id] = logs[id].map((x) => x[1]);
      logs[id] = logs[id].map((x) => x[0]);
    }
    return { logs, ids };
  }
  /** The logs as the keeping tab has written them, read now, for a tab that does not keep them (it
   *  reads, keeps no copy and writes only its own entries and handoffs, 8c.8): every organisation,
   *  or only `orgId`. */
  async function readStored(did, orgId) {
    await deps();
    const prefix = orgId ? mods.ostore.recordName(orgTag(orgId), '') : 'o:';
    return (await logsOf(await mods.ostore.getRange(await storeDb(), did, prefix), await storeKey())).logs;
  }
  /** What the store holds, read now WITHOUT keeping the organisations (the lock is never asked
   *  for, nothing is written): for a tab that only reads, the Chat tab's Calendar reminders (rung
   *  3f, web/chat/chat-reminders.js). {did, me, logs, ids, books} for my identity (`me` my public
   *  key's bytes, `ids[org]` its log's object ids in order, so a reader refolds only a log that
   *  changed, `books` the answers), or null without an identity or a store that opens. */
  async function peek() {
    try {
      const m = await me();
      if (!m) return null;
      await deps();
      const base = await storeDb();
      const key = await storeKey();
      const { logs: held, ids } = await logsOf(await mods.ostore.getRange(base, m.did, 'o:'), key);
      return { did: m.did, me: m.pub, logs: held, ids, books: await answersStored(base, m.did, key) };
    } catch (_e) {
      return null;
    }
  }
  /** The logs: this tab's kept copy where it keeps them, else read from the store now. */
  async function logs(did) { return (await ensureWriter(did)) ? load(did) : readStored(did); }
  /** Mark the copy changed: written with the batch (after a 2-second quiet spell, at most 10 s after
   *  its first change). */
  function saveBody() {
    if (!keptFor) return Promise.resolve();
    const now = Date.now();
    if (!saveTimer) firstChange = now;
    clearTimeout(saveTimer);
    saveTimer = setTimeout(() => { saveTimer = null; saveNow(); }, Math.max(0, Math.min(2000, firstChange + 10000 - now)));
    return Promise.resolve();
  }
  /** The tag naming an organisation's object records (so a key says nothing of the organisation). */
  function orgTag(id) { return mods.org.hex(mods.blake3(new TextEncoder().encode('org part\n' + id))).slice(0, 24); }
  function save(did, logs) { if (kept && keptFor === did) kept.logs = logs; return saveBody(); }
  /** The door's record changed: written with the batch. */
  function saveDoor() { doorDirty = true; return saveBody(); }
  /** Write what changed now, in one transaction: the objects stored since the last write, each once
   *  (and the records of organisations forgotten taken away), the body, the door's record, and the
   *  handoffs taken since the last write deleted (their deliveries are in this body). Other tabs are
   *  told the store changed. */
  function saveNow() {
    clearTimeout(saveTimer);
    saveTimer = null;
    if (!keptFor || !kept || writer.held !== true) return saving;
    const did = keptFor;
    saving = saving.then(async () => {
      let handedNow = [];
      try {
        const key = await storeKey();
        const puts = [];
        const gone = [];
        let saved = null;
        if (doorDirty && !door.noSave && door.rec) puts.push(['door', await mods.ostore.seal(key, mods.door.recordToJson(door.rec))]);
        doorDirty = false;
        if (unreadable) say('orgs.store.unreadable', { why: unreadable });
        else {
          const plan = mods.ostore.recordsToSave(savedLen, kept.logs, orgTag, (s) => mods.org.objectIdOf(s, mods.blake3));
          for (const [part, value] of plan.puts) puts.push([part, await mods.ostore.seal(key, value)]);
          gone.push(...plan.gone);
          puts.push(['body', await mods.ostore.seal(key, { outbox: kept.outbox, pins: kept.pins, hw: kept.hw, seen: kept.seen })]);
          const owed = linesOwed;
          linesOwed = [];
          try {
            for (const [part, value] of owed) puts.push([part, await mods.ostore.seal(key, value)]);
          } catch (e) { linesOwed = owed.concat(linesOwed); throw e; }
          if (answersDirty) {
            const books = {};
            for (const id of Object.keys(kept.answers)) books[id] = mods.ans.bookToJson(kept.answers[id]);
            puts.push(['answers', await mods.ostore.seal(key, books)]);
            answersDirty = false;
          }
          saved = plan.saved;
          handedNow = handedGone;
          handedGone = [];
          gone.push(...handedNow);
        }
        if (puts.length || gone.length) await mods.ostore.putParts(await storeDb(), did, puts, gone);
        if (saved) savedLen = saved; // counted stored only once the transaction is done
        if (puts.length || gone.length) tell('saved');
        if (!unreadable) await askPersistOnce();
      } catch (e) {
        handedGone = handedNow.concat(handedGone); // still stored: deleted with the next write
        say('orgs.store.unreadable', { why: String((e && e.message) || e) });
      }
    });
    return saving;
  }
  // The browser is asked once, when the engine first saves, to keep this site's storage under
  // pressure; what it answered is logged and, when it refused, said on the page (`persist()`).
  let persistAsked = false;
  let persisted = null;
  async function askPersistOnce() {
    if (persistAsked) return;
    persistAsked = true;
    persisted = await mods.ostore.askPersist(window.navigator);
    console.info('[orgs] navigator.storage.persist() answered:', persisted);
  }

  // ── Tabs (8c.8): the keeping tab hears a handoff at once over a BroadcastChannel named for the
  // identity (local to this browser; nothing leaves it), and once a minute in a browser without one;
  // a tab that does not keep the organisations hears when the keeping tab wrote. ──
  let channel = null;
  function listen(did) {
    if (channel || typeof window.BroadcastChannel !== 'function') return;
    channel = new window.BroadcastChannel('orgs:' + did);
    channel.onmessage = (e) => {
      const type = e && e.data && e.data.type;
      if (type === 'handoff' && writer.held === true) inOrder(() => takeHandoffs());
      else if (type === 'saved' && writer.held !== true) emit({ type: 'stored' });
    };
  }
  function tell(type) { if (channel) { try { channel.postMessage({ type }); } catch (_e) { /* the channel closed with its page */ } } }
  /** A handoff's part name: when it was made, so the keeping tab takes them in the order signed, then
   *  a random id, so two tabs never write one name. */
  function handoffName() { return HANDOFF + String(Date.now()).padStart(15, '0') + ':' + newRef().slice(5); }
  /** Hand `subs` (entries or a founding, for `orgId`) and outbox `items` to the keeping tab: each
   *  object's record and the handoff in one transaction (an entry is saved before it is sent, X5).
   *  `signed`: the entries were signed here, so the keeping tab queues their deliveries and passes as
   *  for its own (`box`: the accept card's box); otherwise they are only kept (a pasted text). */
  async function handOver(did, orgId, subs, items, signed, box, answers, said) {
    const { ostore, org, blake3 } = await deps();
    const key = await storeKey();
    const puts = [];
    for (const s of subs) puts.push([ostore.recordName(orgTag(orgId), org.objectIdOf(s, blake3)), await ostore.seal(key, { org: orgId, sub: s })]);
    puts.push([handoffName(), await ostore.seal(key, { org: orgId, subs, items, signed: !!signed, box: box !== false, answers: answers || [], said: said || [] })]);
    await ostore.putParts(await storeDb(), did, puts);
    tell('handoff');
  }
  /** Take what other tabs handed over (the keeping tab only): every object merged first (so an entry
   *  that follows another in the same take folds with it), then each signed entry's deliveries and
   *  passes queued as for one this tab signed, and the handoff's own items; one write puts them in
   *  the state record and deletes the handoffs, and only then are they sent. */
  async function takeHandoffs() {
    if (writer.held !== true || !kept || unreadable) return;
    const m = await me();
    if (!m || m.did !== keptFor) return;
    const { org, blake3, ostore } = await deps();
    const key = await storeKey();
    const fresh = [];
    for (const [part, box] of await ostore.getRange(await storeDb(), m.did, HANDOFF)) {
      if (handed.has(part)) continue;
      handed.add(part);
      try {
        const h = await ostore.unseal(key, box);
        if (h && typeof h.org === 'string' && Array.isArray(h.subs)) fresh.push([part, h]);
      } catch (_e) { /* does not open: left as it is, never written over */ }
    }
    if (!fresh.length) return;
    const logs = kept.logs;
    for (const [, h] of fresh) {
      logs[h.org] = logs[h.org] || [];
      org.merge(h.org, logs[h.org], h.subs, blake3);
    }
    for (const [part, h] of fresh) {
      // My own answers given in that tab: kept here as mine (their deliveries are the handoff's items).
      for (const r of Array.isArray(h.answers) ? h.answers : []) {
        const a = mods.ans.fromJson(r);
        if (a && mods.ans.keep(bookOf(h.org), m.did, a)) answersDirty = true;
      }
      // My own lines said in that tab: kept here as mine (their deliveries are the handoff's items).
      const said = mods.ch.readList(Array.isArray(h.said) ? h.said : []) || [];
      keepLines(m, h.org, mods.ch.take(chatOf(h.org), null, m.pub, m.pub, said, Date.now(), blake3));
      if (h.signed) {
        for (const s of h.subs) {
          const act = org.parseAct(s);
          if (act) await afterSigned(m, logs, h.org, org.objectIdOf(s, blake3), act, h.box !== false);
        }
      }
      queue(Array.isArray(h.items) ? h.items : []);
      handedGone.push(part);
    }
    save(m.did, logs);
    await saveNow(); // their deliveries with the state record, the handoffs deleted, in ONE transaction
    pump();
    render();
  }

  // The organisation door's state for this browser: the record (saved as its own part), my serial and
  // tag keys, the relay's day, when my rows were last read, and what a page says.
  const door = { rec: null, noSave: false, keys: null, today: null, askedAt: 0, ask: false, blocked: new Set(), removalRows: new Set(), budgetOut: null, spent: [0, 0], budget: null, full: false, box: true };

  async function stateOf(logs, orgId) {
    const { org, blake3, pqVerify } = await deps();
    const r = await org.fold(orgId, logs[orgId] || [], Date.now(), { blake3, pqVerify });
    return r.state || null;
  }

  /** The fold an act is signed against: a member's, or for an acceptance the invitee's (rung 2). */
  async function viewFor(logs, orgId, act) {
    const { org, blake3, pqVerify } = await deps();
    const f = act.act === 'accept' ? org.foldInvitation : org.fold;
    return (await f(orgId, logs[orgId] || [], Date.now(), { blake3, pqVerify })).state || null;
  }

  /** Sign a change: here when this tab keeps the organisations, else handed to the tab that does. */
  async function sign(orgId, act) {
    const m = await me();
    if (!m) throw new Error('no identity in this browser');
    if (await ensureWriter(m.did)) return signAct(m, await load(m.did), orgId, act);
    return signElsewhere(m, orgId, act);
  }

  async function signAct(m, logs, orgId, act) {
    const { org, blake3 } = await deps();
    const before = await viewFor(logs, orgId, act);
    const built = await org.buildEntry(orgId, act, { authorPublicKey: m.pub, sign: m.sign, blake3, prev: before ? before.heads : [] });
    logs[orgId] = logs[orgId] || [];
    org.merge(orgId, logs[orgId], [built.submission], blake3);
    const refused = await afterSigned(m, logs, orgId, built.objectId, act, door.box);
    if (!refused && act.act === 'accept') door.box = true;
    save(m.did, logs);
    await saveNow(); // the person's own act is written at once
    pump();
    return { built, refused };
  }

  /** A change signed in a tab that does not keep the organisations (8c.8): signed against the copy
   *  the keeping tab has written, then handed over, so nothing here writes the state record or sends.
   *  A refused entry is kept, as `signAct` keeps it, and the keeping tab's fold sends it only when it
   *  applies there. */
  async function signElsewhere(m, orgId, act) {
    const { org, blake3 } = await deps();
    const logs = await readStored(m.did, orgId);
    const before = await viewFor(logs, orgId, act);
    const built = await org.buildEntry(orgId, act, { authorPublicKey: m.pub, sign: m.sign, blake3, prev: before ? before.heads : [] });
    logs[orgId] = logs[orgId] || [];
    org.merge(orgId, logs[orgId], [built.submission], blake3);
    const st = await viewFor(logs, orgId, act);
    const line = st && st.log.find((l) => l.entryId === built.objectId);
    const refused = line ? line.refused : 'malformed';
    await handOver(m.did, orgId, [built.submission], [], true, door.box);
    if (!refused && act.act === 'accept') door.box = true;
    return { built, refused };
  }

  /** What an entry signed in this browser (in this tab, or handed over by another) sets going once it
   *  applies in `logs`: the door's note that this browser signed it (X3: a join through an invitation
   *  is streamed by the device that signed it, kept until it can no longer be accepted; any other
   *  entry for a day), its deliveries to each member and my own mailbox, and the passes it owes
   *  (`box`: the accept card's box). Returns why it was refused, or null. */
  async function afterSigned(m, logs, orgId, objectId, act, box) {
    const { om } = await deps();
    const st = await viewFor(logs, orgId, act);
    const line = st && st.log.find((l) => l.entryId === objectId);
    const refused = line ? line.refused : 'malformed';
    if (refused) return refused;
    const inv = act.act === 'invite' ? st.invites.get(objectId) : null;
    const now = Date.now();
    if (door.rec) { mods.door.noteSigned(door.rec, orgId, objectId, inv ? Math.max(inv.until, now + DAY) : now + DAY, now); saveDoor(); }
    queue(om.deliveries(st, m.pub, objectId, act, inv ? [orgId, ...inv.support, objectId] : null));
    await doorOwed(orgId, st, act, box);
    return null;
  }

  /** Found an organisation: its founding kept, and a copy queued to my own mailbox (my other devices). */
  async function found(f) {
    const m = await me();
    if (!m) throw new Error('no identity in this browser');
    const { org, blake3 } = await deps();
    const built = await org.buildFounding(f, { authorPublicKey: m.pub, sign: m.sign, blake3 });
    const self = { org: built.objectId, to: m.hex, ids: [built.objectId] }; // my other devices
    if (!(await ensureWriter(m.did))) { await handOver(m.did, built.objectId, [built.submission], [self], false); return built; }
    const logs = await load(m.did);
    logs[built.objectId] = [built.submission];
    queue([self]);
    save(m.did, logs);
    await saveNow();
    pump();
    return built;
  }

  /** Keep a pasted text's objects (an invitation, an acceptance or an update): how many were new. */
  async function open(orgId, objects) {
    const m = await me();
    if (!m) throw new Error('no identity in this browser');
    const { org, blake3 } = await deps();
    if (!(await ensureWriter(m.did))) {
      const stored = await readStored(m.did, orgId);
      const log = stored[orgId] || [];
      const added = org.merge(orgId, log, objects, blake3);
      if (added) await handOver(m.did, orgId, log.slice(log.length - added), [], false);
      return added;
    }
    const logs = await load(m.did);
    logs[orgId] = logs[orgId] || [];
    const added = org.merge(orgId, logs[orgId], objects, blake3);
    if (!logs[orgId].length) delete logs[orgId];
    save(m.did, logs);
    await saveNow();
    return added;
  }

  /** Forget an organisation in this browser, its waiting deliveries with it (the keeping tab only). */
  async function forget(orgId) {
    const m = await me();
    if (!m || !(await ensureWriter(m.did))) return false;
    const logs = await load(m.did);
    delete logs[orgId];
    kept.outbox = kept.outbox.filter((x) => x.org !== orgId);
    if (kept.answers[orgId]) { delete kept.answers[orgId]; answersDirty = true; }
    // Its chat too: the lines kept, the read position, and (after the write) each line's record.
    delete kept.chats[orgId];
    delete kept.seen[orgId];
    linesOwed = linesOwed.filter(([, v]) => v.org !== orgId);
    save(m.did, logs);
    await saveNow();
    const lines = await mods.ostore.getRange(await storeDb(), m.did, 's:' + orgTag(orgId) + ':');
    if (lines.length) await mods.ostore.putParts(await storeDb(), m.did, [], lines.map(([part]) => part));
    return true;
  }

  // ── Delivery (rung 2, docs/design/organisations.md section 3; 2026-11-15) ──
  // Every change this browser signs goes to each member as a sealed DM, and my mailbox's
  // organisation notes are taken in. The rules are /shared/org-mail.js (the twin of the desktop's
  // src/gui/org_mail.rs). The engine signs in on the page's /shared/relay-session.js session when it
  // was given one, else on its own, reads its own mailbox, and seals to a member only with the
  // Kyber768 key on their own key card, checked here (/shared/key-card.js) and pinned in the
  // encrypted store; a key a server merely says is never sealed to. What waits to go is kept in the
  // same store, so a closed tab loses nothing.
  const mail = { session: null, bound: false, ref: null, after: 0, unreachable: new Set(), parked: [], sent: new Map(), asked: new Set(), pumping: false };
  // The page's own relay session, when it handed one to start() (its page starts it), else null.
  let pageSession = null;
  let chain = Promise.resolve();
  function inOrder(fn) { chain = chain.then(fn).catch((e) => console.warn('[orgs] delivery:', e && e.message)); return chain; }
  const pause = (ms) => new Promise((r) => setTimeout(r, ms));
  async function dmKeys() { return typeof window.getPqDmKeys === 'function' ? window.getPqDmKeys() : null; }
  function newRef() { return 'orgs-' + [...crypto.getRandomValues(new Uint8Array(12))].map((b) => b.toString(16).padStart(2, '0')).join(''); }

  /** Keep deliveries to send. One that waits already for the same recipient, organisation and
   *  entries takes the new one's passes and answers instead of being repeated: passes routed to a
   *  forwarder ride on its waiting delivery, never dropped (BUG-493; the desktop's OrgStore::queue); a
   *  later answer takes an earlier one's place (/shared/org-answers.js merged). */
  function queue(items) {
    const same = (a, b) => a.pass === b.pass && (a.from || null) === (b.from || null) && (a.to || null) === (b.to || null);
    for (const it of items) {
      const have = kept.outbox.find((x) => x.org === it.org && x.to === it.to && x.ids.join() === it.ids.join());
      if (!have) { kept.outbox.push(it); continue; }
      // A join's stream joins a waiting delivery to the same newcomer from the earlier position.
      if (Number.isInteger(it.from)) have.from = Number.isInteger(have.from) ? Math.min(have.from, it.from) : it.from;
      for (const p of it.passes || []) {
        have.passes = have.passes || [];
        if (!have.passes.some((q) => same(q, p))) have.passes.push(p);
      }
      if (it.rsvp && it.rsvp.length) have.rsvp = mods.ans.merged(have.rsvp, it.rsvp);
      if (it.say && it.say.length) have.say = mods.ch.merged(have.say || [], it.say);
    }
  }
  /** Every note on its way goes back in the queue, passes and all (the connection ended, or the
   *  relay skipped answers): the desktop's engine/org_mail.rs `unanswered`. */
  function unanswered() {
    queue([...mail.sent.values()].map((x) => x.it));
    mail.sent.clear();
  }

  async function startMail() {
    if (mail.session || (!pageSession && typeof window.createRelaySession !== 'function') || typeof window.pqDmSeal !== 'function') return;
    const m = await me();
    if (!m || !(await ensureWriter(m.did))) return; // only the tab that keeps the organisations delivers
    await load(m.did); // the kept copy is read before the first mailbox page
    if (mail.session) return; // started meanwhile
    mail.session = pageSession || window.createRelaySession({
      getIdentity: async () => m.id,
      signBytes: (secret, bytes) => window.pqSignMessage(secret, bytes),
      WebSocket: window.WebSocket, location: window.location, storage: window.localStorage,
    });
    mail.session.subscribe(onSession);
    if (pageSession) onSession({ type: 'state' }, pageSession.state); // it may be signed in already
    else mail.session.start();
  }

  /** The relay session's events: its state, and every frame after the sign-in. */
  function onSession(ev, st) {
    const bound = st.status === 'bound';
    if (bound && !mail.bound) { door.askedAt = 0; inOrder(() => fetchMail((kept && kept.hw[location.host]) || 0)); }
    // A connection that ended takes the answers of everything on its way with it (the relay may
    // even have ended it for a frame it would not take): back in the queue, passes and all, to go
    // on the next connection (BUG-491; D4: "on reconnecting").
    if (!bound && mail.bound && kept) { unanswered(); saveBody(); }
    mail.bound = bound;
    if (ev.type !== 'frame') return;
    const msg = ev.msg;
    if (msg.type === 'dm_batch') inOrder(() => takeBatch(msg));
    else if (msg.type === 'dm_new') inOrder(() => takeLive(msg));
    else if (msg.type === 'key_cards') inOrder(() => takeCards(msg));
    else if (msg.type === 'dm_put_ok' || msg.type === 'dm_put_refused') answer(msg);
    else if (msg.type === 'resync') inOrder(() => resync());
    else if (msg.type === 'cert_rows') inOrder(() => onRows(msg));
    else if (msg.type === 'cert_restored') { door.ask = true; pump(); }
    else if (msg.type === 'cert_refused' && msg.reason === 'full') { door.full = true; render(); }
  }

  /** `resync` (BUG-466): this page's socket fell behind the relay's broadcast channel and the relay
   *  skipped what it missed: mail (the last note too, which no later one would reveal), a page of
   *  this page's fetch, or a put's answer. The mailbox is fetched again from the read position, and
   *  each note on its way goes back in the queue, to go again once that fetch is read (a member's
   *  page keeps an object once), as the desktop's engine/org_mail.rs `unanswered`. */
  function resync() {
    unanswered();
    fetchMail((kept && kept.hw[location.host]) || 0);
  }

  function fetchMail(after) {
    mail.ref = newRef();
    mail.after = Number(after) || 0;
    mail.session.send({ type: 'dm_fetch', after_id: mail.after, ref: mail.ref });
  }

  async function takeBatch(msg) {
    if (Number.isInteger(msg.today) && msg.today > 0) door.today = msg.today; // the relay's day, whoever's page
    // The relay's own daily door allowance (BUG-499): the reserve counts against it.
    if (Number.isInteger(msg.door_day_mib) && msg.door_day_mib > 0) door.budget = msg.door_day_mib * 1024 * 1024;
    // The relay's count of the door bytes my key spent today, every device together: the reserve is
    // reckoned from it (BUG-504).
    const dr = mods.door;
    if (dr) dr.spentAtRelay(door, msg.today, msg.door_spent);
    if (!mail.ref || msg.ref !== mail.ref) return; // another device's page of my mailbox
    let last = mail.after;
    for (const item of msg.messages || []) {
      if (item.id > last) last = item.id;
      if (item.content) await (item.door === 'org' ? takeDoor(item) : takeEnvelope(item.content));
    }
    if (last > (kept.hw[location.host] || 0)) kept.hw[location.host] = last;
    await saveNow(); // one write per mailbox page (BUG-494), the read position with what it read
    if (msg.done === false) { fetchMail(last); return; }
    mail.ref = null;
    render();
    pump();
  }

  async function takeLive(msg) {
    if (!msg.content) return;
    live = true; // what this note brings may ring (a mailbox page's never does)
    let took;
    try { took = await (msg.door === 'org' ? takeDoor(msg) : takeEnvelope(msg.content)); } finally { live = false; }
    // The read position moves on live mail only once this page's own fetch is done (the chat's
    // rule, 10o O1), and only to the very next number (BUG-466, 2026-12-08; the chat's
    // handleDmNew): one past that means mail between was skipped on the way (a socket behind the
    // relay's broadcast channel), so the mailbox is fetched again from the read position.
    const hw = kept.hw[location.host] || 0;
    const id = Number(msg.id);
    const skipped = !mail.ref && id > hw + 1;
    if (!mail.ref && id === hw + 1) kept.hw[location.host] = id;
    await saveBody();
    if (skipped) fetchMail(hw);
    if (took) { render(); pump(); }
  }

  /**
   * One envelope from my mailbox opened: an organisation note to me, its inner signature checked by
   * its sender's key. Both parts are read by the one strict DM reader both apps share (BUG-517,
   * /shared/strict-json.js dmEnvelope, dmInner and dmVerify; the desktop's dm_pq.rs read_inner).
   */
  async function openNote(content) {
    const keys = await dmKeys();
    const m = await me();
    if (!keys || !m) return null;
    const S = window.HosStrictJson;
    let json;
    try {
      const env = S.dmEnvelope(content);
      if (!env.ok) return null;
      json = await window.pqDmOpen(keys.kyberSecret, env.ek, env.nonce, env.ct);
    } catch (_e) { return null; }
    if (!json) return null;
    // The fields first (no signature checked), so other mail costs one open and no check.
    const fields = S.dmInner(json);
    if (!fields.ok || !mods.om.isNote(fields.inner.text) || fields.inner.to !== m.hex) return null;
    const read = await S.dmVerify(json, (pub, msg, sig) => window.pqVerifyMessage(pub, msg, sig));
    if (!read.ok) return null;
    const inner = read.inner;
    const note = mods.om.parseNote(inner.text);
    return note ? { m, inner, note } : null;
  }
  /** An organisation note by the ORDINARY path (no pass): the door's switches and losses hold here
   *  too (BUG-492; /shared/org-door.js ordinaryGate), so a sender I turned off, or one lost here,
   *  does not come round by a friendship or an "anyone" setting. */
  async function takeEnvelope(content) {
    const o = await openNote(content);
    if (!o) return false;
    if (!kept || keptFor !== o.m.did) await load(o.m.did);
    if (door.rec) {
      const { org, door: dr, blake3, pqVerify } = await deps();
      const mine = kept.logs[o.note.org] || [];
      const st = mine.length ? (await org.fold(o.note.org, mine, Date.now(), { blake3, pqVerify })).state : null;
      // The door's switches and losses hold on the ordinary path too (BUG-492).
      const v = dr.ordinaryGate(door.rec, o.m.hex, o.note.org, st, o.inner.from, Date.now());
      if (v === 'drop_mark') {
        // Marked as a door note would be, under the serial of my pass for them (D5, *Reconciling*).
        const keys = await doorKeys();
        if (keys) {
          const s = dr.serialOf(keys, o.note.org, o.inner.from, mods.noble.blake3);
          const mk = door.rec.marks.get(s) || { org: o.note.org, who: o.inner.from, pending: false, named: [] };
          mk.pending = true;
          door.rec.marks.set(s, mk);
          await saveDoor();
        }
      }
      if (v !== 'take') return false;
    }
    await take(o.m, o.note.org, hexToBytes(o.inner.from), o.note.objects, mods.door.passesOf(o.inner.text), mods.ans.ofNote(o.inner.text), mods.ch.ofNote(o.inner.text));
    return true;
  }
  /** Door mail (D3): taken only when the gate lets it in; otherwise dropped, never shown. */
  async function takeDoor(item) {
    const o = await openNote(item.content);
    const keys = await doorKeys();
    if (!o || !keys) return false;
    const { org, door: dr, blake3, pqVerify, noble } = await deps();
    if (!kept || keptFor !== o.m.did) await load(o.m.did);
    const now = Date.now();
    const mine = kept.logs[o.note.org] || [];
    // My copy as a member sees it; where I am no member (yet), as the invitee sees the invitation.
    let st = mine.length ? (await org.fold(o.note.org, mine, now, { blake3, pqVerify })).state : null;
    if (mine.length && !(st && dr.isMember(st, o.m.pub))) st = (await org.foldInvitation(o.note.org, mine, now, { blake3, pqVerify })).state || st;
    const pass = typeof item.pass === 'string' ? item.pass : null;
    const v = dr.gate(door.rec, keys, o.m.hex, o.note.org, st, o.inner.from, pass, now, noble.blake3);
    if (v === 'take') {
      if (pass && Number.isInteger(item.until)) dr.used(door.rec, o.note.org, o.inner.from, pass, item.until);
      await take(o.m, o.note.org, hexToBytes(o.inner.from), o.note.objects, dr.passesOf(o.inner.text), mods.ans.ofNote(o.inner.text), mods.ch.ofNote(o.inner.text));
      await saveDoor();
      return true;
    }
    if (v === 'drop_mark') {
      const mk = door.rec.marks.get(pass) || { org: o.note.org, who: o.inner.from, pending: false, named: [] };
      mk.pending = true;
      door.rec.marks.set(pass, mk);
      await saveDoor();
    }
    return false;
  }

  /** Judge and take one note's objects; the inviter forwards an acceptance of its own invitation. The
   *  answers it carries (`rsvp`, rung 3e) are taken once its entries are merged, from a member of my
   *  copy or my own key only; a note set aside (parked) or not taken keeps none of them. Its chat
   *  lines (`say`, rung 3g) the same way: a non-member's are dropped. */
  async function take(m, orgId, from, objects, passes, rsvp, say) {
    const { org, om, blake3, pqVerify } = await deps();
    const d = { blake3, pqVerify };
    const now = Date.now();
    if (!kept || keptFor !== m.did) await load(m.did);
    const logs = kept.logs;
    const mine = logs[orgId] || [];
    const verdict = await om.judge(orgId, mine, objects, m.pub, from, now, d);
    if (verdict === 'park') {
      mail.parked.push({ orgId, from, objects, passes });
      if (mail.parked.length > om.PARKED_MAX) mail.parked.shift();
      return;
    }
    if (verdict !== 'merge') return;
    const before = mine.length ? (await org.fold(orgId, mine, now, d)).state : null;
    logs[orgId] = mine;
    const added = org.merge(orgId, logs[orgId], objects, blake3);
    await takePasses(m, orgId, org.hex(from), passes || []);
    if (rsvp && rsvp.length) {
      const st = (await org.fold(orgId, logs[orgId], now, d)).state;
      if (mods.ans.take(bookOf(orgId), st, m.pub, from, rsvp, blake3)) { answersDirty = true; await saveBody(); render(); }
    }
    if (say && say.length) {
      const st = (await org.fold(orgId, logs[orgId], now, d)).state;
      const fresh = mods.ch.take(chatOf(orgId), st, m.pub, from, say, now, blake3);
      if (fresh.length) {
        keepLines(m, orgId, fresh);
        if (org.hex(from) !== m.hex) emit({ type: 'lines', orgId, from: org.hex(from), lines: fresh, live });
        await saveBody();
        render();
      }
    }
    if (!added) return;
    const after = (await org.fold(orgId, logs[orgId], now, d)).state;
    if (before && after) {
      afterChange(m, orgId, before, after);
      news(m, orgId, before, after);
      // A join through my invitation: the newcomer gets the whole log as ONE stream item (BUG-510),
      // streamed by the device that signed the invitation, or by another of mine only when that one
      // has signed nothing for a day (X3, BUG-504: two devices each streamed it against one key's
      // door budget). Every device forwards the acceptance to the other members.
      for (const j of om.joinedByMyInvitation(before, after, m.pub)) {
        if (!door.rec || mods.door.streamsJoin(door.rec, orgId, j.invite, after, m.pub, now)) queue([om.joinStream(orgId, org.hex(j.key))]);
        for (const x of after.members.values()) {
          const k = org.hex(x.key);
          if (k !== org.hex(j.key) && k !== m.hex) queue([{ org: orgId, to: k, ids: [j.accept] }]);
        }
      }
    }
    if (!before) {
      const lenient = (await org.foldInvitation(orgId, logs[orgId], now, d)).state;
      const inv = lenient && !org.memberOf(lenient, m.pub) && org.openInvites(lenient, now).find((i) => i.whoDid === m.did);
      if (inv) emit({ type: 'invited', orgId, inviteId: inv.id, org: lenient.name });
    }
    await saveBody();
    const again = mail.parked.filter((p) => p.orgId === orgId);
    mail.parked = mail.parked.filter((p) => p.orgId !== orgId);
    for (const p of again) await take(m, p.orgId, p.from, p.objects, p.passes);
  }

  async function takeCards(msg) {
    let dirty = false;
    for (const raw of Array.isArray(msg.cards) ? msg.cards : []) {
      const card = window.HosKeyCard ? window.HosKeyCard.parseCard(raw) : null;
      if (!card) continue;
      // Only a card this page asked for is taken (the owner branch's third review, W1: a relay
      // pushed cards nobody asked for, and they were pinned on first sight).
      if (!mail.asked.has(card.key)) { console.warn('orgs: dropped a key card this page never asked for'); continue; }
      mail.asked.delete(card.key);
      if (!(await window.HosKeyCard.cardFor(card, card.key, (p, x, s) => window.pqVerifyMessage(p, x, s)))) continue;
      if (window.HosKeyCard.take(kept.pins, card).dirty) dirty = true;
    }
    if (dirty) { await saveBody(); pump(); }
  }

  function answer(msg) {
    const sent = mail.sent.get(msg.ref);
    if (!sent) return;
    const it = sent.it;
    mail.sent.delete(msg.ref);
    const k = it.org + '|' + it.to;
    const dr = mods.door;
    // The relay's count of the door bytes my key spent today, every device together (BUG-504).
    if (msg.type === 'dm_put_ok') { mail.unreachable.delete(k); dr.spentAtRelay(door, door.today, msg.door_spent); return; }
    // What the refusal means (/shared/org-mail.js onRefused, D4): the day's budget (nothing goes
    // until the relay's next day); the server's burst, or a pass of theirs that ran out by the relay's
    // day (forgotten, so the note goes the ordinary way; on its last day it still holds, BUG-506);
    // its size (dropped: the packer keeps every note far below the limit); and every other refusal
    // (a pass still within its day was withdrawn, a mute, an unwritable mailbox): the note does NOT
    // go round by the ordinary way (BUG-492), the passes it forwarded go back on the waiting list
    // (D4: a pass leaves it only once its note is put; BUG-512: only reach did), and they are listed
    // as not reachable. My own passes wait in `given` for their resend.
    const ran = !!door.rec && dr.ranOut(door.rec, it.org, it.to, door.today);
    const what = mods.om.onRefused(msg.reason, ran);
    if (what === 'budget_out') { door.budgetOut = door.today; queue([it]); render(); return; }
    if (what === 'again') {
      if (msg.reason === 'reach') { door.rec.held.delete(dr.pairKey(it.org, it.to)); saveDoor(); }
      queue([it]);
      setTimeout(pump, msg.reason === 'rate' ? 5000 : 1000);
      return;
    }
    if (what === 'drop') { console.error('[orgs] a note was refused for its size and dropped'); return; }
    const fw = (it.passes || []).filter((p) => p.from || p.to);
    if (fw.length && door.rec) {
      const fk = dr.pairKey(it.org, it.to);
      const have = door.rec.forward.get(fk) || [];
      for (const p of fw) if (!have.some((h) => h.pass === p.pass)) have.push(p);
      door.rec.forward.set(fk, have);
      saveDoor();
    }
    mail.unreachable.add(k);
    render();
  }

  /** One signed, padded, sealed DM carrying `text` to `to`, sealed to `kyberB64` (Chat's own shape). */
  async function sealedPut(m, to, kyberB64, text) {
    const ts = Date.now();
    const sig = await window.pqSignMessage(m.id.dilithiumSecret, new TextEncoder().encode(`hum/dm/v2\n${m.hex}\n${to}\n${ts}\n${text}`));
    if (!sig) return null;
    const inner = { v: 2, from: m.hex, to, ts, text, sig: b64(sig) };
    // Padded in UTF-8 bytes, as Chat and the desktop pad (BUG-328; scripts/tests/dm-padding-web.test.js).
    const bare = new TextEncoder().encode(JSON.stringify(inner)).length;
    const bucket = [256, 1024, 4096, 16384, 32768, 65536].find((x) => bare + 12 <= x) || (bare + 12);
    inner.pad = ' '.repeat(Math.max(0, bucket - bare - 12));
    const sealed = await window.pqDmSeal(kyberB64, JSON.stringify(inner));
    if (!sealed) return null;
    return mods.om.noteFrame(to, JSON.stringify({ v: 2, ek_ct_b64: sealed.ek_ct_b64, nonce_b64: sealed.nonce_b64, ct_b64: sealed.ct_b64 }), undefined, null);
  }

  // How long a note waits for the relay's answer before it goes again (D4, *An answer that never
  // comes*; the receiving page keeps an object once, so a repeat changes nothing).
  const ANSWER_WAIT_MS = 120000;
  const BURST = 6;

  /** Send what waits, at the server's pace (a burst of six, then one a second). Each step packs
   *  only the notes it sends, at most a burst for one delivery, by bytes, its passes first
   *  (/shared/org-mail.js packStep, D6; BUG-513: the build packed every waiting pass to send six
   *  notes); what the step did not carry waits in the same delivery: a join's stream moves on to the
   *  first object not sent (BUG-510), the entries and passes not sent stay with it. A delivery that
   *  cannot be built or sent waits in the queue WITH its passes, and no frame past FRAME_MAX is ever
   *  sent (BUG-491). */
  async function pump() {
    if (mail.pumping || !mail.session || !mail.bound || mail.ref || !kept) return;
    doorTick();
    // No answer after two minutes: back in the queue.
    const late = [...mail.sent].filter(([, x]) => Date.now() - x.at >= ANSWER_WAIT_MS);
    for (const [r] of late) mail.sent.delete(r);
    queue(late.map(([, x]) => x.it));
    if (!kept.outbox.length) return;
    mail.pumping = true;
    try {
      const { org, om, blake3 } = await deps();
      const m = await me();
      const keys = await dmKeys();
      if (!m || !keys) return;
      const want = [];
      let burst = BURST - 1;
      for (let i = 0; i < kept.outbox.length;) {
        const it = kept.outbox[i];
        const sealTo = it.to === m.hex ? keys.kyberPublicB64 : (window.HosKeyCard ? window.HosKeyCard.sealingKey(kept.pins, it.to) : null);
        if (!sealTo) { if (!mail.asked.has(it.to) && !want.includes(it.to)) want.push(it.to); i++; continue; }
        const log = kept.logs[it.org] || [];
        const stream = Number.isInteger(it.from);
        // A join's stream: the log from its position on, as this browser stores it (org.merge only
        // appends); else the entries it names.
        const subs = stream ? log.slice(it.from) : log.filter((s) => it.ids.includes(org.objectIdOf(s, blake3)));
        if (it.to !== m.hex && waitsForReserve(m, subs, it)) { i++; continue; }
        const passes = await passesFor(m, it);
        const rsvp = await rsvpFor(m, it, passes);
        const said = Array.isArray(it.say) ? it.say : [];
        if (!subs.length && !passes.length && !rsvp.length && !said.length) { kept.outbox.splice(i, 1); continue; } // sent, or forgotten here since it was queued (its passes still go)
        const step = om.packStep(it.org, subs, passes, rsvp, said, BURST);
        // Built whole before anything goes: a note that does not seal leaves the delivery waiting,
        // passes and all.
        const puts = [];
        for (const n of step.notes) {
          const put = await sealedPut(m, it.to, sealTo, n.text);
          if (!put) break;
          doorFields(m, it, put, n.carries);
          if (it.to !== m.hex) put.ref = newRef();
          puts.push([put, n]);
        }
        if (puts.length < step.notes.length) { kept.outbox[i] = { ...it, passes, rsvp }; i++; continue; }
        // What the step did not carry waits in this delivery, where it was.
        const restIds = stream ? [] : subs.slice(step.objects).map((s) => org.objectIdOf(s, blake3));
        const rest = { ...it, ids: restIds, passes: passes.slice(step.passes), rsvp: rsvp.slice(step.rsvp), say: said.slice(step.say) };
        if (stream) rest.from = it.from + step.objects;
        const more = step.objects < subs.length || step.passes < passes.length || step.rsvp < rsvp.length || step.say < said.length;
        // A join's stream that goes on takes its next turn after the deliveries waiting behind it,
        // so a long join never holds my own changes back (X3: the queues take turns).
        if (more && stream) { kept.outbox.splice(i, 1); kept.outbox.push(rest); } else if (more) kept.outbox[i] = rest; else kept.outbox.splice(i, 1);
        for (const [put, n] of puts) {
          const text = JSON.stringify(put);
          // The note as sent: exactly its own entries and passes, so a refusal or a resend touches
          // only them.
          const sentIt = { org: it.org, to: it.to, ids: n.objects[1] > n.objects[0] ? subs.slice(n.objects[0], n.objects[1]).map((s) => org.objectIdOf(s, blake3)) : [], passes: n.passes, rsvp: n.rsvp, say: n.say };
          // The packer keeps every note far below this; a frame above it would make the relay end
          // the connection, so it is never sent.
          if (text.length > om.FRAME_MAX) { console.error('[orgs] a note of ' + text.length + ' bytes was not sent: over the ' + om.FRAME_MAX + '-byte frame limit'); continue; }
          if (put.ref) mail.sent.set(put.ref, { it: sentIt, at: Date.now() });
          if (!mail.session.send(put)) { unanswered(); queue([sentIt]); return; }
          // Counted here until the relay's own count for the key comes back with the answer (BUG-504).
          if (put.org_pass && door.today != null) { if (door.spent[0] !== door.today) door.spent = [door.today, 0]; door.spent[1] += text.length; }
          if (burst > 0) burst--; else await pause(1100);
        }
      }
      for (const k of want) mail.asked.add(k);
      for (let i = 0; i < want.length; i += 16) mail.session.send({ type: 'key_card_request', keys: want.slice(i, i + 16) });
    } finally {
      await saveBody();
      mail.pumping = false;
    }
  }

  // ── The organisation door (rung 0, docs/reference/research/2026-12-08-org-round8/design.md D1 to
  // D5; the rules are /shared/org-door.js, the twin of the desktop's src/gui/org_door.rs, and this
  // part the twin of src/engine/org_door.rs). Each member's notes come into my mailbox through the
  // pass this browser gave them; my rows at the relay (switches, removal rows) are read on
  // connecting, at least daily and after a change, and every mint, renewal and row follows a read. ──
  async function doorKeys() {
    if (door.keys) return door.keys;
    const seed = typeof window.getPqRecoverySeed === 'function' ? await window.getPqRecoverySeed() : null;
    if (!seed) return null;
    const { door: dr, noble } = await deps();
    door.keys = dr.passKeys(seed, noble.blake3); // the seed itself is not kept
    return door.keys;
  }

  /** Read my rows when due (once per connection, daily, or asked for); a read leads to `onRows`. */
  function doorTick() {
    if (!door.rec || !Object.keys(kept.logs).length) return;
    if (mods.door.readDue(door, Date.now())) { mail.session.send({ type: 'cert_list' }); door.askedAt = Date.now(); door.ask = false; }
  }

  /** `cert_rows`: reconcile, then withdraw and restore rows, mint, renew and send passes again. */
  async function onRows(msg) {
    if (!Number.isInteger(msg.today)) return;
    door.today = msg.today;
    const m = await me();
    const keys = await doorKeys();
    if (!m || !keys || !door.rec) return;
    const { org, door: dr, blake3, pqVerify, noble } = await deps();
    const rows = (Array.isArray(msg.rows) ? msg.rows : []).filter((r) => r && typeof r.serial === 'string' && typeof r.org === 'string' && Number.isInteger(r.org_until));
    door.removalRows = new Set(rows.filter((r) => r.org === 'removal').map((r) => r.serial));
    door.full = rows.length >= dr.ROWS_MAX && rows.every((r) => r.org === 'switch');
    const orgs = [];
    for (const id of Object.keys(kept.logs)) {
      const st = (await org.fold(id, kept.logs[id], Date.now(), { blake3, pqVerify })).state;
      if (st) orgs.push([id, st]);
    }
    // Entry ids in the order this browser stored them, for each organisation where a removal row may
    // be written at this read: the newest keeping entry is named by that order (D5).
    const stored = new Map();
    const wanted = new Set([...door.rec.lost].map((k) => k.slice(0, k.indexOf('|'))));
    for (const mk of door.rec.marks.values()) if (mk.pending) wanted.add(mk.org);
    for (const id of wanted) if (kept.logs[id]) stored.set(id, kept.logs[id].map((s) => org.objectIdOf(s, blake3)));
    const plan = dr.reconcile(door.rec, keys, m.hex, orgs, rows, door.today, noble.blake3, stored);
    for (const f of dr.planFrames(plan)) mail.session.send(f);
    door.blocked = plan.blocked;
    for (const [o, w, days] of plan.mint) dr.owe(door.rec, o, w, days);
    for (const [o, w] of plan.resend) {
      const g = door.rec.given.get(dr.pairKey(o, w));
      if (g) { g.sentDay = door.today; g.sends = (g.sends || 0) + 1; queue([route(m, orgs, o, w, { pass: g.pass })]); }
    }
    await queueOwed(m, orgs);
    await saveDoor();
    await saveBody();
    pump();
  }

  /** "Send my pass again" (D4, v16, the restored install; BUG-508): the pass I gave `w` for `orgId`,
   *  renewed first when under half its days remain (or minted when none was given), goes in its own
   *  note at once, so a member whose copy was lost can send to me without waiting for my next renewal
   *  (up to about 90 days, LV14). The desktop's engine::org_door::send_pass_again. */
  async function sendPassAgain(orgId, w) {
    const m = await me();
    if (!m || !door.rec || door.today == null) return;
    const dr = mods.door;
    const st = await stateOf(kept.logs, orgId);
    const again = dr.passAgain(door.rec, orgId, w, door.today);
    const p = again.mint ? await mint(m, orgId, w) : again.pass;
    if (p) queue([route(m, st ? [[orgId, st]] : [], orgId, w, { pass: p })]);
    door.ask = true;
    saveDoor();
    await saveNow(); // the person's own act is written at once
    pump();
  }

  /** Where a pass of mine for `w` goes: straight to them when I hold their pass (or am no member
   *  yet), else through a forwarder: the inviter until a member who holds my pass has answered me,
   *  then those members in turn, one more each time the pass goes again (BUG-502). */
  function route(m, orgs, o, w, p) {
    const dr = mods.door;
    const direct = { org: o, to: w, ids: [], passes: [p] };
    const st = (orgs.find((x) => x[0] === o) || [])[1];
    if (!st || dr.heldFor(door.rec, o, w, door.today) || !dr.isMember(st, m.pub)) return direct;
    const g = door.rec.given.get(dr.pairKey(o, w));
    const f = dr.forwarder(door.rec, o, st, m.pub, door.today, g ? g.sends || 0 : 0);
    return f && f !== w ? { org: o, to: f, ids: [], passes: [{ pass: p.pass, to: w }] } : direct;
  }

  /** A delivery for every pass owed that no waiting delivery to its recipient will carry. */
  async function queueOwed(m, orgs) {
    const dr = mods.door;
    for (const k of [...door.rec.owed.keys()]) {
      const cut = k.indexOf('|');
      const o = k.slice(0, cut);
      const w = k.slice(cut + 1);
      if (kept.outbox.some((x) => x.org === o && x.to === w)) continue;
      const st = (orgs.find((x) => x[0] === o) || [])[1];
      if (dr.heldFor(door.rec, o, w, door.today) || !st || !dr.isMember(st, m.pub)) { queue([{ org: o, to: w, ids: [] }]); continue; }
      const p = await mint(m, o, w);
      if (p) queue([route(m, orgs, o, w, { pass: p })]);
    }
  }

  /** Mint the pass owed to `w` for `o` from the relay's day (never under a serial with a row standing). */
  async function mint(m, o, w) {
    const dr = mods.door;
    const k = dr.pairKey(o, w);
    const days = door.rec.owed.get(k);
    const keys = await doorKeys();
    const aud = typeof window.pqAudience === 'function' ? window.pqAudience() : null;
    if (!days || door.today == null || !keys || !aud) return null;
    const serial = dr.serialOf(keys, o, w, mods.noble.blake3);
    door.rec.owed.delete(k);
    if (door.blocked.has(serial) || dr.isOff(door.rec, o, w)) return null;
    const until = door.today + days;
    const pass = await dr.buildPass((b) => window.pqSignMessage(m.id.dilithiumSecret, b), { aud, me: m.hex, grantee: w, serial, until, today: door.today });
    if (pass) door.rec.given.set(k, { serial, until, pass, sentDay: door.today, used: false, sends: 0 });
    return pass;
  }

  /** The passes one delivery carries: those queued with it, the one owed to its recipient, and
   *  those a newcomer asked me to forward to them. */
  async function passesFor(m, it) {
    const out = Array.isArray(it.passes) ? it.passes.slice() : [];
    if (it.to === m.hex || !door.rec) return out;
    const p = await mint(m, it.org, it.to);
    if (p) out.push({ pass: p });
    const k = mods.door.pairKey(it.org, it.to);
    const fw = door.rec.forward.get(k);
    if (fw) { door.rec.forward.delete(k); out.push(...fw); }
    if (p || fw) await saveDoor();
    return out;
  }

  /** The answers one delivery carries: those queued with it, and when it carries my own pass to
   *  another person (a newcomer's first, a renewal, an answer to their pass), my answers to the
   *  organisation's events not over yet, so a newcomer learns them with no extra note (rung 3e,
   *  /shared/org-answers.js coming). */
  async function rsvpFor(m, it, passes) {
    const queued = Array.isArray(it.rsvp) ? it.rsvp : [];
    if (it.to === m.hex || !passes.some((p) => !p.from && !p.to)) return queued;
    const book = kept.answers[it.org];
    const st = book ? await stateOf(kept.logs, it.org) : null;
    return st ? mods.ans.merged(mods.ans.coming(st, book, m.did, Date.now()), queued) : queued;
  }

  /** A put's door fields: the recipient's pass for me, whether the note carries passes, and the
   *  self-copy's mark. */
  function doorFields(m, it, put, carries) {
    if (it.to === m.hex) { put.door = 'org'; return; }
    const h = door.today != null && door.rec ? mods.door.heldFor(door.rec, it.org, it.to, door.today) : null;
    if (h) { put.org_pass = h.pass; if (carries) put.carries_pass = true; }
  }

  /** With under 64 MiB of the day's door budget left, only my own changes go (D4, *A reserve*); a
   *  delivery of light items alone (answers, chat lines) waits too (rungs 3e and 3g; organisations.md
   *  section 8c.3). */
  function waitsForReserve(m, subs, it) {
    if (door.today == null || !mods.door.inReserve(door, door.today)) return false;
    if (door.budgetOut === door.today) return true;
    if (!Number.isInteger(it.from) && !it.ids.length && ((it.rsvp || []).length || (it.say || []).length)) return true;
    return !subs.every((s) => s.author_public_key_b64 === b64(m.pub));
  }

  /** The passes a taken note carried: mine checked and kept; one for another member forwarded when
   *  both are members here; a newcomer's pass for me answered with mine. */
  async function takePasses(m, orgId, fromHex, passes) {
    if (!passes.length || door.today == null || !door.rec) return;
    const { org, door: dr, blake3, pqVerify } = await deps();
    const st = (await org.fold(orgId, kept.logs[orgId] || [], Date.now(), { blake3, pqVerify })).state;
    const member = (k) => !!(st && /^[0-9a-f]+$/.test(k) && org.memberOf(st, hexToBytes(k)));
    for (const p of passes) {
      const issuer = p.from || fromHex;
      const grantee = p.to || m.hex;
      if (grantee === m.hex) {
        const held = await dr.keepHeld(door.rec, orgId, issuer, m.hex, p.pass, door.today, pqVerify);
        const g = door.rec.given.get(dr.pairKey(orgId, issuer));
        // A member's pass for me: answered with mine, straight to them now that I hold theirs (D4); a
        // pass of mine they never used goes again the same way, so a join never waits on a forwarder
        // who went offline (BUG-502).
        if (held && member(issuer) && !g) { dr.owe(door.rec, orgId, issuer, dr.DAYS); door.ask = true; }
        else if (held && member(issuer) && !g.used && g.until >= door.today) { g.sentDay = door.today; g.sends = (g.sends || 0) + 1; queue([{ org: orgId, to: issuer, ids: [], passes: [{ pass: g.pass }] }]); }
      } else if (member(grantee) && member(issuer) && issuer !== m.hex) {
        const k = dr.pairKey(orgId, grantee);
        door.rec.forward.set(k, [...(door.rec.forward.get(k) || []), { pass: p.pass, from: issuer }]);
        queue([{ org: orgId, to: grantee, ids: [] }]);
      }
    }
    await saveDoor();
  }

  /** After a merge: each key that turned lost waits for its removal row; new members get my pass. */
  function afterChange(m, orgId, before, after) {
    const dr = mods.door;
    const lost = dr.turnedLost(before, after, m.pub);
    for (const k of lost) door.rec.lost.add(dr.pairKey(orgId, mods.org.hex(k)));
    if (lost.length || [...after.members.keys()].some((d) => !before.members.has(d))) door.ask = true;
  }

  /** The passes a change of mine owes (D4): an invitation the invitee a 30-day pass; an acceptance
   *  the inviter a full pass when the accept card's box (`box`) is ticked, else the door turned off. */
  async function doorOwed(orgId, st, act, box) {
    const dr = mods.door;
    if (!door.rec) return;
    if (act.act === 'invite') dr.owe(door.rec, orgId, mods.org.hex(act.who), dr.INVITE_DAYS);
    if (act.act === 'accept') {
      const inv = st.invites.get(act.invite);
      if (inv && box) dr.owe(door.rec, orgId, mods.org.hex(inv.by), dr.DAYS);
      else if (inv) await setSwitch(orgId, dr.ALL, true);
    }
    // A member I removed waits for its removal row (D5, *Removal rows follow membership*).
    if (act.act === 'remove' && dr.isLost(st, act.who)) door.rec.lost.add(dr.pairKey(orgId, mods.org.hex(act.who)));
    door.ask = true;
    await saveDoor();
  }

  /** Turn the door off or on for `who` (a member's key hex, or ALL for the whole organisation: a row of
   *  its own and each member's row marked as from it, deleted when it is back on unless that member
   *  was off by name, BUG-497, BUG-505): the record at once (/shared/org-door.js setSwitch), the relay
   *  now when connected, else at the next read. */
  async function setSwitch(orgId, who, off) {
    const m = await me();
    const keys = await doorKeys();
    if (!m || !keys || !door.rec) return;
    const { org, door: dr, blake3, pqVerify, noble } = await deps();
    const st = (await org.fold(orgId, kept.logs[orgId] || [], Date.now(), { blake3, pqVerify })).state;
    // The whole organisation's switch writes each member's own row too, marked as from it (BUG-505).
    const members = st ? [...st.members.values()].map((x) => org.hex(x.key)).filter((k) => k !== m.hex) : [];
    for (const [w, revoke] of dr.setSwitch(door.rec, orgId, who, off, members)) {
      // A key lost here keeps a removal row once its switch is back on (D5, *Kinds*).
      if (!revoke && st && w !== dr.ALL && dr.isLost(st, hexToBytes(w))) door.rec.lost.add(dr.pairKey(orgId, w));
      const serial = dr.serialOf(keys, orgId, w, noble.blake3);
      if (mail.session && mail.bound) mail.session.send(revoke ? { type: 'cert_revoke', serial, org: 'switch' } : { type: 'cert_restore', serial, org: 'switch' });
    }
    door.ask = true;
    saveDoor();
    await saveNow(); // the person's own act is written at once
  }

  // ── Answers (rung 3e, docs/design/organisations.md section 8c.2; the rules are
  // /shared/org-answers.js, the twin of crates/humanity-protocol/src/org_answers.rs) ──
  /** This tab's book of `orgId`'s answers, made when there is none. */
  function bookOf(orgId) { return (kept.answers[orgId] = kept.answers[orgId] || mods.ans.newBook()); }

  /** Answer occurrence `n` of `event` of `orgId` (`say` 'yes', 'maybe' or 'no'): kept as mine, dated
   *  now (or one past my last answer to it, so it always wins), and sent to every other member of my
   *  copy and my own mailbox, written at once. In a tab that does not keep the organisations, handed
   *  to the one that does. Returns the answer, or null. */
  async function answer(orgId, event, n, say) {
    const m = await me();
    if (!m) throw new Error('no identity in this browser');
    const { ans, org } = await deps();
    const keeping = await ensureWriter(m.did);
    const logs = keeping ? await load(m.did) : await readStored(m.did, orgId);
    const st = await stateOf(logs, orgId);
    if (!st || !org.memberOf(st, m.pub)) return null;
    const ev = st.events.get(event);
    if (!ev || ev.event.cancelled) return null; // an event called off takes no answers (as the desktop)
    const book = keeping ? bookOf(orgId) : await answerBook(orgId);
    const prev = ans.of(book, m.did, event, n);
    const r = ans.fromJson({ at: Math.max(Date.now(), prev ? prev.at + 1 : 0), event, n, say });
    if (!r) return null;
    const items = [...st.members.values()].map((x) => org.hex(x.key)).filter((k) => k !== m.hex).concat([m.hex]).map((to) => ({ org: orgId, to, ids: [], rsvp: [r] }));
    if (!keeping) { await handOver(m.did, orgId, [], items, false, true, [r]); return r; }
    ans.keep(book, m.did, r);
    answersDirty = true;
    queue(items);
    await saveNow(); // the person's own act is written at once
    pump();
    render();
    return r;
  }

  /** The answers to `orgId`'s events this browser keeps: this tab's book, else read from the store
   *  now (the keeping tab's last write). */
  async function answerBook(orgId) {
    const m = await me();
    if (!m) return null;
    const { ans } = await deps();
    if (await ensureWriter(m.did)) { await load(m.did); return kept.answers[orgId] || ans.newBook(); }
    const books = await answersStored(await storeDb(), m.did, await storeKey());
    return books[orgId] || ans.newBook();
  }

  // ── The chat (rung 3g, docs/design/organisations.md section 8c.1; the rules are /shared/org-chat.js,
  // the twin of crates/humanity-protocol/src/org_chat.rs) ──
  // True while a live note is taken (`takeLive`): only then may what it brings ring.
  let live = false;
  /** This tab's chat of `orgId`, made when there is none. */
  function chatOf(orgId) { return (kept.chats[orgId] = kept.chats[orgId] || mods.ch.newChat()); }
  /** Lines newly kept: each owed its record. */
  function keepLines(m, orgId, fresh) {
    for (const k of fresh) linesOwed.push([lineRecord(orgId, k), mods.ch.keptJson(orgId, k)]);
  }
  /** News for the page (`org_news`): an announcement posted or an event changed by someone else's
   *  newly applied entry; the last such entry's words, or the event's title. */
  function news(m, orgId, before, after) {
    const had = new Set(before.log.map((l) => l.entryId));
    let last = null;
    for (const l of after.log) {
      if (l.refused || had.has(l.entryId) || mods.org.hex(l.actor) === m.hex || !l.act) continue;
      const text = l.act.act === 'announce' && !l.act.withdrawn ? l.act.text : l.act.act === 'event' && l.act.event ? l.act.event.title : null;
      if (text) last = { from: mods.org.hex(l.actor), text };
    }
    if (last) emit({ type: 'news', orgId, from: last.from, text: last.text, live });
  }
  /** Say `text` in `orgId`'s chat (`re`: the id of the line it answers): kept as mine and sent to every
   *  other member of my copy and my own mailbox, written at once. In a tab that does not keep the
   *  organisations, handed to the one that does. Returns the line; throws an Error whose message is
   *  the i18n key of why not. */
  async function sayLine(orgId, text, re) {
    const m = await me();
    if (!m) throw new Error('chat.org_not_member');
    const { ch, org, blake3 } = await deps();
    const keeping = await ensureWriter(m.did);
    const logs = keeping ? await load(m.did) : await readStored(m.did, orgId);
    const st = await stateOf(logs, orgId);
    if (!st || !org.memberOf(st, m.pub)) throw new Error('chat.org_not_member');
    const why = ch.textProblem(text);
    if (why) throw new Error('chat.org_line_' + why);
    if (re != null && !/^[0-9a-f]{32}$/.test(re)) throw new Error('chat.org_line_re');
    const line = ch.newLine(text, Date.now(), re || null);
    const items = [...st.members.values()].map((x) => org.hex(x.key)).filter((k) => k !== m.hex).concat([m.hex]).map((to) => ({ org: orgId, to, ids: [], say: [line] }));
    if (!keeping) { await handOver(m.did, orgId, [], items, false, true, [], [ch.lineJson(line)]); return line; }
    keepLines(m, orgId, ch.take(chatOf(orgId), st, m.pub, m.pub, [line], Date.now(), blake3));
    queue(items);
    await saveNow(); // the person's own act is written at once
    pump();
    render();
    return line;
  }
  /** The lines of `orgId`'s chat this browser keeps, in order: this tab's, else read from the store. */
  async function chatLines(orgId) {
    const m = await me();
    if (!m) return [];
    await deps();
    if (await ensureWriter(m.did)) { await load(m.did); return (kept.chats[orgId] || mods.ch.newChat()).lines; }
    const chats = await chatsStored(await storeDb(), m.did, await storeKey(), 's:' + orgTag(orgId) + ':');
    return (chats[orgId] || mods.ch.newChat()).lines;
  }
  /** How many lines of others in `orgId`'s chat came after it was last read (this tab's copy). */
  function unread(orgId) {
    if (!kept || !kept.chats[orgId] || !mods) return 0;
    const me_ = keptFor;
    const seen = kept.seen[orgId] || 0;
    return kept.chats[orgId].lines.filter((k) => k.from !== me_ && k.got > seen).length;
  }
  /** `orgId`'s chat read now. */
  function markSeen(orgId) {
    if (!kept || !unread(orgId)) return;
    kept.seen[orgId] = Date.now();
    saveBody();
    render();
  }

  // ── Start ──
  let started = null;
  function start(opts) {
    if (started) return started;
    const o = opts || {};
    if (typeof o.importer === 'function') importer = o.importer;
    pageSession = o.session || null;
    // A page closed or hidden writes what waits (listened for here, never at load: nothing of the
    // page is touched until a page starts the engine).
    if (typeof window.addEventListener === 'function') window.addEventListener('pagehide', () => { if (saveTimer) saveNow(); });
    if (typeof document !== 'undefined' && document && typeof document.addEventListener === 'function') {
      document.addEventListener('visibilitychange', () => { if (document.visibilityState === 'hidden' && saveTimer) saveNow(); });
    }
    // Once a minute: the daily read of my rows on a connection held for days, and the handoffs of
    // another tab in a browser with no BroadcastChannel.
    setInterval(() => { pump(); inOrder(() => takeHandoffs()); }, 60 * 1000);
    started = (async () => {
      const m = await me();
      if (!m) return;
      listen(m.did);
      if (await ensureWriter(m.did)) { await load(m.did); await inOrder(() => takeHandoffs()); }
      await startMail();
    })();
    return started;
  }

  window.HosOrgEngine = {
    start, subscribe, me, deps, keepsHere: ensureWriter, moveHere, logs, stateOf, viewFor, sign, found, open, forget,
    sendPassAgain, setSwitch, pump, door, writer, hexToBytes, answer, answerBook, sayLine, chatLines, unread, markSeen,
    peek,
    /** How many of my lines of `orgId` wait to go (this tab's outbox; 0 in another tab). */
    linesWaiting: (orgId) => (kept ? Math.max(0, ...kept.outbox.filter((x) => x.org === orgId).map((x) => (x.say || []).length)) : 0),
    /** How many deliveries of `orgId` wait to go (this tab's outbox; 0 in another tab). */
    waiting: (orgId) => (kept ? kept.outbox.filter((x) => x.org === orgId).length : 0),
    /** The members of `orgId` whose notes were refused (their key hex). */
    unreachable: (orgId) => [...mail.unreachable].filter((k) => k.startsWith(orgId + '|')).map((k) => k.slice(orgId.length + 1)),
    /** Why the kept copy did not open, or null. */
    unreadable: () => unreadable,
    /** What the browser answered when asked to keep this site's storage (null until asked). */
    persist: () => persisted,
  };
})();
