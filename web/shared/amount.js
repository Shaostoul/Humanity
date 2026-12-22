/* shared/amount.js: how much of a game item there is, said the way a person says it. The website's
 * copy of crates/humanity-core/src/amount.rs, which has the whole rule and its reasons
 * (docs/design/ore-to-parts.md, section 3).
 *
 * An item id that ends in `_g` is a material counted in grams (`steel_beads_g`); every other item is
 * counted each. So `badge('steel_beads_g', 850)` is "850 g" and `badge('hammer_0', 3)` is "x3".
 *
 * Loaded by the pages that draw the game's items: Avatar, Your home, Colony and Play's Market.
 * Held to the desktop's own words by scripts/tests/amount-web.test.js, which reads the examples out of
 * amount.rs's tests.
 */
(function (root) {
  'use strict';

  function inGrams(id) { return /_g$/.test(id || ''); }

  // A whole number with its thousands marked: 1,250.
  function grouped(n) { return String(Math.round(n)).replace(/\B(?=(\d{3})+$)/g, ','); }

  /** Grams as people say them: "14 mg", "4.2 g", "850 g", "3.2 kg", "46 kg", "3.1 t". */
  function massWords(grams) {
    function say(n, unit) {
      var tenths = Math.round(n * 10) / 10;
      return (tenths < 10 && tenths % 1 !== 0 ? tenths.toFixed(1) : grouped(n)) + ' ' + unit;
    }
    var g = Math.abs(grams);
    var words = g === 0 ? '0 g' : g < 0.95 ? say(g * 1e3, 'mg') : g < 999.5 ? say(g, 'g') : g < 999500 ? say(g / 1e3, 'kg') : say(g / 1e6, 't');
    return grams < 0 ? '-' + words : words;
  }

  // A count in the reader's language: some put a word after the number (Chinese: "3 个").
  function counted(words) { return root.i18n ? root.i18n.t('common.counted', { n: words }) : words; }

  /** An amount of an item on its own: "850 g" or "3". */
  function amount(id, n) { return inGrams(id) ? massWords(n) : counted(grouped(n)); }

  /** An amount beside the item's name: "850 g" or "x3". */
  function badge(id, n) { return inGrams(id) ? massWords(n) : 'x' + grouped(n); }

  /** The same for an amount that may hold a part of one: "4 g", "x0.17" (a batch of the refinery). */
  function badgePart(id, n) {
    if (inGrams(id)) return massWords(n);
    var hundredths = Math.round(Math.max(n, 0) * 100) / 100;
    return hundredths % 1 === 0 ? badge(id, hundredths) : 'x' + hundredths;
  }

  var api = { inGrams: inGrams, massWords: massWords, amount: amount, badge: badge, badgePart: badgePart };
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.Amount = api;
})(typeof window !== 'undefined' ? window : globalThis);
