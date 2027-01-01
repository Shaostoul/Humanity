/* THE FLEET'S WAY on the website's Maps page (docs/design/home-needle.md, rung 2): the stops between its jumps to the next star and
   where it is, from data/fleet/voyage.json. The app's: src/gui/pages/maps/voyage.rs. */
(function (root) {
  'use strict';

  /** The places on the way, {at: [x, y, z] in light years, star: the file's row, or null for a stop between two stars}; here: the
   *  number of the one the fleet is at. Null when the file names a star `find` does not know. */
  function route(voyage, find) {
    var jump = Math.max(0.1, voyage.jump_ly), places = [];
    for (var i = 0; i < voyage.way.length; i++) {
      var star = voyage.way[i], at = star.star === 'Sol' ? [0, 0, 0] : find(star);
      if (!at) return null;
      if (places.length) {
        var from = places[places.length - 1].at, far = away(from, at);
        var jumps = Math.min(500, Math.max(1, Math.ceil(far / jump - 1e-6)));
        for (var k = 1; k < jumps; k++) places.push({ at: along(from, at, (k * jump) / far), star: null });
      }
      places.push({ at: at, star: star });
    }
    return places.length ? { places: places, here: Math.min(voyage.jumps_made, places.length - 1), stopDays: voyage.stop_days } : null;
  }

  function away(a, b) { return Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]); }
  function along(a, b, f) { return a.map(function (v, i) { return v + (b[i] - v) * f; }); }

  /** Which stop since the last star place i is. */
  function stopNumber(r, i) {
    var n = 0;
    while (i >= 0 && !r.places[i].star) { n++; i--; }
    return n;
  }

  /** Where the fleet is and how far it is to the next star, in two lines. word: a key's words. */
  function words(r, word) {
    var here = r.places[r.here], far = away(here.at, [0, 0, 0]).toFixed(1);
    var name = function (s) { return s.also ? word('common.aside', { words: s.star, aside: s.also }) : s.star; };
    var at = !here.star ? word('maps.voyage.at_stop', { n: stopNumber(r, r.here), ly: far })
      : here.star.star === 'Sol' ? word('maps.voyage.at_earth') : word('maps.voyage.at_star', { star: name(here.star), ly: far });
    for (var i = r.here + 1; i < r.places.length; i++) {
      if (!r.places[i].star) continue;
      // At a star the drive is charged when the fleet leaves; at a stop it charges there first.
      var jumps = i - r.here, stops = jumps - (here.star ? 1 : 0);
      return [at, word('maps.voyage.next', {
        star: name(r.places[i].star), ly: away(here.at, r.places[i].at).toFixed(1), jumps: jumps, days: (stops * r.stopDays).toFixed(0),
      })];
    }
    return [at];
  }

  var api = { route: route, words: words, stopNumber: stopNumber };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  root.HosFleetVoyage = api;
})(typeof window !== 'undefined' ? window : globalThis);
