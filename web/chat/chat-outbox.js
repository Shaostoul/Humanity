// ── chat-outbox.js ────────────────────────────────────────────────────────
// The chat's outbox and its sent mark (2026-11-30, docs/design/chat-data-saving.md; gap C8 of
// docs/design/mobile-pilot.md). The website's twin of the desktop app's
// src/gui/pages/chat/outbox.rs, with the same rules and words.
//
// On prepaid data the connection comes and goes. A message written while it is gone is kept and
// sent when it returns, in the order written, once each, and a quiet mark says when the server has
// a message (no read marks: whether someone read it is theirs to tell).
//
// A DIRECT MESSAGE is sealed when Send is pressed (chat-ui.js sendComposedContent), and its two
// sealed puts wait in the encrypted DM store (chat-dm-store.js keepOutgoing): only the sealed form
// is ever kept, and it survives the page being closed (the words were already kept there as the
// conversation's history, like every sent message's). The recipient's put carries a `ref`; the
// relay answers `dm_put_ok` once it is in their mailbox, the sent mark, or `dm_put_refused` with a
// reason, "Not sent" with that reason (kept in the store, so it still says so after a reload). One
// that went on a connection that closed before its answer goes again on the next one; the
// recipient's app keeps a message once however many copies arrive (its signature dedupes it).
//
// A ROOM LINE is not sealed, so it waits in this page's memory (`lines`), signed when it was written.
// It goes once the socket's mailbox is read again; the server's copy coming back is its mark (app.js
// markLineSent). One that came too soon, as a newcomer's first does, is refused with the seconds
// until it is taken (`wait_s`): it counts down under itself and goes then (BUG-NEW). Only a line for
// a room ANYONE reads is also kept in the tab's own storage (`KEPT`) until it went, so a reload does
// not lose it: its words were for everybody from the start. No other unsealed message is ever stored.
//
// app.js calls flush() when this connection's mailbox was read, socketGone() when the socket
// closes, and answer() for dm_put_ok / dm_put_refused. Node tests: scripts/tests/chat-outbox-web.test.js.
(function (root) {
  'use strict';

  const T = (k, v) => (root.i18n && typeof root.i18n.t === 'function' ? root.i18n.t(k, v) : k);
  const store = () => (root.hosDmStore && root.hosDmStore.ready ? root.hosDmStore : null);
  // app.js's socket and my key are top-level lets, read by name (they are not window properties).
  const open = () => typeof ws !== 'undefined' && !!ws && ws.readyState === 1;
  // Signed in on this socket: the relay accepted its identify (app.js's first peer_list). Until
  // then the relay drops every frame but the identify (2026-11-30 review, finding 2).
  const signedIn = () => open() && !!ws._identityAccepted;
  const me = () => (typeof myKey !== 'undefined' ? myKey : '');

  /** A fresh ref for a put (1 to 64 characters of [A-Za-z0-9_-], as the relay answers to). */
  function newRef() {
    const b = new Uint8Array(16);
    root.crypto.getRandomValues(b);
    return 'dm-' + Array.from(b, (x) => x.toString(16).padStart(2, '0')).join('');
  }

  /** My row of the message sent at `ts` on screen, if it is. */
  function rowOf(ts) {
    const k = me();
    return root.document && k ? root.document.querySelector('.message[data-from="' + k + '"][data-timestamp="' + ts + '"]') : null;
  }

  function statusOf(el) {
    let s = el.querySelector(':scope > .line-status');
    if (!s) {
      s = root.document.createElement('div');
      s.className = 'line-status';
      el.appendChild(s);
    }
    return s;
  }

  /** The quiet sent mark on `el` (once), with its words for a screen reader and its hint by key. */
  function mark(el) {
    if (!el || el.querySelector(':scope > .sent-mark')) return;
    const m = root.document.createElement('span');
    m.className = 'sent-mark';
    m.textContent = '✓';
    m.setAttribute('role', 'img');
    m.setAttribute('aria-label', T('chat.sent_mark'));
    m.setAttribute('data-i18n-tip', 'chat.sent_mark_hint');
    m.setAttribute('data-tip-desc', T('chat.sent_mark_hint'));
    el.appendChild(m);
  }

  /** Show `state` ('waiting', 'sending', 'sent', or {notSent: reason}) on my row at `ts`. */
  function show(ts, state) {
    const el = rowOf(ts);
    if (!el) return;
    el.classList.remove('line-sending', 'line-waiting');
    const s = el.querySelector(':scope > .line-status');
    if (state === 'sent') {
      if (s) s.remove();
      mark(el);
      return;
    }
    const m = el.querySelector(':scope > .sent-mark');
    if (m) m.remove();
    if (state === 'waiting' || (state && state.goesIn)) {
      el.classList.add('line-waiting');
      statusOf(el).textContent = state.goesIn ? T('chat.line_sends_in', { seconds: state.goesIn }) : T('chat.line_waiting');
    } else if (state === 'sending') {
      el.classList.add('line-sending');
      statusOf(el).textContent = T('chat.line_sending');
    } else if (state && state.notSent) {
      el.classList.add('line-not-sent');
      statusOf(el).textContent = notSentWords(state.notSent);
    }
  }

  /** "Not sent" and why, for a direct message the relay refused (`rate`, `reach`, `size`, other). */
  function notSentWords(reason) {
    if (reason === 'rate') return T('chat.line_not_sent_dm_rate');
    if (reason === 'reach') return T('chat.line_not_sent_dm_reach');
    if (reason === 'size') return T('chat.line_not_sent_dm_size');
    if (reason === 'blocked') return T('chat.line_not_sent_dm_blocked'); // before it went (dropBlocked)
    return T('chat.line_not_sent');
  }

  // THE PACE FOR PUTS (2026-11-30 review, finding 4). The relay gives each sender a burst of 8
  // `dm_put`s to others that refills at one a second, one per 5 s for an account under ten minutes
  // old (src/relay/handlers/dm_rate.rs), and refuses (does not deliver) a put over it. Every put
  // this page sends in the background draws on ONE budget, as the desktop's does
  // (src/net/put_pacer.rs): messages that waited, and the friendship-pass sweep (chat-social.js
  // sweepFriendPasses, reservePace). 6 puts at once, then one a second; each message is 2 puts
  // (the relay counts only the recipient's). A message the person sends now waits its turn too.
  // A `rate` refusal means this account is held to the new-account refill: the budget is spent
  // and refills at that pace (one message per 5.5 s) for the relay's ten-minute window, and the
  // refused message goes again; it is never "Not sent".
  const BURST = 6;
  const REFILL_PER_MS = 1 / 1000;
  const SLOW_REFILL_PER_MS = 2 / 5500;
  const SLOW_FOR_MS = 600 * 1000;
  const PUTS_PER_MESSAGE = 2;

  // THE PACE FOR ROOM LINES (finding 1). The relay lets a line through once at least 1 whole
  // second has passed since the sender's last, counting whole seconds, and a line sent later than
  // its wait starts its Fibonacci steps again (src/relay/handlers/chat_rate.rs), so lines that
  // waited go one at a time, each after the last one's answer, 2.2 s apart; 6.2 s for an account
  // under ten minutes old (its 5 s), learned from the relay's `too_fast` answer to a waiting line,
  // which goes back first and goes again.
  const LINE_GAP_MS = 2200;
  const NEW_ACCOUNT_LINE_GAP_MS = 6200;
  const UNANSWERED_MS = 20000;

  // Where the tab keeps the lines that wait for a room anyone reads (sessionStorage: gone with the
  // tab), and how old one may be and still go by itself after a reload: nobody expects words from
  // yesterday to be sent when a browser opens its tabs again.
  const KEPT = 'humanity_lines_waiting';
  const KEPT_MS = 600 * 1000;
  function anyoneReads(channel) {
    const ch = typeof channelList !== 'undefined' && Array.isArray(channelList) ? channelList.find((c) => c.id === channel) : null;
    return !!ch && !!root.HosChatAccess && root.HosChatAccess.readLevel(ch.read_level) === 'anyone';
  }
  function frameOf(line) {
    try { return JSON.parse(line.frame) || {}; } catch (e) { return {}; }
  }

  const hosOutbox = {
    /** The pace's budget: puts that may go now (below zero: reserved ahead), when it was last
     *  refilled (ms), and until when it refills at the new-account pace. */
    pace: { tokens: BURST, at: null, slowUntil: 0 },
    /** A later flush is waiting for the pace, and when it comes (ms). */
    later: null,
    laterAt: 0,

    /** Room lines written while not connected, oldest first: {channel, ts, frame}. Memory only. */
    lines: [],
    /** The room line on its way, {line, at}: the next waits for its answer. */
    lineOut: null,
    /** When the next room line may go (ms), and until when lines go at the new-account pace. */
    nextLineAt: 0,
    lineSlowUntil: 0,
    /** Kept lines too old to go by themselves after a reload: shown "Not sent", to send again. */
    late: [],
    keptRead: false,
    ticking: null,
    /** Direct messages sent on this connection whose answer has not come: {ref, peer, ts}. */
    went: [],

    /**
     * Keep a sealed direct message to `peer` (`built`: pqBuildDmPuts's answer): its words in the
     * history, its two sealed puts in the outbox, the recipient's with a fresh ref. `at`, when it was
     * kept, is dated after the last block of them, so a later block is told from one before it even where
     * that was dated by a clock running ahead; the message itself keeps the real time. False when the DM
     * store is not ready (nothing kept).
     */
    async keepDm(peer, built) {
      const s = store();
      if (!s) return false;
      const ref = newRef();
      const toThem = Object.assign({}, built.recipientPut, { ref });
      s.keepOutgoing({ ref, peer, ts: built.inner.ts, toThem: JSON.stringify(toThem), toMe: JSON.stringify(built.selfPut), at: s.dateFor(peer) });
      await s.insert(built.inner);
      s.markRead(peer, built.inner.ts);
      await s._persistMeta();
      return true;
    },

    /** Keep a room line written while not connected (`msg`: the signed `chat` frame). */
    keepLine(channel, ts, msg) {
      this.lines.push({ channel, ts, frame: JSON.stringify(msg) });
      this.linesChanged(Date.now());
    },

    /** The lines that wait changed: what the tab keeps, and what each row says. */
    linesChanged(now) {
      try {
        const open = this.lines.filter((l) => anyoneReads(l.channel));
        if (open.length) root.sessionStorage.setItem(KEPT, JSON.stringify({ at: this.nextLineAt, lines: open }));
        else root.sessionStorage.removeItem(KEPT);
      } catch (e) { /* no storage in this browser: they wait in memory */ }
      this.sayWhen(now);
    },

    /** Each waiting line says when it goes: in so many seconds, or when connected again. */
    sayWhen(now) {
      const gap = now < this.lineSlowUntil ? NEW_ACCOUNT_LINE_GAP_MS : LINE_GAP_MS;
      const first = Math.max(0, this.nextLineAt - now);
      const on = signedIn();
      this.lines.forEach((l, i) => show(l.ts, on ? { goesIn: Math.max(1, Math.ceil((first + gap * i) / 1000)) } : 'waiting'));
      if (this.ticking || !this.lines.length || !on || typeof root.setTimeout !== 'function') return;
      this.ticking = root.setTimeout(() => { this.ticking = null; this.sayWhen(Date.now()); }, 1000);
    },

    /** Once, signed in: the lines this tab kept over a reload wait again (`KEPT`). */
    takeKept(now) {
      if (this.keptRead) return;
      this.keptRead = true;
      let kept = null;
      try { kept = JSON.parse(root.sessionStorage.getItem(KEPT)); } catch (e) { /* none, or not ours */ }
      if (!kept || !Array.isArray(kept.lines)) return;
      const mine = kept.lines.filter((l) => l && typeof l.frame === 'string' && !this.lines.some((x) => x.ts === l.ts) && frameOf(l).from === me());
      this.late = mine.filter((l) => now - l.ts > KEPT_MS);
      this.lines = mine.filter((l) => now - l.ts <= KEPT_MS).concat(this.lines);
      if (this.lines.length && Number(kept.at) - now < KEPT_MS) this.nextLineAt = Math.max(this.nextLineAt, Number(kept.at));
      this.linesChanged(now);
      if (mine.length && typeof roomDrawWaiting === 'function') roomDrawWaiting();
    },

    /** My lines for `channel` the server has not taken: [{ts, msg, late}], for a room drawn again. */
    waitingIn(channel) {
      const of = (l, late) => ({ ts: l.ts, msg: frameOf(l), late });
      const late = this.late.filter((l) => l.channel === channel);
      this.late = this.late.filter((l) => l.channel !== channel);
      return late.map((l) => of(l, true)).concat(this.lines.filter((l) => l.channel === channel).map((l) => of(l, false)));
    },

    /** How my message to `peer` at `ts` stands: 'waiting', 'sending', 'sent' or {notSent}. */
    state(peer, ts) {
      const s = store();
      if (!s) return 'sent';
      if (s.waitingToSend(peer, ts)) return this.went.some((w) => w.peer === peer && w.ts === ts) ? 'sending' : 'waiting';
      const why = s.notSentReason(peer, ts);
      return why ? { notSent: why } : 'sent';
    },

    /** Show how my direct message to `peer` at `ts` stands on its row (a conversation drawn again). */
    showDm(peer, ts) {
      show(ts, this.state(peer, ts));
    },

    /**
     * Send what waits, in order, each once on this connection, and only once the socket is
     * signed in: room lines one at a time at the relay's pace, and direct messages at the pace
     * above. `o.pressed` (the person just pressed Send) changes nothing about the pace. `send` and
     * `o.now` stand in for the socket and the clock in tests; without `o.now` a flush the pace
     * stopped comes again when it allows.
     */
    flush(send, o) {
      const opts = o || {};
      this.dropBlocked();
      const put = send || ((frame) => ws.send(frame));
      const now = Number.isFinite(opts.now) ? opts.now : Date.now();
      if (!send && !signedIn()) {
        if (!open()) this.socketGone();
        this.sayWhen(now);
        return;
      }
      this.takeKept(now);
      // One timer for the next flush: a sooner need replaces a later one (a line's 2.2 s gap
      // must not wait behind the 20 s wait for an answer that has since come).
      const again = (ms) => {
        if (Number.isFinite(opts.now) || typeof root.setTimeout !== 'function') return;
        const at = now + Math.max(100, ms);
        if (this.later && this.laterAt <= at) return;
        if (this.later && typeof root.clearTimeout === 'function') root.clearTimeout(this.later);
        this.laterAt = at;
        this.later = root.setTimeout(() => { this.later = null; this.flush(send); }, at - now);
      };
      const lineWait = this.flushLine(put, now);
      if (lineWait > 0) again(lineWait);
      const s = store();
      if (!s) return;
      for (const e of s.outbox.slice()) {
        if (this.went.some((w) => w.ref === e.ref)) continue; // on its way on this connection: once
        if (!this.paced(now)) {
          again(1000); // the rest keep their order and go as the budget refills
          break;
        }
        put(e.toMe);
        put(e.toThem);
        this.went.push({ ref: e.ref, peer: e.peer, ts: e.ts });
        show(e.ts, 'sending');
      }
    },

    /** Nothing that waited for somebody goes to them once I blocked them, unblocked since or not (section
     *  10d of docs/design/blocking-and-safe-mode.md): it reads "Not sent" with why. One on its way when I
     *  did has gone; without an answer it waits again, and is dropped then. */
    dropBlocked() {
      const s = store();
      if (!s) return;
      const gone = s.outbox.filter((e) => s.blockedSince(e.peer, e.at || 0) && !this.went.some((w) => w.ref === e.ref));
      for (const e of gone) {
        s.takeOutgoing(e.ref);
        s.markNotSent(e.peer, e.ts, 'blocked');
        show(e.ts, { notSent: 'blocked' });
      }
      if (gone.length) s._persistMeta();
    },

    /** Send the next room line that waits, if the one before was answered and the pace allows.
     *  The milliseconds until it may try again, or 0 when nothing waits. */
    flushLine(put, now) {
      if (this.lineOut) {
        const el = rowOf(this.lineOut.line.ts);
        const sending = !!el && el.classList.contains('line-sending');
        if (sending && now - this.lineOut.at < UNANSWERED_MS) return UNANSWERED_MS - (now - this.lineOut.at);
        this.lineOut = null;
      }
      if (!this.lines.length) return 0;
      if (now < this.nextLineAt) return this.nextLineAt - now;
      const l = this.lines.shift();
      put(l.frame);
      show(l.ts, 'sending');
      if (typeof pendingLines !== 'undefined' && pendingLines && typeof pendingLines.set === 'function') {
        try { pendingLines.set(String(l.ts), JSON.parse(l.frame).content); } catch (e) { /* the words stay unknown */ }
      }
      this.lineWentNow(now);
      this.lineOut = { line: l, at: now };
      this.linesChanged(now);
      return this.lines.length ? this.nextLineAt - now : 0;
    },

    /** May a room line the person writes now go at once: signed in, none waiting or on its way,
     *  the relay's pace kept? Otherwise it waits behind the rest (app.js sendMessage). */
    lineMayGoNow(now) {
      return signedIn() && !this.lineOut && !this.lines.length && now >= this.nextLineAt;
    },

    /** A room line went at `now` (ms): the next keeps the relay's pace after it. */
    lineWentNow(now) {
      this.nextLineAt = now + (now < this.lineSlowUntil ? NEW_ACCOUNT_LINE_GAP_MS : LINE_GAP_MS);
    },

    /** A line the person wrote went at once (app.js sendMessage): it is at hand until it is
     *  answered, and goes again if it came too soon. */
    lineWent(channel, ts, msg, now) {
      this.lineWentNow(now);
      this.lineOut = { line: { channel, ts, frame: JSON.stringify(msg) }, at: now };
    },

    /** The server's copy of my line at `ts` came back (app.js markLineSent): the next may go.
     *  `now` stands in for the clock in tests (no flush then). */
    lineAnswered(ts, now) {
      if (this.lineOut && this.lineOut.line.ts === Number(ts)) {
        this.lineOut = null;
        if (this.lines.length && !Number.isFinite(now)) this.flush();
      }
    },

    /**
     * The relay refused my line at `ts` (app.js chat_refused). `waitS`, the seconds until it takes
     * the same line, comes with one that was only too soon: faster than its pace (`too_fast`), or in
     * a brand-new account's first minute (`new_account_wait`). True then: it goes back first, counts
     * down and goes again, never "Not sent". A second more than named: the relay counts whole
     * seconds, and a line later than its wait starts the pace anew. `now` stands in for the clock in
     * tests.
     */
    lineRefused(ts, reason, waitS, now) {
      const out = this.lineOut;
      if (!out || out.line.ts !== Number(ts)) return false;
      this.lineOut = null;
      const soon = Number.isFinite(waitS);
      const at = Number.isFinite(now) ? now : Date.now();
      if (soon) {
        if (reason === 'too_fast') this.lineSlowUntil = out.at + SLOW_FOR_MS;
        this.nextLineAt = at + (waitS + 1) * 1000;
        this.lines.unshift(out.line);
        this.linesChanged(at);
      }
      if (!Number.isFinite(now)) this.flush();
      return soon;
    },

    /** Bring the pace's budget up to `now` (ms). */
    refill(now) {
      const p = this.pace;
      if (p.at !== null) {
        const rate = p.at < p.slowUntil ? SLOW_REFILL_PER_MS : REFILL_PER_MS;
        p.tokens = Math.min(BURST, p.tokens + Math.max(0, now - p.at) * rate);
        p.at = Math.max(p.at, now);
      } else {
        p.at = now;
      }
    },

    /** Take one message's puts from the pace's budget at `now` (ms); false when it has not enough. */
    paced(now) {
      this.refill(now);
      if (this.pace.tokens < PUTS_PER_MESSAGE) return false;
      this.pace.tokens -= PUTS_PER_MESSAGE;
      return true;
    },

    /**
     * Reserve one message's puts at `now` (ms) for a send that waits its turn (the pass sweep):
     * the milliseconds to wait before sending, 0 when it may go at once. What is reserved is
     * spent from the same budget the outbox draws on, so the two never add up past the relay's.
     */
    reservePace(now) {
      this.refill(now);
      this.pace.tokens -= PUTS_PER_MESSAGE;
      if (this.pace.tokens >= 0) return 0;
      const rate = this.pace.at < this.pace.slowUntil ? SLOW_REFILL_PER_MS : REFILL_PER_MS;
      return Math.ceil(-this.pace.tokens / rate);
    },

    /** A reserved send did not go: its puts go back to the budget. */
    refundPace() {
      this.pace.tokens = Math.min(BURST, this.pace.tokens + PUTS_PER_MESSAGE);
    },

    /** The relay refused a put for its rate: spend the budget and refill at the new-account pace. */
    slowDown() {
      const p = this.pace;
      if (p.at === null) p.at = Date.now();
      p.tokens = Math.min(p.tokens, 0);
      p.slowUntil = p.at + SLOW_FOR_MS;
    },

    /** The socket closed: what went on it without an answer goes again on the next one. */
    socketGone() {
      const went = this.went;
      this.went = [];
      for (const w of went) show(w.ts, 'waiting');
      // A room line on its way stays as it went: the relay may have posted it, and a room has no
      // answer to tell (the desktop's pump does the same).
      this.lineOut = null;
      this.sayWhen(Date.now());
    },

    /** The relay's answer to a put (`dm_put_ok` / `dm_put_refused`): true when it was for one of ours. */
    answer(msg) {
      const s = store();
      if (!s || !msg || typeof msg.ref !== 'string') return false;
      if (msg.type === 'dm_put_refused' && msg.reason === 'rate') {
        // Refused for the relay's pace: it stays in the outbox and goes again at the slower pace.
        this.slowDown();
        const w = s.outbox.find((x) => x.ref === msg.ref);
        if (!w) return false;
        this.went = this.went.filter((x) => x.ref !== msg.ref);
        show(w.ts, 'waiting');
        if (!this.later && typeof root.setTimeout === 'function' && open()) {
          this.laterAt = Date.now() + 1000;
          this.later = root.setTimeout(() => { this.later = null; this.flush(); }, 1000);
        }
        return true;
      }
      const e = s.takeOutgoing(msg.ref);
      if (!e) return false;
      this.went = this.went.filter((w) => w.ref !== msg.ref);
      if (msg.type === 'dm_put_ok') {
        show(e.ts, 'sent');
      } else {
        const why = typeof msg.reason === 'string' ? msg.reason : 'other';
        s.markNotSent(e.peer, e.ts, why);
        show(e.ts, { notSent: why });
      }
      s._persistMeta();
      return true;
    },

    mark,
    notSentWords,
  };

  if (typeof module !== 'undefined' && module.exports) module.exports = hosOutbox;
  root.hosOutbox = hosOutbox;
})(typeof window !== 'undefined' ? window : globalThis);
