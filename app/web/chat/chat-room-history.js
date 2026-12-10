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
// A GAP LONGER THAN ONE READ is said, never silent. One read brings the newest ROOM_PAGE lines,
// and the server has no way to ask for the lines before them. When the read is full, its oldest
// line was not shown, and a line older than it was, the lines between were missed and cannot be
// fetched: a line in the app's own voice (`chat.room_gap`) stands where they are missing.
//
// Run by app.js: handleMessage's `resync` and first `peer_list` on a new socket call catchUpRoom,
// its `chat` case asks roomHoldLive first, and switchChannel calls roomCatchUpCancel.
// Tested by scripts/tests/room-resync-web.test.js.

/** How many of a room's newest lines one read brings: the read app.js loadHistory makes. */
const ROOM_PAGE = 100;

/** How many of a room's reactions one read asks for (chat-messages.js loadReactionsForChannel). */
const ROOM_REACTIONS = 500;

/**
 * The catch-up read on its way: the room it reads, the live lines held until it is drawn, and
 * whether another was asked for meanwhile (a second `resync` while the first read was out).
 */
let roomCatchUp = null;

/** A room line's key in app.js seenTimestamps: who wrote it and when (the `chat` case's key). */
function roomRowKey(msg) {
  return msg.from + ':' + msg.timestamp;
}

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

/** Another room opened (switchChannel): a catch-up read on its way is for a room no longer shown. */
function roomCatchUpCancel() {
  roomCatchUp = null;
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
      if (pins && Array.isArray(pins.pins)) { currentPins = pins.pins; renderPinBar(); }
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
    addChatMessage(
      resolveSenderName(msg.from_name, msg.from), msg.content, msg.timestamp, msg.from,
      true, false, msg.reply_to || null, msg.thread_count || null, false, msg.message_id || null
    );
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

/** A line shown whose words changed on the server takes them (an edit skipped), never one being edited. */
function roomTakeEdit(msg) {
  const row = document.querySelector('.message[data-from="' + msg.from + '"][data-timestamp="' + msg.timestamp + '"]');
  if (!row || typeof drawnWordsOf !== 'function') return;
  const was = drawnWordsOf(row);
  if (typeof was !== 'string' || was === msg.content || typeof msg.content !== 'string') return;
  if (row.querySelector('.edit-area')) return;
  applyEditToDOM(msg.from, msg.timestamp, msg.content);
}
