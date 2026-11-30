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
// A ROOM LINE is not sealed (a room is public), and no unsealed message is written to storage, so
// a room line waits only while the page is open (`lines`), signed when it was written. It goes once
// the socket's mailbox is read again; the server's copy coming back is its mark (app.js
// markLineSent).
//
// app.js calls flush() when this connection's mailbox was read, socketGone() when the socket
// closes, and answer() for dm_put_ok / dm_put_refused. Node tests: scripts/tests/chat-outbox-web.test.js.
(function (root) {
  'use strict';

  const T = (k, v) => (root.i18n && typeof root.i18n.t === 'function' ? root.i18n.t(k, v) : k);
  const store = () => (root.hosDmStore && root.hosDmStore.ready ? root.hosDmStore : null);
  // app.js's socket and my key are top-level lets, read by name (they are not window properties).
  const open = () => typeof ws !== 'undefined' && !!ws && ws.readyState === 1;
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
    if (state === 'waiting') {
      el.classList.add('line-waiting');
      statusOf(el).textContent = T('chat.line_waiting');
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
    return T('chat.line_not_sent');
  }

  // The relay gives each sender a burst of 8 `dm_put`s that refills at one a second, and refuses
  // (does not deliver) a put over it. Messages that waited go at the desktop's background pace
  // (src/net/put_pacer.rs): 6 puts at once, then one a second; each message is 2 puts. One the
  // person sends now goes at once, after those written before it.
  const BURST = 6;
  const REFILL_PER_MS = 1 / 1000;
  const PUTS_PER_MESSAGE = 2;

  const hosOutbox = {
    /** The pace's budget: puts that may go now, and when it was last refilled (ms). */
    pace: { tokens: BURST, at: null },
    /** A later flush is waiting for the budget to refill. */
    later: null,

    /** Room lines written while not connected, oldest first: {channel, ts, frame}. Memory only. */
    lines: [],
    /** Direct messages sent on this connection whose answer has not come: {ref, peer, ts}. */
    went: [],

    /**
     * Keep a sealed direct message to `peer` (`built`: pqBuildDmPuts's answer): its words in the
     * history, its two sealed puts in the outbox, the recipient's with a fresh ref. False when the
     * DM store is not ready (nothing kept).
     */
    async keepDm(peer, built) {
      const s = store();
      if (!s) return false;
      const ref = newRef();
      const toThem = Object.assign({}, built.recipientPut, { ref });
      s.keepOutgoing({ ref, peer, ts: built.inner.ts, toThem: JSON.stringify(toThem), toMe: JSON.stringify(built.selfPut) });
      await s.insert(built.inner);
      s.markRead(peer, built.inner.ts);
      await s._persistMeta();
      return true;
    },

    /** Keep a room line written while not connected (`msg`: the signed `chat` frame). */
    keepLine(channel, ts, msg) {
      this.lines.push({ channel, ts, frame: JSON.stringify(msg) });
      show(ts, 'waiting');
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
     * Send what waits, in order, each once on this connection: room lines (for the room on
     * screen or any other), then direct messages at the pace above. `o.pressed`: the person just
     * pressed Send, so all go now. `send` and `o.now` stand in for the socket and the clock in
     * tests; without `o.now` a flush the budget stopped comes again when it has refilled.
     */
    flush(send, o) {
      const opts = o || {};
      const put = send || ((frame) => ws.send(frame));
      const now = Number.isFinite(opts.now) ? opts.now : Date.now();
      if (!send && !open()) {
        this.socketGone();
        return;
      }
      const lines = this.lines;
      this.lines = [];
      for (const l of lines) {
        put(l.frame);
        show(l.ts, 'sending');
        if (typeof pendingLines !== 'undefined' && pendingLines && typeof pendingLines.set === 'function') {
          try { pendingLines.set(String(l.ts), JSON.parse(l.frame).content); } catch (e) { /* the words stay unknown */ }
        }
      }
      const s = store();
      if (!s) return;
      for (const e of s.outbox.slice()) {
        if (this.went.some((w) => w.ref === e.ref)) continue; // on its way on this connection: once
        if (!opts.pressed && !this.paced(now)) {
          // The rest keep their order and go as the budget refills.
          if (!Number.isFinite(opts.now) && !this.later && typeof root.setTimeout === 'function') {
            this.later = root.setTimeout(() => { this.later = null; this.flush(send); }, 1000);
          }
          break;
        }
        put(e.toMe);
        put(e.toThem);
        this.went.push({ ref: e.ref, peer: e.peer, ts: e.ts });
        show(e.ts, 'sending');
      }
    },

    /** Take one message's puts from the pace's budget at `now` (ms); false when it has not enough. */
    paced(now) {
      const p = this.pace;
      if (p.at !== null) p.tokens = Math.min(BURST, p.tokens + Math.max(0, now - p.at) * REFILL_PER_MS);
      p.at = now;
      if (p.tokens < PUTS_PER_MESSAGE) return false;
      p.tokens -= PUTS_PER_MESSAGE;
      return true;
    },

    /** The socket closed: what went on it without an answer goes again on the next one. */
    socketGone() {
      const went = this.went;
      this.went = [];
      for (const w of went) show(w.ts, 'waiting');
    },

    /** The relay's answer to a put (`dm_put_ok` / `dm_put_refused`): true when it was for one of ours. */
    answer(msg) {
      const s = store();
      if (!s || !msg || typeof msg.ref !== 'string') return false;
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
