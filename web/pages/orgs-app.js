// Organisations on the website (rung 1, 2026-11-14, docs/design/organisations.md): the mirror of
// the desktop page src/gui/pages/orgs.rs. The rules are web/shared/org-log.js (the twin of
// crates/humanity-protocol/src/org.rs); every change is signed with the person's own Dilithium3 key
// (window.pqSignMessage, as the Governance page signs votes). The logs are kept in this browser
// (IndexedDB `humanity_orgs`, /shared/org-store.js), never on a server. Rung 2 (2026-11-15): every
// change goes to each member as a sealed DM and my mailbox's organisation notes are taken in (the
// Delivery section below; the rules are web/shared/org-mail.js); copying text stays as the fallback.
// Rung 0, the organisation door (2026-12-09): members' notes come in through passes this page gives
// them (the Door section below; the rules are web/shared/org-door.js, the twin of the desktop's
// src/gui/org_door.rs).
(function () {
  'use strict';
  const DAY = 86400000;
  const $ = (id) => document.getElementById(id);
  const t = (k, v) => window.i18n.t(k, v);
  const tn = (k, n, v) => window.i18n.tn(k, n, v);

  let mods = null;
  async function deps() {
    if (mods) return mods;
    const [org, om, noble, door, ostore] = await Promise.all([import('/shared/org-log.js'), import('/shared/org-mail.js'), import('/shared/vendor/noble-pq.bundle.js'), import('/shared/org-door.js'), import('/shared/org-store.js')]);
    const blake3 = (d) => noble.blake3.create({ dkLen: 32 }).update(d).digest();
    const pqVerify = async (pub, msg, sig) => { try { return !!noble.ml_dsa65.verify(sig, msg, pub); } catch (_e) { return false; } };
    mods = { org, om, blake3, pqVerify, noble, door, ostore };
    return mods;
  }

  function hexToBytes(hex) {
    const a = new Uint8Array(hex.length / 2);
    for (let i = 0; i < a.length; i++) a[i] = parseInt(hex.substr(i * 2, 2), 16);
    return a;
  }

  let meP = null;
  async function me() {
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

  // ── The logs kept in this browser, encrypted: AES-256-GCM under window.getPqOrgsKey (HKDF of
  // the seed, info hum/orgs-web/v1), in IndexedDB (/shared/org-store.js: database humanity_orgs,
  // store parts, each {v: 1, iv, ct} with the bytes as Uint8Array). `<did>:body` holds the small
  // changing state (the outbox, the pinned key cards, the read positions); `<did>:o:<org tag>:<n>` ONE
  // RECORD PER OBJECT, sealed and put once (2026-12-09, BUG-494: X5 and section 6 of the round-8
  // design, v16, "nothing ever rewrites the whole copy"); `<did>:door` the door's record.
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
  function unb64(s) { const b = atob(s); const u = new Uint8Array(b.length); for (let i = 0; i < b.length; i++) u[i] = b.charCodeAt(i); return u; }
  async function storeKey() { return typeof window.getPqOrgsKey === 'function' ? window.getPqOrgsKey() : null; }
  // What this page keeps, for the identity `keptFor`: {logs, outbox, pins: {pins, changes}, hw}.
  let kept = null;
  let keptFor = null;
  let db = null;
  // The object ids of each organisation's log the store holds, in order (the rest are put with the batch).
  let savedLen = new Map();
  let doorDirty = false;
  let saveTimer = null;
  let firstChange = 0;
  async function storeDb() { if (!db) db = await mods.ostore.openDb(window.indexedDB); return db; }
  // ONE WRITER (X5, v17; BUG-514): the tab holding the Web Locks lock `orgs:<identity>` keeps the
  // organisations (reads and writes the store, runs delivery); another tab of this browser shows that
  // they are open elsewhere, with a button that moves them here once that tab is closed. Two tabs
  // each writing their own copy lost each other's objects (records named by position) and outbox
  // items (the state record, last writer wins).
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
    writer.held = await mods.ostore.holdWriter(navigator, mods.ostore.writerLock(did), true);
    writer.ask = Promise.resolve(writer.held);
    writer.waiting = false;
    kept = null; // read the copy the other tab left
    await render();
    startMail();
  }
  async function load(did) {
    if (writer.held !== true) return {}; // another tab keeps them: nothing read or written here
    if (kept && keptFor === did) return kept.logs;
    kept = { logs: {}, outbox: [], pins: { pins: {}, changes: {} }, hw: {} };
    keptFor = did;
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
      // tab is the one writer (it holds the writer lock, `ensureWriter`). Records come in id order;
      // each log is put back in the order signed (then by id), the nearest to the order stored.
      const parts = { recs: await mods.ostore.getRange(base, did, 'o:'), body: await mods.ostore.getPart(base, did, 'body') };
      const logs = {};
      const ids = {};
      for (const [part, rec] of parts.recs) {
        const o = (await mods.ostore.unseal(key, rec)) || {};
        if (typeof o.org !== 'string' || !o.sub) continue;
        (logs[o.org] = logs[o.org] || []).push([o.sub, mods.ostore.recordId(part)]);
      }
      for (const id of Object.keys(logs)) {
        logs[id].sort((a, b) => (a[0].created_at || 0) - (b[0].created_at || 0) || (a[1] < b[1] ? -1 : a[1] > b[1] ? 1 : 0));
        ids[id] = logs[id].map((x) => x[1]);
        logs[id] = logs[id].map((x) => x[0]);
        savedLen.set(id, ids[id]);
      }
      const v = parts.body ? (await mods.ostore.unseal(key, parts.body)) || {} : {};
      kept = { logs, outbox: v.outbox || [], pins: v.pins || { pins: {}, changes: {} }, hw: v.hw || {} };
    } catch (e) {
      unreadable = String((e && e.message) || e);
    }
    return kept.logs;
  }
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
   *  (and the records of organisations forgotten taken away), the body, the door's record. */
  function saveNow() {
    clearTimeout(saveTimer);
    saveTimer = null;
    if (!keptFor || !kept || writer.held !== true) return saving;
    const did = keptFor;
    saving = saving.then(async () => {
      try {
        const key = await storeKey();
        const puts = [];
        const gone = [];
        let saved = null;
        if (doorDirty && !door.noSave && door.rec) puts.push(['door', await mods.ostore.seal(key, mods.door.recordToJson(door.rec))]);
        doorDirty = false;
        if (unreadable) say(t('orgs.store.unreadable', { why: unreadable }));
        else {
          const plan = mods.ostore.recordsToSave(savedLen, kept.logs, orgTag, (s) => mods.org.objectIdOf(s, mods.blake3));
          for (const [part, value] of plan.puts) puts.push([part, await mods.ostore.seal(key, value)]);
          gone.push(...plan.gone);
          puts.push(['body', await mods.ostore.seal(key, { outbox: kept.outbox, pins: kept.pins, hw: kept.hw })]);
          saved = plan.saved;
        }
        if (puts.length || gone.length) await mods.ostore.putParts(await storeDb(), did, puts, gone);
        if (saved) savedLen = saved; // counted stored only once the transaction is done
        if (!unreadable) await askPersistOnce();
      } catch (e) { say(t('orgs.store.unreadable', { why: String((e && e.message) || e) })); }
    });
    return saving;
  }
  // A page closed or hidden writes what waits.
  window.addEventListener('pagehide', () => { if (saveTimer) saveNow(); });
  document.addEventListener('visibilitychange', () => { if (document.visibilityState === 'hidden' && saveTimer) saveNow(); });
  // The browser is asked once, when the page first saves, to keep this site's storage under
  // pressure; what it answered is logged and, when it refused, said on the page.
  let persistAsked = false;
  async function askPersistOnce() {
    if (persistAsked) return;
    persistAsked = true;
    ui.persist = await mods.ostore.askPersist(window.navigator);
    console.info('[orgs] navigator.storage.persist() answered:', ui.persist);
  }

  // ── Small DOM helpers: every control gets its words and its hint by key ──
  function el(tag, cls, text) {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.textContent = text;
    return e;
  }
  function btn(labelKey, hintKey, onClick, cls, labelText) {
    const b = el('button', cls || '', labelText != null ? labelText : t(labelKey));
    b.type = 'button';
    b.setAttribute('data-i18n-tip', hintKey);
    b.setAttribute('data-tip-desc', t(hintKey));
    b.addEventListener('click', onClick);
    return b;
  }
  function field(labelKey, hintKey, input) {
    const wrap = el('div');
    const id = 'og-f-' + labelKey.replace(/\W/g, '_');
    const l = el('label', '', t(labelKey));
    l.htmlFor = id;
    input.id = id;
    input.setAttribute('data-i18n-tip', hintKey);
    input.setAttribute('data-tip-desc', t(hintKey));
    wrap.append(l, input);
    return wrap;
  }
  function check(labelKey, hintKey, checked, onChange, labelText) {
    const wrap = el('label', 'row');
    const i = el('input');
    i.type = 'checkbox';
    i.checked = !!checked;
    i.setAttribute('data-i18n-tip', hintKey);
    i.setAttribute('data-tip-desc', t(hintKey));
    i.addEventListener('change', () => onChange(i.checked));
    wrap.append(i, el('span', '', labelText != null ? labelText : t(labelKey)));
    return wrap;
  }
  function textInput(value, max) {
    const i = el('input');
    i.type = 'text';
    i.value = value || '';
    if (max) i.maxLength = max;
    return i;
  }
  function say(text) { $('og-msg').textContent = text || ''; }
  function when(ms) { return new Date(ms).toISOString().slice(0, 16).replace('T', ' '); }
  function shortDid(did) { return (did || '').replace('did:hum:', '').slice(0, 10); }

  const ui = { view: 'list', selected: null, tab: 'members', out: null, outNote: null, pending: null, persist: null };
  // The organisation door's state for this page: the record (saved as its own part), my serial and
  // tag keys, the relay's day, when my rows were last read, and what the page says.
  const door = { rec: null, noSave: false, keys: null, today: null, askedAt: 0, ask: false, blocked: new Set(), removalRows: new Set(), budgetOut: null, spent: [0, 0], budget: null, full: false, box: true };
  function dayWord(day) { return new Date(day * DAY).toISOString().slice(0, 10); }

  function roleWord(st, id) {
    const { org } = mods;
    if (org.isBuiltIn(id)) return t('orgs.role.' + id);
    const r = org.roleOf(st, id);
    return r ? (r.name || r.id) : id;
  }
  function permWord(p) { return t('orgs.perm.' + p.replace(/\./g, '_')); }
  function shownWord(s) { return s.private ? t('orgs.private_person') : (s.name || shortDid(s.did)); }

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

  async function signAct(m, logs, orgId, act) {
    const { org, om, blake3 } = await deps();
    const before = await viewFor(logs, orgId, act);
    const built = await org.buildEntry(orgId, act, { authorPublicKey: m.pub, sign: m.sign, blake3, prev: before ? before.heads : [] });
    logs[orgId] = logs[orgId] || [];
    org.merge(orgId, logs[orgId], [built.submission], blake3);
    const st = await viewFor(logs, orgId, act);
    const line = st && st.log.find((l) => l.entryId === built.objectId);
    const refused = line ? line.refused : 'malformed';
    if (!refused) {
      const inv = act.act === 'invite' ? st.invites.get(built.objectId) : null;
      // This browser signed it (X3): a join through an invitation is streamed by the device that
      // signed it, kept until it can no longer be accepted; any other entry for a day.
      const now = Date.now();
      if (door.rec) { mods.door.noteSigned(door.rec, orgId, built.objectId, inv ? Math.max(inv.until, now + DAY) : now + DAY, now); saveDoor(); }
      queue(om.deliveries(st, m.pub, built.objectId, act, inv ? [orgId, ...inv.support, built.objectId] : null));
      await doorOwed(orgId, st, act);
    }
    save(m.did, logs);
    await saveNow(); // the person's own act is written at once
    pump();
    return { built, refused };
  }

  function refusedWords(r) { return t('orgs.not_applied', { why: t('orgs.refused.' + r) }); }

  // ── Delivery (rung 2, docs/design/organisations.md section 3; 2026-11-15) ──
  // Every change this browser signs goes to each member as a sealed DM, and my mailbox's
  // organisation notes are taken in. The rules are /shared/org-mail.js (the twin of the desktop's
  // src/gui/org_mail.rs). The page signs in on its own socket (/shared/relay-session.js), reads its
  // own mailbox, and seals to a member only with the Kyber768 key on their own key card, checked here
  // (/shared/key-card.js) and pinned in this page's encrypted store; a key a server merely says is
  // never sealed to. What waits to go is kept in the same store, so a closed tab loses nothing.
  const mail = { session: null, bound: false, ref: null, after: 0, unreachable: new Set(), parked: [], sent: new Map(), asked: new Set(), pumping: false };
  let chain = Promise.resolve();
  function inOrder(fn) { chain = chain.then(fn).catch((e) => console.warn('[orgs] delivery:', e && e.message)); return chain; }
  const pause = (ms) => new Promise((r) => setTimeout(r, ms));
  async function dmKeys() { return typeof window.getPqDmKeys === 'function' ? window.getPqDmKeys() : null; }
  function newRef() { return 'orgs-' + [...crypto.getRandomValues(new Uint8Array(12))].map((b) => b.toString(16).padStart(2, '0')).join(''); }

  /** Keep deliveries to send. One that waits already for the same recipient, organisation and
   *  entries takes the new one's passes instead of being repeated: passes routed to a forwarder ride
   *  on its waiting delivery, never dropped (BUG-493; the desktop's OrgStore::queue). */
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
    }
  }
  /** Every note on its way goes back in the queue, passes and all (the connection ended, or the
   *  relay skipped answers): the desktop's engine/org_mail.rs `unanswered`. */
  function unanswered() {
    queue([...mail.sent.values()].map((x) => x.it));
    mail.sent.clear();
  }

  async function startMail() {
    if (mail.session || typeof window.createRelaySession !== 'function' || typeof window.pqDmSeal !== 'function') return;
    const m = await me();
    if (!m || !(await ensureWriter(m.did))) return; // only the tab that keeps the organisations delivers
    mail.session = window.createRelaySession({
      getIdentity: async () => m.id,
      signBytes: (secret, bytes) => window.pqSignMessage(secret, bytes),
      WebSocket: window.WebSocket, location: window.location, storage: window.localStorage,
    });
    mail.session.subscribe((ev, st) => {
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
    });
    mail.session.start();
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
    const took = await (msg.door === 'org' ? takeDoor(msg) : takeEnvelope(msg.content));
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

  /** One envelope from my mailbox opened: an organisation note to me, its inner signature checked by its sender's key. */
  async function openNote(content) {
    const keys = await dmKeys();
    const m = await me();
    if (!keys || !m) return null;
    let inner;
    try {
      const env = JSON.parse(content);
      if (!env || env.v !== 2 || !env.ek_ct_b64) return null;
      const json = await window.pqDmOpen(keys.kyberSecret, env.ek_ct_b64, env.nonce_b64, env.ct_b64);
      inner = json ? JSON.parse(json) : null;
    } catch (_e) { return null; }
    if (!inner || inner.v !== 2 || !mods.om.isNote(inner.text) || inner.to !== m.hex || typeof inner.sig !== 'string') return null;
    const words = new TextEncoder().encode(`hum/dm/v2\n${inner.from}\n${inner.to}\n${Number(inner.ts) || 0}\n${inner.text}`);
    if (!(await window.pqVerifyMessage(hexToBytes(inner.from), words, unb64(inner.sig)))) return null;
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
    await take(o.m, o.note.org, hexToBytes(o.inner.from), o.note.objects, mods.door.passesOf(o.inner.text));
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
      await take(o.m, o.note.org, hexToBytes(o.inner.from), o.note.objects, dr.passesOf(o.inner.text));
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

  /** Judge and take one note's objects; the inviter forwards an acceptance of its own invitation. */
  async function take(m, orgId, from, objects, passes) {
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
    if (!added) return;
    const after = (await org.fold(orgId, logs[orgId], now, d)).state;
    if (before && after) {
      afterChange(m, orgId, before, after);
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
      if (inv) { ui.pending = { orgId, inviteId: inv.id }; say(t('orgs.mail.invited', { org: lenient.name })); }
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
        if (it.to !== m.hex && waitsForReserve(m, subs)) { i++; continue; }
        const passes = await passesFor(m, it);
        if (!subs.length && !passes.length) { kept.outbox.splice(i, 1); continue; } // sent, or forgotten here since it was queued (its passes still go)
        const step = om.packStep(it.org, subs, passes, BURST);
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
        if (puts.length < step.notes.length) { kept.outbox[i] = { ...it, passes }; i++; continue; }
        // What the step did not carry waits in this delivery, where it was.
        const restIds = stream ? [] : subs.slice(step.objects).map((s) => org.objectIdOf(s, blake3));
        const rest = { ...it, ids: restIds, passes: passes.slice(step.passes) };
        if (stream) rest.from = it.from + step.objects;
        const more = step.objects < subs.length || step.passes < passes.length;
        // A join's stream that goes on takes its next turn after the deliveries waiting behind it,
        // so a long join never holds my own changes back (X3: the queues take turns).
        if (more && stream) { kept.outbox.splice(i, 1); kept.outbox.push(rest); } else if (more) kept.outbox[i] = rest; else kept.outbox.splice(i, 1);
        for (const [put, n] of puts) {
          const text = JSON.stringify(put);
          // The note as sent: exactly its own entries and passes, so a refusal or a resend touches
          // only them.
          const sentIt = { org: it.org, to: it.to, ids: n.objects[1] > n.objects[0] ? subs.slice(n.objects[0], n.objects[1]).map((s) => org.objectIdOf(s, blake3)) : [], passes: n.passes };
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
  // pass this page gave them; my rows at the relay (switches, removal rows) are read on connecting,
  // at least daily and after a change, and every mint, renewal and row follows a read. ──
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

  /** A put's door fields: the recipient's pass for me, whether the note carries passes, and the
   *  self-copy's mark. */
  function doorFields(m, it, put, carries) {
    if (it.to === m.hex) { put.door = 'org'; return; }
    const h = door.today != null && door.rec ? mods.door.heldFor(door.rec, it.org, it.to, door.today) : null;
    if (h) { put.org_pass = h.pass; if (carries) put.carries_pass = true; }
  }

  /** With under 64 MiB of the day's door budget left, only my own changes go (D4, *A reserve*). */
  function waitsForReserve(m, subs) {
    if (door.today == null || !mods.door.inReserve(door, door.today)) return false;
    if (door.budgetOut === door.today) return true;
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
   *  the inviter a full pass when the accept card's box is ticked, else the door turned off. */
  async function doorOwed(orgId, st, act) {
    const dr = mods.door;
    if (!door.rec) return;
    if (act.act === 'invite') dr.owe(door.rec, orgId, mods.org.hex(act.who), dr.INVITE_DAYS);
    if (act.act === 'accept') {
      const inv = st.invites.get(act.invite);
      if (inv && door.box) dr.owe(door.rec, orgId, mods.org.hex(inv.by), dr.DAYS);
      else if (inv) await setSwitch(orgId, dr.ALL, true);
      door.box = true;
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

  /** "Updates from members" (D5): the whole organisation's switch, each member's, and the former
   *  members whose pass from me still holds with no removal row standing (the desktop's draw_door). */
  function doorSection(body, st, m) {
    if (!door.rec) return;
    const { org, door: dr } = mods;
    const orgId = st.orgId;
    const nameOf = (key) => { const x = org.memberOf(st, key); return (x && x.name) || shortDid(st.did(key)); };
    const card = el('div', 'card');
    card.append(el('div', 'name', t('orgs.door.title')), el('p', 'muted small', t('orgs.door.intro')));
    const whole = !door.rec.off.has(dr.pairKey(orgId, dr.ALL));
    card.append(check('orgs.door.whole', 'orgs.door.whole_hint', whole, async (on) => { await setSwitch(orgId, dr.ALL, !on); pump(); render(); }));
    if (whole) {
      for (const x of st.members.values()) {
        const w = org.hex(x.key);
        if (w === m.hex) continue;
        card.append(check(null, 'orgs.door.member_hint', !door.rec.off.has(dr.pairKey(orgId, w)), async (on) => { await setSwitch(orgId, w, !on); pump(); render(); }, nameOf(x.key)));
      }
    }
    const former = door.today == null ? [] : [...door.rec.given].filter(([k, g]) => {
      const cut = k.indexOf('|');
      const o = k.slice(0, cut);
      const w = k.slice(cut + 1);
      return o === orgId && g.until >= door.today && !dr.isOff(door.rec, o, w) && !door.removalRows.has(g.serial) && dr.isLost(st, hexToBytes(w));
    }).map(([k, g]) => [k.slice(k.indexOf('|') + 1), g.until]);
    if (former.length) {
      card.append(el('p', '', t('orgs.door.former_title', { when: dayWord(Math.max(...former.map((f) => f[1]))) })), el('p', 'muted small', t('orgs.door.former_intro')));
      for (const [w, until] of former) {
        const row = el('div', 'row');
        row.append(el('span', '', nameOf(hexToBytes(w)) + ' (' + dayWord(until) + ')'), btn('orgs.door.former_off', 'orgs.door.former_off_hint', async () => { await setSwitch(orgId, w, true); pump(); render(); }));
        card.append(row);
      }
    }
    if (door.full) card.append(el('p', 'muted small', t('orgs.door.full')));
    if (door.today != null && door.budgetOut === door.today) card.append(el('p', 'muted small', t('orgs.door.budget')));
    body.append(card);
  }

  /** How delivery stands for one organisation, in words (the desktop's draw_delivery). */
  function deliveryLines(view, st) {
    view.append(el('p', 'muted small', t('orgs.mail.how')));
    const waiting = kept.outbox.filter((x) => x.org === st.orgId).length;
    if (waiting) view.append(el('p', 'small', tn('orgs.mail.waiting', waiting)));
    const names = [...mail.unreachable].filter((k) => k.startsWith(st.orgId + '|')).map((k) => {
      const key = hexToBytes(k.slice(st.orgId.length + 1));
      const mem = mods.org.memberOf(st, key);
      return (mem && mem.name) || shortDid(st.did(key));
    });
    if (names.length) view.append(el('p', 'small warn', t('orgs.mail.unreachable', { names: names.join(', ') })));
    if (st.held) view.append(el('p', 'muted small', tn('orgs.held', st.held)));
  }

  /** Handing the organisation on (the desktop's draw_handover). */
  function handover(view, st, m, act) {
    const { org } = mods;
    const now = Date.now();
    const open = org.openTransfer(st, now);
    const nameOf = (key) => { const mem = org.memberOf(st, key); return (mem && mem.name) || shortDid(st.did(key)); };
    if (open && org.hex(open.who) === m.hex) {
      const c = el('div', 'card');
      c.append(el('p', '', t('orgs.handover.offered_you', { who: nameOf(open.by), when: when(open.until) })));
      c.append(btn('orgs.handover.take', 'orgs.handover.take_hint', async () => { await act({ act: 'accept_transfer', transfer: open.id }); render(); }, 'primary'));
      view.append(c);
      return;
    }
    const mine = org.memberOf(st, m.pub);
    if (!mine || mine.role !== org.OWNER) return;
    view.append(el('h2', '', t('orgs.handover.title')), el('p', 'muted', t('orgs.handover.intro')));
    if (open) {
      view.append(el('p', 'muted', t('orgs.handover.offered', { who: nameOf(open.who), when: when(open.until) })));
      view.append(btn('orgs.handover.withdraw', 'orgs.handover.withdraw_hint', async () => { await act({ act: 'withdraw', invite: open.id }); render(); }));
      return;
    }
    const pick = el('select');
    pick.append(new Option(t('orgs.handover.pick'), ''));
    for (const x of st.members.values()) if (org.hex(x.key) !== m.hex) pick.append(new Option(nameOf(x.key), org.hex(x.key)));
    view.append(field('orgs.handover.member', 'orgs.handover.member_hint', pick));
    view.append(btn('orgs.handover.offer', 'orgs.handover.offer_hint', async () => {
      if (!pick.value) return;
      await act({ act: 'transfer', who: hexToBytes(pick.value), until: now + 7 * DAY });
      render();
    }, 'primary'));
  }

  // ── Views ──
  async function render() {
    const view = $('og-view');
    view.textContent = '';
    const m = await me();
    if (!m) { view.append(el('p', 'muted', t('orgs.web_identity'))); return; }
    await deps();
    if (!(await ensureWriter(m.did))) {
      const c = el('div', 'card');
      c.append(el('p', '', t('orgs.store.other_tab')));
      if (writer.waiting) c.append(el('p', 'muted small', t('orgs.store.waiting')));
      else c.append(btn('orgs.store.move_here', 'orgs.store.move_here_hint', () => moveHere(m.did), 'primary'));
      view.append(c);
      return;
    }
    const logs = await load(m.did);
    if (unreadable) view.append(el('p', 'muted', t('orgs.store.unreadable', { why: unreadable })));
    if (ui.persist === 'denied') view.append(el('p', 'muted small', t('orgs.store.persist_denied')));
    if (ui.view === 'found') return renderFound(view, m, logs);
    if (ui.view === 'open') return renderOpen(view, m, logs);
    if (ui.view === 'org' && ui.selected) return renderOrg(view, m, logs);
    if (ui.pending) await renderPending(view, m, logs);
    outCard(view);
    const ids = Object.keys(logs);
    if (!ids.length) { view.append(el('p', 'muted', t('orgs.none_yet'))); return; }
    for (const id of ids) {
      const st = await stateOf(logs, id);
      if (!st) continue;
      const mine = mods.org.memberOf(st, m.pub);
      const role = mine ? t('orgs.my_role', { role: roleWord(st, mine.role) }) : t('orgs.not_member');
      const b = btn(null, 'orgs.list_hint', () => { ui.view = 'org'; ui.selected = id; ui.tab = 'members'; ui.out = null; render(); }, '', st.name + '  (' + tn('orgs.members_count', st.members.size) + ', ' + role + ')');
      const row = el('div', 'row');
      row.append(b);
      view.append(row);
    }
  }

  function backButton() {
    return btn('orgs.back', 'orgs.back_hint', () => { ui.view = 'list'; ui.out = null; ui.pending = null; render(); });
  }

  function outCard(view) {
    if (!ui.out) return;
    const c = el('div', 'card');
    if (ui.outNote) c.append(el('p', '', t(ui.outNote)));
    c.append(btn('orgs.copy', 'orgs.copy_hint', async () => {
      try { await navigator.clipboard.writeText(ui.out); say(t('orgs.copied')); } catch (_e) { say(t('orgs.copy_hint')); }
    }, 'primary'));
    view.append(c);
  }

  function directoryRadios(current, onPick) {
    const wrap = el('div', 'card');
    wrap.append(el('div', 'name', t('orgs.directory')));
    for (const d of ['members', 'organisers', 'public']) {
      const b = btn('orgs.dir.' + d, 'orgs.dir.' + d + '_hint', () => { onPick(d); [...wrap.querySelectorAll('button')].forEach((x) => x.classList.toggle('active', x === b)); }, d === current ? 'active' : '');
      wrap.append(b);
    }
    return wrap;
  }

  function renderFound(view, m, logs) {
    view.append(backButton(), el('h2', '', t('orgs.found_title')));
    const name = textInput('', 80);
    name.placeholder = t('orgs.name_placeholder');
    const about = el('textarea');
    about.maxLength = 500;
    let directory = 'members';
    view.append(field('orgs.name', 'orgs.name_hint', name), field('orgs.about', 'orgs.about_hint', about), directoryRadios(directory, (d) => { directory = d; }));
    view.append(btn('orgs.found_submit', 'orgs.found_submit_hint', async () => {
      if (!name.value.trim()) return;
      try {
        const { org, blake3 } = await deps();
        const book = org.roleBookFrom(await (await fetch('/data/orgs/roles.json')).json());
        const built = await org.buildFounding({ name: name.value.trim(), about: about.value.trim(), directory, roles: book.roles }, { authorPublicKey: m.pub, sign: m.sign, blake3 });
        logs[built.objectId] = [built.submission];
        queue([{ org: built.objectId, to: m.hex, ids: [built.objectId] }]); // my other devices
        save(m.did, logs);
        await saveNow();
        pump();
        ui.view = 'org'; ui.selected = built.objectId; ui.tab = 'members';
        say(t('orgs.signed'));
        render();
      } catch (e) { say(t('orgs.sign_failed', { why: String(e && e.message) })); }
    }, 'primary'));
  }

  function renderOpen(view, m, logs) {
    view.append(backButton(), el('h2', '', t('orgs.open_title')));
    const ta = el('textarea');
    view.append(field('orgs.paste', 'orgs.paste_hint', ta));
    view.append(btn('orgs.open_submit', 'orgs.open_submit_hint', async () => {
      const { org, blake3 } = await deps();
      const parsed = org.parseBundle(ta.value);
      if (parsed.error) { say(t('orgs.bad.' + parsed.error)); return; }
      logs[parsed.org] = logs[parsed.org] || [];
      const added = org.merge(parsed.org, logs[parsed.org], parsed.objects, blake3);
      if (!logs[parsed.org].length) delete logs[parsed.org];
      save(m.did, logs);
      await saveNow();
      const st = await viewFor(logs, parsed.org, { act: 'accept' }); // as the invitee sees it
      if (!st) { say(t('orgs.bad.no_founding')); return; }
      say(added ? tn('orgs.opened', added) : t('orgs.opened_nothing'));
      const inv = org.openInvites(st, Date.now()).find((i) => i.whoDid === m.did && !org.memberOf(st, m.pub));
      ui.pending = inv ? { orgId: parsed.org, inviteId: inv.id } : null;
      render();
    }, 'primary'));
    if (ui.pending) renderPending(view, m, logs);
    outCard(view);
  }

  async function renderPending(view, m, logs) {
    const { orgId, inviteId } = ui.pending;
    const st = await viewFor(logs, orgId, { act: 'accept' }); // as the invitee sees it
    const inv = st && st.invites.get(inviteId);
    if (!inv) return;
    const by = mods.org.memberOf(st, inv.by);
    const inviter = (by && by.name) || shortDid(st.did(inv.by));
    const c = el('div', 'card');
    c.append(el('p', '', t('orgs.invited', { inviter, org: st.name, role: roleWord(st, inv.role) })));
    c.append(el('p', 'muted small', t('orgs.invited_until', { when: when(inv.until) })));
    // The accept card's box (D4), ticked by default, and the day the inviter's pass ends.
    c.append(check('orgs.door.box', 'orgs.door.box_hint', door.box, (on) => { door.box = on; }));
    const held = door.today != null && door.rec ? mods.door.heldFor(door.rec, orgId, mods.org.hex(inv.by), door.today) : null;
    if (held) c.append(el('p', 'muted small', t('orgs.door.box_until', { inviter, when: dayWord(held.until) })));
    const row = el('div', 'row');
    row.append(btn('orgs.accept', 'orgs.accept_hint', async () => {
      const r = await signAct(m, logs, orgId, { act: 'accept', invite: inviteId });
      if (r.refused) { say(refusedWords(r.refused)); return; }
      ui.out = mods.org.bundleText(orgId, [r.built.submission]);
      ui.outNote = 'orgs.send_back';
      ui.pending = null;
      say(t('orgs.signed'));
      render();
    }, 'primary'), btn('orgs.not_now', 'orgs.not_now_hint', () => { ui.pending = null; render(); }));
    c.append(row);
    view.append(c);
  }

  async function renderOrg(view, m, logs) {
    const orgId = ui.selected;
    const { org } = mods;
    const st = await stateOf(logs, orgId);
    view.append(backButton());
    if (!st) { view.append(el('p', 'muted', t('orgs.bad.no_founding'))); return; }
    view.append(el('h2', '', st.name));
    if (st.about) view.append(el('p', 'muted', st.about));
    const mine = org.memberOf(st, m.pub);
    const head = el('div', 'row');
    head.append(el('span', 'muted', mine ? t('orgs.my_role', { role: roleWord(st, mine.role) }) : t('orgs.not_member')));
    if (mine) head.append(btn('orgs.share_latest', 'orgs.share_latest_hint', () => { ui.out = org.bundleText(orgId, logs[orgId]); ui.outNote = 'orgs.share_latest_note'; render(); }));
    view.append(head);
    if (st.waiting) view.append(el('p', 'muted small', tn('orgs.waiting', st.waiting)));
    deliveryLines(view, st);
    outCard(view);
    const tabs = el('div', 'row');
    tabs.setAttribute('role', 'group');
    tabs.setAttribute('aria-label', t('orgs.tab_label'));
    for (const tab of ['members', 'invite', 'roles', 'log', 'settings', 'me']) {
      tabs.append(btn('orgs.tab.' + tab, 'orgs.tab.' + tab + '_hint', () => { ui.tab = tab; render(); }, ui.tab === tab ? 'active' : ''));
    }
    view.append(tabs);
    const act = async (a) => {
      const r = await signAct(m, logs, orgId, a);
      if (r.refused) { say(refusedWords(r.refused)); render(); return null; }
      say(t('orgs.signed'));
      return r;
    };
    const body = el('div');
    view.append(body);
    const rank = org.rankOf(st, m.pub) ?? 0;
    if (ui.tab === 'members') {
      const d = org.directoryFor(st, m.pub);
      if (d.refused) { body.append(el('p', 'muted', t('orgs.refused_read.' + d.refused))); return; }
      for (const s of d.named) {
        const mem = st.members.get(s.did);
        const c = el('div', 'card');
        const line = el('div', 'row');
        line.append(el('span', 'name', (s.name || t('orgs.no_name')) + (s.did === m.did ? '  (' + t('orgs.you') + ')' : '')), el('span', 'muted', roleWord(st, s.role)), el('span', 'muted small', shortDid(s.did)));
        c.append(line);
        const theirs = org.roleOf(st, mem.role);
        if (s.did !== m.did && mem.role !== org.OWNER && theirs && theirs.rank < rank) {
          const acts = el('div', 'row');
          if (org.can(st, m.pub, org.PERM.ASSIGN)) {
            for (const r of st.roles.filter((r) => r.rank < rank && r.id !== mem.role)) {
              acts.append(btn(null, 'orgs.change_role_hint', async () => { await act({ act: 'assign', who: mem.key, role: r.id }); render(); }, '', roleWord(st, r.id)));
            }
          }
          if (org.can(st, m.pub, org.PERM.REMOVE)) acts.append(btn('orgs.remove', 'orgs.remove_hint', async () => { await act({ act: 'remove', who: mem.key }); render(); }, 'danger'));
          c.append(acts);
        }
        // D4 (v16, the restored install): my pass for this member again, in its own note at once.
        if (s.did !== m.did && door.rec) {
          const again = el('div', 'row');
          again.append(btn('orgs.door.send_again', 'orgs.door.send_again_hint', async () => { await sendPassAgain(st.orgId, org.hex(mem.key)); render(); }));
          c.append(again);
        }
        body.append(c);
      }
      // The members this browser cannot reach yet (no pass of theirs held) and the day by which, at
      // the latest, their renewal reaches it (D4, LV14; BUG-508).
      const unreached = door.rec ? mods.door.unreachedUntil(door.rec, st.orgId) : [];
      if (unreached.length) {
        const c = el('div', 'card');
        c.append(el('div', 'name', t('orgs.door.unreached_title')), el('p', 'muted small', t('orgs.door.unreached_intro')));
        for (const [w, day] of unreached) {
          const named = d.named.find((s) => s.did === st.did(hexToBytes(w)));
          c.append(el('p', 'small', t('orgs.door.unreached_line', { who: named ? (named.name || shortDid(named.did)) : t('orgs.private_person'), when: dayWord(day) })));
        }
        body.append(c);
      }
      if (d.private) body.append(el('p', 'muted', tn('orgs.private_count', d.private)));
      body.append(el('p', 'muted small', t('orgs.privacy_note')));
    } else if (ui.tab === 'invite') {
      if (!org.can(st, m.pub, org.PERM.INVITE)) { body.append(el('p', 'muted', t('orgs.invite_needs'))); return; }
      const key = textInput('');
      let role = 'member';
      const days = el('input');
      days.type = 'number'; days.min = '1'; days.max = '60'; days.value = '7';
      const roles = el('div', 'row');
      for (const r of st.roles.filter((r) => r.rank < rank)) {
        const b = btn(null, 'orgs.invite_role_hint', () => { role = r.id; [...roles.children].forEach((x) => x.classList.toggle('active', x === b)); }, r.id === role ? 'active' : '', roleWord(st, r.id));
        roles.append(b);
      }
      body.append(field('orgs.invite_key', 'orgs.invite_key_hint', key), el('label', '', t('orgs.invite_role')), roles, field('orgs.invite_days', 'orgs.invite_days_hint', days));
      body.append(btn('orgs.invite_submit', 'orgs.invite_submit_hint', async () => {
        const hex = key.value.trim();
        if (!/^[0-9a-fA-F]{3904}$/.test(hex)) { say(t('orgs.invite_key_bad')); return; }
        const n = Math.max(1, Math.min(60, parseInt(days.value, 10) || 7));
        const r = await act({ act: 'invite', who: hexToBytes(hex), role, until: Date.now() + n * DAY });
        if (!r) return;
        const st2 = await stateOf(logs, orgId);
        ui.out = org.inviteBundle(st2, logs[orgId], r.built.objectId, mods.blake3);
        ui.outNote = 'orgs.invite_send';
        render();
      }, 'primary'));
      body.append(el('h2', '', t('orgs.open_invites')));
      const open = org.openInvites(st, Date.now());
      if (!open.length) body.append(el('p', 'muted', t('orgs.no_open_invites')));
      for (const inv of open) {
        const row = el('div', 'row');
        row.append(el('span', 'muted', shortDid(inv.whoDid) + '  ' + roleWord(st, inv.role) + '  ' + when(inv.until)));
        row.append(btn('orgs.copy', 'orgs.copy_hint', async () => { try { await navigator.clipboard.writeText(org.inviteBundle(st, logs[orgId], inv.id, mods.blake3)); say(t('orgs.copied')); } catch (_e) { /* the browser refused the clipboard */ } }));
        row.append(btn('orgs.withdraw', 'orgs.withdraw_hint', async () => { await act({ act: 'withdraw', invite: inv.id }); render(); }, 'danger'));
        body.append(row);
      }
    } else if (ui.tab === 'roles') {
      body.append(el('p', 'muted', t('orgs.roles_intro')));
      for (const r of st.roles.slice().sort((a, b) => b.rank - a.rank)) {
        const c = el('div', 'card');
        const line = el('div', 'row');
        line.append(el('span', 'name', roleWord(st, r.id)), el('span', 'muted small', t('orgs.rank', { n: r.rank })));
        if (!org.isBuiltIn(r.id) && r.rank < rank && org.can(st, m.pub, org.PERM.DEFINE)) line.append(btn('orgs.role_drop', 'orgs.role_drop_hint', async () => { await act({ act: 'role_drop', role: r.id }); render(); }, 'danger'));
        c.append(line);
        if (!r.perms.length) c.append(el('div', 'muted small', t('orgs.no_perms')));
        for (const p of r.perms) c.append(el('div', 'small', permWord(p)));
        body.append(c);
      }
      body.append(el('h2', '', t('orgs.new_role')));
      if (!org.can(st, m.pub, org.PERM.DEFINE)) { body.append(el('p', 'muted', t('orgs.role_needs'))); return; }
      const name = textInput('', 40);
      const rk = el('input');
      rk.type = 'number'; rk.min = '0'; rk.max = String(Math.max(0, rank - 1)); rk.value = String(Math.min(20, rank - 1));
      const myPerms = org.roleOf(st, mine.role).perms;
      const picked = new Set();
      const perms = el('div', 'row');
      for (const p of myPerms) {
        const b = btn(null, 'orgs.role_perm_hint', () => { if (picked.has(p)) picked.delete(p); else picked.add(p); b.classList.toggle('active', picked.has(p)); }, '', permWord(p));
        perms.append(b);
      }
      body.append(field('orgs.role_name', 'orgs.role_name_hint', name), field('orgs.role_rank', 'orgs.role_rank_hint', rk), perms);
      body.append(btn('orgs.role_submit', 'orgs.role_submit_hint', async () => {
        const id = name.value.trim().toLowerCase().replace(/[^a-z0-9]/g, '_').slice(0, 32);
        if (!id.replace(/_/g, '') || org.isBuiltIn(id)) return;
        const r = Math.max(0, Math.min(rank - 1, parseInt(rk.value, 10) || 0));
        await act({ act: 'role_set', role: { id, name: name.value.trim(), rank: r, perms: myPerms.filter((p) => picked.has(p)) } });
        render();
      }, 'primary'));
    } else if (ui.tab === 'log') {
      const a = org.auditLogFor(st, m.pub);
      if (a.refused) { body.append(el('p', 'muted', t('orgs.refused_read.log_not_a_member'))); return; }
      body.append(el('p', 'muted', t('orgs.log_intro')));
      for (const { line, actor, subject } of a.lines.slice(0, 500)) {
        let what;
        if (line.entryId === st.orgId) what = t('orgs.act.founding');
        else if (!line.act) what = t('orgs.act.unknown');
        else {
          const ac = line.act;
          const role = ac.act === 'role_set' ? (ac.role.name || ac.role.id) : (ac.role ? roleWord(st, ac.role) : '');
          what = t('orgs.act.' + ac.act, { subject: subject ? shownWord(subject) : '', role });
        }
        let text = when(line.at) + '  ' + shownWord(actor) + ': ' + what;
        if (line.refused) text += '  ' + refusedWords(line.refused);
        body.append(el('div', 'log-line' + (line.refused ? ' refused' : ''), text));
      }
    } else if (ui.tab === 'settings') {
      if (!org.can(st, m.pub, org.PERM.SETTINGS)) { body.append(el('p', 'muted', t('orgs.settings_needs'))); return; }
      const name = textInput(st.name, 80);
      const about = el('textarea');
      about.value = st.about; about.maxLength = 500;
      let directory = st.directory;
      body.append(field('orgs.name', 'orgs.name_hint', name), field('orgs.about', 'orgs.about_hint', about), directoryRadios(directory, (d) => { directory = d; }));
      body.append(btn('orgs.settings_submit', 'orgs.settings_submit_hint', async () => {
        const a = { act: 'settings', name: name.value.trim() !== st.name ? name.value.trim() : null, about: about.value !== st.about ? about.value : null, directory: directory !== st.directory ? directory : null };
        if (a.name == null && a.about == null && a.directory == null) return;
        await act(a);
        render();
      }, 'primary'));
    } else if (ui.tab === 'me') {
      if (!mine) {
        body.append(el('p', 'muted', t('orgs.not_member')));
      } else {
        const name = textInput(mine.name || '', 60);
        let level = mine.listing;
        const levels = el('div', 'card');
        levels.append(el('div', 'name', t('orgs.me_level')));
        for (const l of ['members', 'organisers']) {
          const b = btn('orgs.listing.' + l, 'orgs.listing.' + l + '_hint', () => { level = l; [...levels.querySelectorAll('button')].forEach((x) => x.classList.toggle('active', x === b)); }, l === level ? 'active' : '');
          levels.append(b);
        }
        body.append(field('orgs.me_name', 'orgs.me_name_hint', name), levels);
        body.append(btn('orgs.me_submit', 'orgs.me_submit_hint', async () => { await act({ act: 'listing', name: name.value.trim(), level }); render(); }, 'primary'));
        doorSection(body, st, m);
        if (mine.role === org.OWNER) body.append(el('p', 'muted small', t('orgs.leave_owner')));
        else body.append(btn('orgs.leave', 'orgs.leave_hint', async () => { await act({ act: 'leave' }); render(); }, 'danger'));
      }
      handover(body, st, m, act);
      body.append(btn('orgs.forget', 'orgs.forget_hint', async () => { delete logs[orgId]; kept.outbox = kept.outbox.filter((x) => x.org !== orgId); save(m.did, logs); await saveNow(); ui.view = 'list'; ui.selected = null; render(); }, 'danger'));
    }
  }

  function start() {
    $('og-found').addEventListener('click', () => { ui.view = 'found'; ui.out = null; say(''); render(); });
    $('og-open').addEventListener('click', () => { ui.view = 'open'; ui.out = null; say(''); render(); });
    $('og-mykey').addEventListener('click', async () => {
      const m = await me();
      if (!m) { say(t('orgs.web_identity')); return; }
      try { await navigator.clipboard.writeText(m.hex); say(t('orgs.copied')); } catch (_e) { say(m.hex); }
    });
    render();
    startMail();
    setInterval(() => pump(), 60 * 1000); // the daily read of my rows on a connection held for days
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start); else start();
})();
