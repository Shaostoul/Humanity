// The desktop app's Rust with its words put back (2026-12-22): since every word moved to
// data/i18n/en.json, its code says `t("maps.view_planet")` where a test that holds the website to the
// app wants "Planet". Each `t("key")` whose key the word file has becomes the English in quotes, and
// `tf("key", …)` its English with the {{names}} as written.
'use strict';
const fs = require('node:fs');
const path = require('node:path');

const EN = JSON.parse(fs.readFileSync(path.join(__dirname, '..', '..', 'data', 'i18n', 'en.json'), 'utf8'));

/** The English of a key, or undefined. */
const english = (key) => key.split('.').reduce((o, k) => (o && typeof o === 'object' ? o[k] : undefined), EN);

/** `rust` with the words in place of their keys. */
function withWords(rust) {
  return rust.replace(/(?:humanity_core::)?(?:i18n::)?\bt(f?)\(\s*"([a-z0-9_]+(?:\.[a-z0-9_]+)+)"(\)?)/g, (all, f, key, end) => {
    const w = english(key);
    return typeof w !== 'string' ? all : f ? 'tf(' + JSON.stringify(w) + end : end ? JSON.stringify(w) : all;
  });
}

module.exports = { english, withWords };
