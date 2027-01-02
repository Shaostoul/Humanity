// BEFORE SOMEBODY DOWNLOADS THE APP they read what they can do with it right away, and that the shared world opens with a small
// group first, with the way to ask (2027-01-01): on the front page, the Download page and the Game page, in the same words
// (line.right_away, line.small_group, line.how_to_ask), and on the app's own Game page (src/gui/world_line.rs `draw_small_group`).
//
// The words stand in the pages themselves. What depends on this server is marked data-small-group and goes where its shared
// world is open to everybody, or where it has none (/api/server-info, world_verified_only). No answer: the words stay.
// The Game page asks that address by itself and calls `show`; a page that does not has data-ask on this script's tag.
(function () {
  'use strict';

  /** `info`: what the server says of itself, or null when it did not answer. */
  function show(info) {
    for (const words of document.querySelectorAll('[data-small-group]')) words.hidden = !!info && info.world_verified_only === false;
  }

  window.HosSmallGroup = { show: show };
  if (document.currentScript && document.currentScript.hasAttribute('data-ask')) {
    fetch('/api/server-info').then(function (r) { return r.ok ? r.json() : null; }).then(show).catch(function () { /* the words stay */ });
  }
})();
