/* THE NEEDLE THAT POINTS HOME, on the website's Maps page (docs/design/home-needle.md, rung 1): while Earth, or Sol among the stars,
   is out of the picture, a small button at the map's edge points to it. The app's: src/gui/pages/maps/home_needle.rs. */
(function (root) {
  'use strict';

  /** Where the needle's middle stands on a map w by h, and its turn in radians (0 points right), for a place at x, y. Null while
   *  the place is in the picture. pads: the room left free at each side; half: half the needle's own width and height. */
  function place(w, h, x, y, pads, half) {
    if (x >= 0 && x <= w && y >= 0 && y <= h) return null;
    var dx = x - w / 2, dy = y - h / 2, far = Math.hypot(dx, dy);
    if (!(far > 0) || !isFinite(far)) return null;
    dx /= far; dy /= far;
    var left = pads.left + half[0], right = Math.max(left, w - pads.right - half[0]);
    var top = pads.top + half[1], bottom = Math.max(top, h - pads.bottom - half[1]);
    // Out from the middle of the room as far as it goes.
    var mx = (left + right) / 2, my = (top + bottom) / 2;
    var out = Math.min((right - left) / 2 / Math.max(Math.abs(dx), 1e-6), (bottom - top) / 2 / Math.max(Math.abs(dy), 1e-6));
    return { left: mx + dx * out, top: my + dy * out, angle: Math.atan2(dy, dx) };
  }

  /** What it says: the name, and among the stars how far it is and how long light takes. word: a key's words. */
  function words(name, lightYears, word) {
    if (lightYears == null) return name;
    var n = lightYears >= 10 ? lightYears.toFixed(0) : lightYears.toFixed(1);
    return name + ': ' + word('maps.needle.light_years', { n: n }) + ', ' + word('maps.needle.light_ages', { n: n });
  }

  var api = { place: place, words: words, LY_PER_PC: 3.261563777 };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  root.HosHomeNeedle = api;
})(typeof window !== 'undefined' ? window : globalThis);
