// ── chat-room-history.js ──────────────────────────────────────────────────
// The open room read again, and what the read brings taken into what is shown (BUG-466 (1),
// 2026-12-08). The website's twin of the desktop app's src/gui/pages/chat/room_history.rs, with
// the same rules.
//
// WHY. The relay sends everything through one broadcast channel, and a socket that falls behind it
// skips to the present (relay.rs recv_skipping_lag), so a room line, a reaction, an edit or a pin
// can be skipped on the way. Nothing is lost (the relay keeps them), but until this date the open
// room showed them only once it was opened again. Now the relay tells the socket it skipped
// (`{"type":"resync"}`), and catchUpRoom reads the open room again through the reads it got when
// it was opened (app.js chatRead: its newest lines, its reactions, its pins). A new socket after a
// lost connection does the same, which the website never did (the desktop app always has).
//
// THE MERGE (takeRoomPage):
//  - Each line once, by who wrote it and when (app.js seenTimestamps). A line not shown yet is
//    drawn, in the server's order. The live lines that arrive while the read is on its way wait
//    (roomHoldLive) and are handled after it, so every line goes below the lines before it, which
//    is how the list draws (a row's sender grouping is decided by the row above it, app.js
//    isMessageContinuation): a skipped line is never drawn below one written after it. (The relay
//    sends `resync` where it skipped, before anything later, so what was shown before it is older.)
//  - A line of mine the server has was posted: its sent mark (app.js markLineSent), its echo
//    skipped or not.
//  - A line shown with other words takes the server's (an edit skipped on the way), never the line
//    being edited here.
//  - The reactions are the server's (chat-messages.js takeRoomReactions) and the pins its list.
//
// A GAP LONGER THAN ONE READ is said, never silent. One read brings the newest ROOM_PAGE lines.
// When the read is full, its oldest line was not shown, and a line older than it was, the lines
// between were missed: a line in the app's own voice (`chat.room_gap`) stands where they are
// missing. (Reading back, below, starts from the room's oldest line shown, so it never fills a gap
// in the middle; the server keeps those lines.)
//
// READING BACK TO THE FIRST POST (BUG-552, 2026-12-18; the operator: "In the announcements channel
// it appears to be pruned. Can we keep the whole update list there? From the earliest we have to
// now?"). Nothing was pruned: a read could only go forward from a row id, so the page could never
// ask for anything older than the room's newest 100 lines. Now each answer says `older`, the
// `before` that reads the page before it (0 at the room's first post), and the list scrolled to its
// top (or too short to scroll) reads that page (ROOM_OLDER_PAGE lines), draws it above, and keeps
// the reader's place, until the first post (roomReadBack, roomPutOlder). The top of the list says
// when a page is on its way, when one could not be read (with Try again), and when the first post
// is reached (roomTopRender). A server older than this (no `older`) is read as before, with
// nothing said at the top. The desktop app's twin is room_history.rs, READING BACK.
//
// OPENING A ROOM (BUG-590, 2026-12-20; the operator: "the website seems to be having problems
// displaying chat message history. I've also been having weird issues switching between chats in
// that it doesn't always load the channel I'm trying to load"). The room's newest read is numbered
// (roomOpenBegin): an answer that comes after another room was opened, or after a newer read of
// this one, draws nothing. A read that fails is said at the top of the list (roomOpenFailed), never
// an empty room without a word: refused for too many requests from this address, it is read again
// by itself once the server's wait is over. A linked server's copy is drawn as its live copy is
// (roomDrawLine).
//
// Run by app.js: handleMessage's `resync` and first `peer_list` on a new socket call catchUpRoom,
// its `chat` case asks roomHoldLive first, switchChannel calls roomCatchUpCancel, and loadHistory
// calls roomOpenBegin, roomOpenCurrent, roomOpenFailed, roomReachStart and roomFillScreen. Tested by scripts/tests/room-resync-web.test.js and
// scripts/tests/room-read-back-web.test.js.

/** How many of a room's newest lines one read brings: the read app.js loadHistory makes. */
const ROOM_PAGE = 100;

/** How many of a room's reactions one read asks for (chat-messages.js loadReactionsForChannel). */
const ROOM_REACTIONS = 500;

/** How many lines one read back brings (scrolling to the top: BUG-552), as the desktop app's. */
const ROOM_OLDER_PAGE = 100;

/** How near the top of the list (in pixels) counts as scrolled to its top, for reading back. */
const ROOM_AT_TOP = 4;

/**
 * Reading the open room back (READING BACK, above): the room, `older` (the `before` for the page
 * before the oldest line read: 0 at its first post, null when the server does not say), whether a
 * page is on its way (`loading`) and whether the last one failed (`failed`). Null until the room's
 * newest read, and again once another room is opened.
 */
let roomReach = null;

/**
 * The catch-up read on its way: the room it reads, the live lines held until it is drawn, and
 * whether another was asked for meanwhile (a second `resync` while the first read was out).
 */
let roomCatchUp = null;

/**
 * The newest read of the open room (app.js loadHistory), numbered: only the answer to the latest
 * one is drawn, and only while its room is what the list shows (BUG-590, 2026-12-20). Each read is
 * signed and goes to the server and back, so a room opened and left before its answer came had
 * that answer drawn into the room opened since, under its name.
 */
let roomOpenSeq = 0;

/** The read again of a room whose newest read was refused for too many requests, waiting its turn. */
let roomOpenRetry = 0;

/** A newest read of `channel` begins (app.js loadHistory): its ticket, for roomOpenCurrent. */
function roomOpenBegin(channel) {
  roomOpenSeq += 1;
  roomOpenRetryCancel();
  return { channel, n: roomOpenSeq };
}

/** Whether read `t`'s answer is for what the list shows: its room open, and no newer read of it begun. */
function roomOpenCurrent(t) {
  return !!t && t.n === roomOpenSeq && roomShown(t.channel);
}

/** Forget a read again that was waiting its turn (another room opened, or a new read began). */
function roomOpenRetryCancel() {
  if (roomOpenRetry) clearTimeout(roomOpenRetry);
  roomOpenRetry = 0;
}

/** How long (seconds) to wait before reading again after `resp` refused for too many requests. */
function roomRetryAfter(resp) {
  const said = resp && resp.headers && typeof resp.headers.get === 'function' ? Number(resp.headers.get('Retry-After')) : NaN;
  return Number.isFinite(said) && said >= 1 ? Math.min(Math.ceil(said), 60) : 5;
}

/**
 * The newest read of the open room failed (app.js loadHistory, ticket `t`): said at the top of
 * the list, never an empty room without a word (BUG-590). Refused for too many requests from this
 * address (429: the relay's per-address allowance, ip_limit.rs), it is read again by itself once
 * the server's wait (`Retry-After`) is over, with no button: asking during the wait only makes it
 * longer. Any other failure says so with Try again, and the server's own words when it gave any.
 */
function roomOpenFailed(t, resp, data) {
  if (!roomOpenCurrent(t)) return;
  const busy = !!resp && resp.status === 429;
  const seconds = busy ? roomRetryAfter(resp) : 0;
  const why = !busy && data && typeof data.error === 'string' ? data.error : '';
  roomReach = { channel: t.channel, older: null, loading: false, failed: false, open: { busy, seconds, why } };
  roomTopRender();
  if (busy) {
    roomOpenRetry = setTimeout(() => {
      roomOpenRetry = 0;
      if (roomOpenCurrent(t)) loadRoomReads(t.channel);
    }, seconds * 1000);
  }
}

// A room line's key (roomRowKey) and its drawing (roomDrawLine) are app.js's, beside the live
// cases they match, so a page or test that loads app.js without this file has them too.

/** Whether room `channel` is what the message list shows: no DM, group or scratch pad over it. */
function roomShown(channel) {
  if (activeDmPartner || window.activeP2pGroup || isScratchPad()) return false;
  if (typeof protectedChannelHidden === 'function' && protectedChannelHidden(channel)) return false;
  return activeChannel === channel;
}

/**
 * A live room line (handleMessage's `chat` case, before it draws anything): true when a catch-up
 * read of its room is on its way, and it then waits, to be handled once the read is drawn.
 */
function roomHoldLive(msg) {
  if (!roomCatchUp || (msg.channel || HosChatAccess.MAIN_CHANNEL) !== roomCatchUp.channel) return false;
  roomCatchUp.held.push(msg);
  return true;
}

/**
 * Another room opened (switchChannel): a catch-up read on its way is for a room no longer shown,
 * and so is the reading back (the list it drew into was emptied).
 */
function roomCatchUpCancel() {
  roomCatchUp = null;
  roomReach = null;
  roomOpenRetryCancel();
}

/**
 * The room's newest read came (app.js loadHistory, for `channel`): what lies before it, said at the
 * top of the list, and the list watched for scrolling to its top.
 */
function roomReachStart(channel, data) {
  if (!roomShown(channel)) return;
  const older = data && typeof data.older === 'number' ? data.older : null;
  roomReach = { channel, older, loading: false, failed: false };
  roomTopRender();
  roomWatchScroll();
}

/** Whether the list is watched for scrolling (once: the list element stays when rooms change). */
let roomScrollWatched = false;

/** Watch the message list: scrolled to its top, it reads the page before. */
function roomWatchScroll() {
  if (roomScrollWatched) return;
  const list = document.getElementById('messages');
  if (!list || typeof list.addEventListener !== 'function') return;
  roomScrollWatched = true;
  list.addEventListener('scroll', () => {
    if (list.scrollTop <= ROOM_AT_TOP) roomReadBack();
  }, { passive: true });
}

/** A list too short to scroll cannot be scrolled to its top: it reads the page before at once. */
function roomFillScreen() {
  const list = document.getElementById('messages');
  if (list && list.scrollHeight <= list.clientHeight + ROOM_AT_TOP) roomReadBack();
}

/**
 * Read the page before the oldest line read and draw it above (roomPutOlder): when the server names
 * one, none is on its way and the last did not fail (Try again clears that), and the room is shown.
 */
async function roomReadBack() {
  const r = roomReach;
  if (!r || r.loading || r.failed || !(r.older > 0) || !roomShown(r.channel)) return;
  r.loading = true;
  roomTopRender();
  const page = await roomRead('messages', r.channel, { limit: ROOM_OLDER_PAGE, before: r.older });
  if (roomReach !== r || !roomShown(r.channel)) return; // another room opened meanwhile
  r.loading = false;
  if (!page || !Array.isArray(page.messages)) {
    r.failed = true;
    roomTopRender();
    return;
  }
  // No `older` in an answer to `before` (a server that ignored it): read no further.
  r.older = typeof page.older === 'number' ? page.older : 0;
  // Everything this changes is above the line the reader is looking at (the page, and the top's
  // words): the list scrolls down by exactly what it added, so that line stays where it was.
  const list = document.getElementById('messages');
  const wasHeight = list ? list.scrollHeight : 0;
  const wasTop = list ? list.scrollTop : 0;
  roomPutOlder(page.messages);
  roomTopRender();
  if (list) list.scrollTop = wasTop + (list.scrollHeight - wasHeight);
  roomFillScreen();
}

/**
 * A page read back (oldest first), drawn above the lines shown and under the top of the list: each
 * line once (app.js seenTimestamps), drawn among its own page's rows (app.js messagesTarget) so its
 * sender grouping and its dates are its page's, with the reactions this room's read holds for it;
 * the first date the list showed goes when the page ends on the same date. Its stripes (app.js
 * getStripeClass, which change with the poster) are its own, lined up with the first line shown, and
 * the stripe the next live line takes is left as it was. (roomReadBack keeps the reader's place.)
 */
function roomPutOlder(messages) {
  const list = document.getElementById('messages');
  if (!list) return;
  const fresh = messages.filter((m) => !seenTimestamps.has(roomRowKey(m)));
  if (!fresh.length) return;
  const holder = document.createElement('div');
  let lastDate = '';
  const liveAuthor = _lastMsgAuthor;
  const liveStripe = _msgStripe;
  resetMsgStripe();
  messagesTarget = holder;
  try {
    for (const msg of fresh) {
      const date = new Date(msg.timestamp).toLocaleDateString();
      if (date !== lastDate) {
        addDateSeparator(date);
        lastDate = date;
      }
      seenTimestamps.add(roomRowKey(msg));
      roomDrawLine(msg);
    }
  } finally {
    messagesTarget = null;
    _lastMsgAuthor = liveAuthor;
    _msgStripe = liveStripe;
  }
  const top = document.getElementById('history-top');
  roomLineUpStripes(holder, list, top);
  const first = top && top.parentNode === list ? top.nextElementSibling : list.firstElementChild;
  if (first && first.className === 'date-separator' && first.textContent === lastDate) first.remove();
  const firstNow = top && top.parentNode === list ? top.nextElementSibling : list.firstElementChild;
  for (const el of Array.from(holder.children)) list.insertBefore(el, firstNow);
  // Their reactions, from the room's read (chat-messages.js loadReactionsForChannel).
  if (typeof messageReactions !== 'undefined' && typeof renderReactions === 'function') {
    for (const msg of fresh) if (messageReactions[roomRowKey(msg)]) renderReactions(msg.from, msg.timestamp);
  }
  if (window.hosEmoji) hosEmoji.parse(list);
}

/**
 * A page drawn from a fresh stripe (roomPutOlder) meets the first line shown: the same poster on
 * both sides of the seam shares a stripe, a different one does not. When it does not hold, every
 * line of the page takes the other stripe.
 */
function roomLineUpStripes(holder, list, top) {
  const isLine = (el) => el && el.classList && el.classList.contains('message');
  const fresh = Array.from(holder.children).filter(isLine);
  const last = fresh[fresh.length - 1];
  const kids = Array.from(list.children).filter((el) => el !== top);
  const first = kids.find(isLine);
  if (!last || !first) return;
  const samePoster = (last.dataset.from || '') === (first.dataset.from || '');
  const sameStripe = last.classList.contains('msg-stripe-a') === first.classList.contains('msg-stripe-a');
  if (samePoster === sameStripe) return;
  for (const el of fresh) {
    const a = el.classList.contains('msg-stripe-a');
    el.classList.remove(a ? 'msg-stripe-a' : 'msg-stripe-b');
    el.classList.add(a ? 'msg-stripe-b' : 'msg-stripe-a');
  }
}

/**
 * The top of the list (its own element, first in it): a page on its way, one that failed (with Try
 * again), or the room's first post reached; empty and hidden while more can be read and none is
 * asked for yet, and gone for a room not read back here.
 */
function roomTopRender() {
  const list = document.getElementById('messages');
  if (!list) return;
  let top = document.getElementById('history-top');
  const r = roomReach;
  if (!r || !roomShown(r.channel)) {
    if (top && typeof top.remove === 'function') top.remove();
    return;
  }
  if (!top || top.parentNode !== list) {
    top = document.createElement('div');
    top.id = 'history-top';
    top.className = 'history-top';
    list.insertBefore(top, list.firstChild);
  }
  top.textContent = '';
  if (r.open) {
    // The room's newest read failed (roomOpenFailed): why, and Try again unless it waits its turn.
    const words = document.createElement('span');
    words.textContent = r.open.busy
      ? i18n.t('chat.room_read_busy', { seconds: r.open.seconds })
      : i18n.t('chat.room_read_failed') + (r.open.why ? ' ' + r.open.why : '') + ' ';
    top.appendChild(words);
    if (!r.open.busy) {
      const again = document.createElement('button');
      again.type = 'button';
      again.className = 'history-top-retry';
      again.textContent = i18n.t('chat.room_read_retry');
      i18n.hint(again, 'chat.room_read_retry_hint');
      again.addEventListener('click', () => loadRoomReads(r.channel));
      top.appendChild(again);
    }
  } else if (r.loading) {
    top.textContent = i18n.t('chat.older_loading');
  } else if (r.failed) {
    const words = document.createElement('span');
    words.textContent = i18n.t('chat.older_failed') + ' ';
    const again = document.createElement('button');
    again.type = 'button';
    again.className = 'history-top-retry';
    again.textContent = i18n.t('chat.older_retry');
    i18n.hint(again, 'chat.older_retry_hint');
    again.addEventListener('click', () => {
      r.failed = false;
      roomReadBack();
    });
    top.appendChild(words);
    top.appendChild(again);
  } else if (r.older === 0) {
    top.textContent = i18n.t('chat.older_start', { channel: r.channel });
  }
  top.hidden = !r.open && !r.loading && !r.failed && r.older !== 0;
}

/** One read for the catch-up, as JSON, or null when it failed (what is shown of it stays). */
async function roomRead(what, channel, params) {
  try {
    const resp = await chatRead(what, channel, params);
    return resp && resp.ok !== false ? await resp.json() : null;
  } catch (e) {
    console.warn('Room read failed (' + what + '):', e);
    return null;
  }
}

/**
 * Read the open room again and take what comes into what is shown (the top of this file): on the
 * relay's `resync`, and on each new socket after the first. Nothing for a direct message, a group
 * or the scratch pad, whose history lives in this browser. One read at a time: a second ask while
 * one is out reads again once it is done, since the first may have been answered before the skip.
 */
async function catchUpRoom() {
  const channel = activeChannel;
  if (!channel || !roomShown(channel)) return;
  if (roomCatchUp && roomCatchUp.channel === channel) { roomCatchUp.again = true; return; }
  const run = { channel, held: [], again: false };
  roomCatchUp = run;
  const [page, reactions, pins] = await Promise.all([
    roomRead('messages', channel, { limit: ROOM_PAGE }),
    roomRead('reactions', channel, { limit: ROOM_REACTIONS }),
    roomRead('pins', channel),
  ]);
  if (roomCatchUp !== run) return; // another room opened meanwhile: its own read draws it
  try {
    if (roomShown(channel)) {
      if (page && Array.isArray(page.messages)) takeRoomPage(page.messages);
      if (reactions && Array.isArray(reactions.reactions) && typeof takeRoomReactions === 'function') takeRoomReactions(reactions.reactions, ROOM_REACTIONS);
      if (pins && Array.isArray(pins.pins)) { currentPins = pins.pins; renderPins(); }
    }
  } catch (e) {
    // Never left holding the live lines: they are handled below whatever happened here.
    console.warn('Room catch-up failed:', e);
  }
  // The live lines that waited, in the order they came: each drawn once (the read may have had it).
  roomCatchUp = null;
  for (const msg of run.held) await handleMessage(msg);
  if (run.again) await catchUpRoom();
}

/**
 * The lines of a room read (oldest first, the server's order), taken into the open room (the top
 * of this file, THE MERGE and A GAP). Returns how many were drawn.
 */
function takeRoomPage(messages) {
  // A blocked key's line is never drawn (addChatMessage), so it says nothing of a gap.
  const first = messages.find((m) => !isBlockedKey(m.from));
  if (messages.length >= ROOM_PAGE && first && !seenTimestamps.has(roomRowKey(first)) && roomShownBefore(Number(first.timestamp))) {
    appLine('chat.room_gap', { count: ROOM_PAGE });
  }
  let drawn = 0;
  for (const msg of messages) {
    const key = roomRowKey(msg);
    if (seenTimestamps.has(key)) {
      // My own line in the server's history: it was posted.
      if (msg.from === myKey) markLineSent(msg.timestamp);
      roomTakeEdit(msg);
      continue;
    }
    seenTimestamps.add(key);
    roomDrawLine(msg);
    if (!isBlockedKey(msg.from)) drawn++;
  }
  return drawn;
}

/**
 * Whether a line someone posted is shown older than `ts` (A GAP): a key in seenTimestamps older
 * than it, never a line of mine still waiting for the server (it has not been posted at all).
 */
function roomShownBefore(ts) {
  for (const key of seenTimestamps) {
    const at = key.lastIndexOf(':');
    const t = Number(key.slice(at + 1));
    if (!(t < ts)) continue;
    if (key.slice(0, at) === myKey && pendingLines.has(String(t))) continue;
    return true;
  }
  return false;
}

/** My lines this room's server has not taken yet stand under what it has (chat-outbox.js). */
function roomDrawWaiting() {
  if (!window.hosOutbox || !roomShown(activeChannel)) return;
  for (const l of hosOutbox.waitingIn(activeChannel)) {
    if (!seenTimestamps.has(myKey + ':' + l.ts)) {
      seenTimestamps.add(myKey + ':' + l.ts);
      addChatMessage(myName, l.msg.content, l.ts, myKey, false, !!l.msg.pq_signature, l.msg.reply_to || null, null);
    }
    pendingLines.set(String(l.ts), l.msg.content);
    if (l.late) markLineNotSent(l.ts, '');
  }
  hosOutbox.sayWhen(Date.now());
}

/** A line shown whose words changed on the server takes them (an edit skipped), never one being edited. */
function roomTakeEdit(msg) {
  const row = document.querySelector('.message[data-from="' + msg.from + '"][data-timestamp="' + msg.timestamp + '"]');
  if (!row || typeof drawnWordsOf !== 'function') return;
  const was = drawnWordsOf(row);
  if (typeof was !== 'string' || was === msg.content || typeof msg.content !== 'string') return;
  if (row.querySelector('.edit-area')) return;
  applyEditToDOM(msg.from, msg.timestamp, msg.content);
}
