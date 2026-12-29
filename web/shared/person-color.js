// The colour of each person's name and picture on the website (2026-12-25). The operator, of #global: "I feel
// like we should make the user names different color from the text. Even the unverified/verified."
//
// WHICH COLOUR somebody has comes from their key, by the id a server's list of members has them under
// (/shared/add-link.js idOfKey), so it is the same in the list, on their words and in the desktop app
// (crates/humanity-protocol/src/did.rs `hue_of`; both are held to scripts/tests/fixtures/person-colors-v1.json).
// A new name keeps it, and somebody under a name like another's has another one. It helps the eye and proves
// nothing: there are 360 of them.
//
// HOW it is drawn is the theme's (/shared/theme-values.js `people`): --person-strength, --person-light for a
// picture, and --person-name-light for a name, which is worked out so that it reads on the page. So a style only
// carries the hue, and another theme shows at once. A browser too old for oklch() draws the name in the words' ink.
//
//   HosPersonColor.hueOf(text)          the hue of an id, 0 to 359
//   HosPersonColor.hueOfKey(key)        the hue of a key, or null for none and for a bot, which keeps its own ink
//   HosPersonColor.hueOfLine(key, name, server)   of a line in a room; one from another server has no key of its
//                                       writer's, so it goes by that server's key and the name it shows
//   HosPersonColor.ink(hue, where)      the colour of a name; where 'dm' on the rows of the direct messages, 'away'
//                                       for somebody who is offline, 'picture' that of their picture
//   HosPersonColor.style(hue, where)    the same as a style attribute with a space before it, or ''; a picture's is
//                                       its ground, which shows through the cells app.js generateIdenticon leaves open
(function (root) {
  'use strict';

  /** FNV-1a, 32 bits, over the text's bytes (did.rs hue_of). */
  function hueOf(text) {
    let h = 0x811c9dc5;
    for (const b of new TextEncoder().encode(String(text))) h = Math.imul(h ^ b, 0x01000193) >>> 0;
    return h % 360;
  }

  const known = new Map(); // a key's hue never changes, and hashing a key's 1,952 bytes for each line is slow here
  function hueOfKey(key) {
    if (!key || /^(bot_|fed:|__)/.test(key)) return null; // a bot, a line from another server, the page's own words
    if (!known.has(key)) known.set(key, hueOf(root.HosAddLink.idOfKey(key, root.HosBlake3.hash)));
    return known.get(key);
  }

  function hueOfLine(key, name, server) {
    const from = /^fed:(.*)$/.exec(key || '');
    return from ? hueOf(`fed:${from[1]}:${name} (${server || 'federated'})`) : hueOfKey(key); // i18n-exempt: letters to work a hue out from
  }

  /** How strong the name of somebody offline is beside one who is here (people.rs QUIET). */
  const QUIET = 0.4;
  const LIGHT = { dm: 'var(--person-name-light-dm)', picture: 'var(--person-light)' };
  function ink(hue, where) {
    const full = root.HosTheme.people.FULL * (where === 'away' ? QUIET : 1);
    return `oklch(${LIGHT[where] || 'var(--person-name-light)'} calc(var(--person-strength) * ${+full.toFixed(3)}) ${hue})`;
  }
  function style(hue, where) { return hue === null || hue === undefined ? '' : ` style="${where === 'picture' ? 'background' : 'color'}:${ink(hue, where)}"`; }

  const api = { hueOf, hueOfKey, hueOfLine, ink, style };
  if (typeof module === 'object' && module.exports) module.exports = api;
  root.HosPersonColor = api;
})(typeof window === 'object' ? window : globalThis);
