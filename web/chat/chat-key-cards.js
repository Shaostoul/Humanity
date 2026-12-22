// ── chat-key-cards.js ─────────────────────────────────────────────────────
// Key cards in the website's chat (2026-10-22, docs/design/key-cards.md): the
// desktop app's src/engine/key_cards.rs, in the browser.
//
// THE ONE RULE: crypto.js getPeerEcdhPublic, which every seal to a person reads
// (pqBuildDmPuts: messages, follow notes, friendship passes, contact requests,
// reports to a group's creator, file offers; the direct channel of chat-p2p.js),
// answers ONLY with a key from a key card this page checked itself (signed by
// the person's own identity key and naming them, /shared/key-card.js cardFor)
// and pinned (hosDmStore.keyCards, this identity's on every server). A key a
// server merely says is never sealed to.
//
// HOW CARDS ARRIVE. The member lists carry only each person's card time
// (`key_card_at`). This page asks the server it is on for a card
// (`key_card_request`, at most 16 keys a frame) when it has none pinned for
// someone it may seal to (conversations, follows, followers, requests), when a
// conversation is opened, when something is about to be sealed to them, or when
// a list shows a card newer than the pinned one. Each `key_cards` answer is
// checked card by card, and ONLY a card for a key this page asked for (a
// `key_card_request` it sent, matched by key, `_sent`) is taken into the pins:
// any other card in the frame is dropped and logged (the owner branch's third
// review, W1, 2026-11-21: a relay pushed its own key's card unasked and the page
// pinned it on first sight). A contact card pasted by the person (chat-p2p.js) is
// their own ask and goes through `ingest` directly. A pin is what a DM is sealed
// to; it is NOT trust in who the person is (the desktop app's owner picker asks
// for four groups of the person's fingerprint at random positions, read out from
// their own screen, for every handover and successor, whoever the person is;
// this page makes no owner change, the seventh review's M2).
// A newer card with a DIFFERENT key is a change: nothing
// is sealed to that person until I accept it (the notice with "Accept the new
// key", drawn in the conversation like the reach notices, chat-privacy.js).
//
// Depends on: /shared/key-card.js (HosKeyCard), chat-dm-store.js (hosDmStore),
// pq.js (window.pqVerifyMessage); at call time app.js (ws, myKey, peerData,
// appendMessage, addSystemMessage) and chat-dms.js (activeDmPartner). Loaded
// after chat-dm-store.js and before app.js.
// ──────────────────────────────────────────────────────────────────────────

/** How long a card asked for may take before it is asked for again (ms). */
const KEY_CARD_ASK_AGAIN_MS = 60000;
/** How long a send waits for a card it asked for (ms). */
const KEY_CARD_WAIT_MS = 8000;
/** How long an answer to a request this page sent is taken (ms); later, the card is dropped. */
const KEY_CARD_ANSWER_MS = 5 * 60 * 1000;

const hosKeyCards = {
  _asked: new Map(),    // person -> when last asked (ms)
  _sent: new Map(),     // person -> when a request naming them was SENT (ms): the only cards taken from a frame
  _queue: [],           // people to ask for, in order
  _noCard: new Set(),   // people the server holds no good card for
  _waiters: new Map(),  // person -> [resolve]
  _flushing: false,

  /** The pins are this identity's and loaded. */
  ready() {
    return !!(window.hosDmStore && hosDmStore.ready && typeof myKey !== 'undefined' && hosDmStore.me === myKey && typeof HosKeyCard !== 'undefined');
  },

  /** The key to seal to `person` (from a card checked and pinned here), or null. */
  sealingKey(person) {
    return this.ready() ? hosDmStore.keySealing(person) : null;
  },

  /** Has `person`'s key changed and is it waiting to be accepted. */
  changed(person) {
    return this.ready() && !!hosDmStore.keyChange(person);
  },

  _asking(person) {
    const at = this._asked.get(person);
    return this._queue.includes(person) || (at !== undefined && Date.now() - at < KEY_CARD_ASK_AGAIN_MS);
  },

  /** Ask for `person`'s card. `update`: ask even though a key is pinned (a newer card is listed). */
  want(person, update) {
    if (!person || person === myKey || typeof HosKeyCard === 'undefined' || !HosKeyCard.isKeyText(person)) return;
    if (!update && this.sealingKey(person)) return;
    if (this._asking(person)) return;
    this._queue.push(person);
    if (!this._flushing) {
      this._flushing = true;
      setTimeout(() => { this._flushing = false; this._flush(); }, 0);
    }
  },

  /** Send what is queued on the socket, 16 keys a frame. Kept queued while there is no socket. */
  _flush() {
    if (!this.ready() || typeof ws === 'undefined' || !ws || ws.readyState !== WebSocket.OPEN) return;
    while (this._queue.length) {
      const batch = this._queue.splice(0, HosKeyCard.REQUEST_MAX);
      ws.send(JSON.stringify({ type: 'key_card_request', keys: batch }));
      const now = Date.now();
      for (const k of batch) { this._asked.set(k, now); this._sent.set(k, now); }
    }
  },

  /** Was a request naming `person` sent within KEY_CARD_ANSWER_MS (W1: only then is their card taken). */
  _wasAskedFor(person) {
    const at = this._sent.get(person);
    return at !== undefined && Date.now() - at <= KEY_CARD_ANSWER_MS;
  },

  /** The people I may seal to: conversations, follows, followers, requests, the open conversation. */
  _people() {
    const out = new Set();
    if (window.hosDmStore && hosDmStore.ready) {
      for (const k of hosDmStore.conversations.keys()) out.add(k);
      for (const k of hosDmStore.following) out.add(k);
      for (const k of hosDmStore.followers) out.add(k);
      for (const k of Object.keys(hosDmStore.contactRequests || {})) out.add(k);
    }
    if (typeof activeDmPartner !== 'undefined' && activeDmPartner) out.add(activeDmPartner);
    return out;
  },

  /** The store is loaded for this identity (app.js channel_list): ask for the cards I lack. */
  onStoreReady() {
    this._asked.clear();
    for (const k of this._people()) this.want(k, false);
    this._flush();
  },

  /**
   * A list named `person` with the time of the card this server holds (null:
   * none). Ask when it is newer than the pinned one, or when none is pinned and
   * I may seal to them. No key ever comes from a list.
   */
  noteListed(person, at) {
    if (!person || person === myKey || !this.ready()) return;
    if (typeof at !== 'number') {
      if (!this.sealingKey(person)) this._noCard.add(person);
      return;
    }
    const pin = hosDmStore.keyCards.pins[person] || null;
    const change = hosDmStore.keyChange(person);
    const seen = change || pin;
    if (seen && at <= seen.at) return;
    if (pin) { this.want(person, true); return; }
    if (this._people().has(person)) { this._noCard.delete(person); this.want(person, false); }
  },

  /** A `key_cards` answer, from the server I am on: each card for a key this page asked for
   *  checked, then taken by the pin rule; a card nobody asked for is dropped and logged (W1). */
  async onFrame(msg) {
    let pinned = false;
    const answered = new Set();
    for (const raw of (msg && Array.isArray(msg.cards)) ? msg.cards : []) {
      const key = raw && typeof raw.key === 'string' ? raw.key : '';
      if (!this._wasAskedFor(key)) {
        console.warn('key cards: dropped a card this page never asked for (' + key.slice(0, 12) + '...)');
        continue;
      }
      answered.add(key);
      if ((await this.ingest(raw)) === 'first') pinned = true;
    }
    for (const k of answered) this._sent.delete(k);
    for (const k of (msg && Array.isArray(msg.missing)) ? msg.missing : []) {
      if (typeof k !== 'string') continue;
      this._sent.delete(k);
      this._asked.delete(k);
      if (!this.sealingKey(k)) this._noCard.add(k);
      this._settle(k);
    }
    // Friends who could not be given a pass for want of a key can be now (chat-social.js).
    if (pinned && typeof sweepFriendPasses === 'function') sweepFriendPasses();
  },

  /** Check one card and take it. A card that does not check out gives no key. Returns what it meant, or null. */
  async ingest(raw) {
    const card = typeof HosKeyCard !== 'undefined' ? HosKeyCard.parseCard(raw) : null;
    if (!card) return null;
    this._asked.delete(card.key);
    const good = await HosKeyCard.cardFor(card, card.key, (pub, m, sig) => window.pqVerifyMessage(pub, m, sig));
    if (!good || card.key === myKey || !this.ready()) {
      if (!good) {
        console.warn('key cards: refused a card that does not check out as its owner\'s');
        if (!this.sealingKey(card.key)) this._noCard.add(card.key);
      }
      this._settle(card.key);
      return null;
    }
    const seen = hosDmStore.takeKeyCard(card);
    this._noCard.delete(card.key);
    this._settle(card.key);
    if (seen === 'changed' && typeof activeDmPartner !== 'undefined' && activeDmPartner === card.key) this.showChangeNotice(card.key);
    return seen;
  },

  _settle(person) {
    const waiting = this._waiters.get(person);
    if (!waiting) return;
    this._waiters.delete(person);
    for (const resolve of waiting) resolve();
  },

  /**
   * The key to seal to `person`, asking for their card first when none is
   * pinned and waiting up to 8 seconds for it. Null when there is none (the
   * caller says why: `say`).
   */
  async ensure(person) {
    const now = this.sealingKey(person);
    if (now || this.changed(person) || !this.ready()) return now;
    // Nothing to ask for (not a person's key), or no socket to ask on: no wait.
    if (!HosKeyCard.isKeyText(person) || typeof ws === 'undefined' || !ws || ws.readyState !== WebSocket.OPEN) return null;
    this._asked.delete(person);
    this._noCard.delete(person);
    const arrived = new Promise((resolve) => {
      if (!this._waiters.has(person)) this._waiters.set(person, []);
      this._waiters.get(person).push(resolve);
    });
    this.want(person, false);
    this._flush();
    await Promise.race([arrived, new Promise((r) => setTimeout(r, KEY_CARD_WAIT_MS))]);
    return this.sealingKey(person);
  },

  /** Why nothing can be sealed to `person` now: 'changed' | 'fetching' | 'no_card', or null. */
  refusal(person) {
    if (this.sealingKey(person)) return null;
    if (this.changed(person)) return 'changed';
    if (this._noCard.has(person) || typeof HosKeyCard === 'undefined' || !HosKeyCard.isKeyText(person)) return 'no_card';
    return 'fetching';
  },

  _name(person) {
    const p = typeof peerData !== 'undefined' ? peerData[person] : null;
    // A member-list name in the app's own sentence: an honest name, or the refused-name words
    // (app.js shownName; the owner branch's seventh review, H1 (c)).
    if (p && p.display_name) return typeof shownName === 'function' ? shownName(p.display_name) : String(p.display_name);
    return typeof shortKey === 'function' ? shortKey(person) : String(person).slice(0, 8);
  },

  /**
   * The sentence for `refusal`, naming them the way the page does: by its key in data/i18n/en.json,
   * whose English is /shared/key-card.js refusalText's, word for word.
   */
  refusalText(person) {
    const why = this.refusal(person);
    return why ? i18n.t('key_card.refusal.' + why, { name: this._name(person) }) : null;
  },

  /**
   * Say in the conversation why nothing was sent to `person`: the change notice, or the sentence,
   * in the APP'S OWN VOICE (appLine's pinned refusal, their name through appArg.name), as the
   * desktop app draws its "not sent" line (AppVoice::pinned). Until round 10 the website drew it in
   * the plain style while the desktop drew the app's voice (the ninth review's parity finding).
   */
  say(person) {
    const why = this.refusal(person);
    if (why === 'changed') { this.showChangeNotice(person); return; }
    if (!why || typeof appLine !== 'function') return;
    const p = typeof peerData !== 'undefined' ? peerData[person] : null;
    // With no name listed, the first 8 characters of their key, as the desktop app says it
    // (engine/dm.rs dm_display_name): shortKey's "…" is no honest name, so the line read "Refused
    // name (...)'s key card" (the critic of round 10).
    const listed = p && p.display_name ? p.display_name : String(person).slice(0, 8);
    appLine(APP_PINNED_REFUSAL, { why, name: appArg.name(listed) });
  },

  /** A conversation with `person` was opened: ask for their card, and show a change waiting. */
  onConversationOpened(person) {
    this.want(person, false);
    this._flush();
    if (this.changed(person)) this.showChangeNotice(person);
  },

  /**
   * A group roster member's Kyber key (`POST /api/v2/groups/{id}/members`, a member's signed read
   * serves each member's card): only from a card that checks out as that very
   * member's, null otherwise, so a group key is never sealed to a key the
   * server put in. (Not held against the pins: see docs/design/key-cards.md.)
   */
  async memberKey(m) {
    if (!m || typeof m.pubkey !== 'string' || typeof HosKeyCard === 'undefined') return null;
    const card = HosKeyCard.parseCard(m.key_card);
    if (!card) return null;
    const good = await HosKeyCard.cardFor(card, m.pubkey, (pub, msg, sig) => window.pqVerifyMessage(pub, msg, sig));
    return good ? card.kyber : null;
  },

  /** Accept `person`'s changed key: it is sealed to from now on. */
  accept(person) {
    return this.ready() ? !!hosDmStore.acceptKey(person) : false;
  },

  /**
   * The notice that `person`'s key changed, with Accept, drawn in the
   * conversation the way the reach notices are (chat-privacy.js onReachRefused).
   */
  showChangeNotice(person) {
    if (typeof appendMessage !== 'function' || typeof document === 'undefined') return;
    const el = document.createElement('div');
    el.className = 'message system key-changed';
    el.style.cssText = 'padding:var(--space-sm) var(--space-md);border-left:3px solid var(--warning);';
    const text = document.createElement('div');
    text.style.cssText = 'color:var(--text);margin:0 0 var(--space-xs) 0;';
    text.textContent = i18n.t('chat.key_change.notice', { name: this._name(person) }); // key-card.js changeNotice's words
    const btn = document.createElement('button');
    btn.className = 'vr-btn';
    btn.textContent = i18n.t('chat.key_change.accept');
    btn.onclick = () => {
      if (this.accept(person)) {
        btn.disabled = true;
        btn.textContent = i18n.t('chat.key_web.accepted');
      }
    };
    el.appendChild(text);
    el.appendChild(btn);
    appendMessage(el);
  },
};

window.hosKeyCards = hosKeyCards;
