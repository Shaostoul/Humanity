// ── chat-keep-time.js ─────────────────────────────────────────────────────
// Lines whose time is up leave the screen (2026-12-24, docs/design/chat-channels.md section 9). The
// server deletes a room's messages by the room's keep time and says which (`messages_expired`);
// nothing is counted down here, since this device's clock may be wrong. The desktop app's twin is
// src/gui/pages/chat/keep_time.rs. Another room's lines are read afresh when it is opened.

/**
 * Take the lines of the room shown that were sent before `msg.before` off the screen. `msg.channel`
 * '' is every room without a time of its own. A pinned line stays, as it does on the server.
 */
function takeOffExpired(msg) {
  const before = Number(msg.before);
  const room = typeof activeDmPartner !== 'undefined' && activeDmPartner ? null : channelList.find((c) => c.id === activeChannel);
  const named = room && (msg.channel === '' ? typeof room.keep_minutes !== 'number' : msg.channel === room.id);
  if (!named || !before || window.activeP2pGroup) return;
  const pinned = new Set((currentPins || []).map((p) => Number(p.original_timestamp)));
  let head = null; // the line of this group that shows the writer's name
  let gone = false; // whether the line just above was taken off
  for (const el of document.querySelectorAll('#messages .message[data-timestamp]')) {
    const at = Number(el.dataset.timestamp);
    const grouped = el.classList.contains('continuation');
    if (!grouped) head = el;
    if (at < before && !pinned.has(at)) {
      el.remove();
      gone = true;
      continue;
    }
    if (grouped && gone && head) {
      takeName(head, el);
      head = el;
    }
    gone = false;
  }
  // A day with nothing left under it.
  for (const day of document.querySelectorAll('#messages .date-separator')) {
    const next = day.nextElementSibling;
    if (next && next.className === 'date-separator') day.remove();
  }
}

/** `to` was grouped under `from`, which is gone: it shows the writer's picture and name itself now,
 *  and a press on the name opens their menu for this line. */
function takeName(from, to) {
  to.classList.remove('continuation');
  const picture = from.querySelector('.msg-gutter');
  const gutter = to.querySelector('.msg-gutter');
  if (picture && gutter) gutter.replaceChildren(...Array.from(picture.childNodes).map((n) => n.cloneNode(true)));
  const meta = from.querySelector('.meta');
  const main = to.querySelector('.msg-main');
  if (!meta || !main) return;
  const mine = meta.cloneNode(true);
  main.insertBefore(mine, main.firstChild);
  const author = mine.querySelector('.author');
  if (!author || typeof showUserContextMenu !== 'function') return;
  author.addEventListener('click', (e) => {
    e.stopPropagation();
    const text = typeof threadParentWords !== 'undefined' ? threadParentWords.get(to) : '';
    showUserContextMenu(e, author.dataset.username || author.textContent, to.dataset.from, { timestamp: Number(to.dataset.timestamp), text: text || '', group: false, groupId: '', groupName: '' });
  });
}
