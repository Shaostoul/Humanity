// BEFORE SOMEBODY DOWNLOADS THE APP they read what they can do with it right away, and who may come into the shared world of this
// server (2027-01-01): on the front page, the Download page and the Game page, in the same words, and on the app's own Game page
// (src/gui/world_line.rs `draw_who_may_enter`).
//
// The words stand in the pages themselves, once for each answer that has any, marked data-world-for. The server says which one
// holds (/api/server-info, `world_for`): "verified", "visitors" or "nobody"; "everybody", and a server without a shared world,
// have none. No answer: the pages stay as they are written, for verified people only.
// The Game page asks that address by itself and calls `show`; a page that does not has data-ask on this script's tag.
(function () {
  'use strict';

  /** `info`: what the server says of itself, or null when it did not answer. */
  function show(info) {
    if (!info) return;
    for (const words of document.querySelectorAll('[data-world-for]')) words.hidden = words.dataset.worldFor !== info.world_for;
  }

  window.HosWorldFor = { show: show };
  if (document.currentScript && document.currentScript.hasAttribute('data-ask')) {
    fetch('/api/server-info').then(function (r) { return r.ok ? r.json() : null; }).then(show).catch(function () { /* the words stay */ });
  }
})();
