// The headings rooms stand under in the list of rooms (2026-12-24, docs/design/chat-channels.md
// section 10): "The ship" over the ship's, the rings' and the towns' own rooms. A heading is a room's
// own setting (`heading` in the channel list), not a thing of its own. The twin of the desktop app's
// src/gui/pages/chat/headings.rs; used by the chat, its read-only view and their tests.
(function () {
  'use strict';

  const of = (room) => String((room && room.heading) || '');

  /** The rooms in the order they are drawn: the ones without a heading first, then each heading's
   *  together, in the order the headings come in `rooms` (the server's list). Answers
   *  [{ room, heading }], `heading` only where it is drawn above the room. `shown` leaves rooms out,
   *  so a heading never stands over nothing. */
  function grouped(rooms, shown) {
    const list = rooms || [];
    const headings = [...new Set([''].concat(list.map(of)))];
    const out = [];
    for (const heading of headings) {
      let above = heading;
      for (const room of list) {
        if (of(room) !== heading || (shown && !shown(room))) continue;
        out.push({ room: room, heading: above });
        above = '';
      }
    }
    return out;
  }

  /** A heading in the reader's language while it is one we give, else as its admin wrote it. */
  function words(heading) {
    const ours = ((window.HOS_I18N_EN || {}).chat || {}).room_heading || {};
    const key = Object.keys(ours).find((k) => ours[k] === heading);
    return key && window.i18n ? window.i18n.t('chat.room_heading.' + key) : String(heading || '');
  }

  const api = { grouped: grouped, words: words };
  if (typeof window !== 'undefined') window.HosRoomHeadings = api;
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
})();
