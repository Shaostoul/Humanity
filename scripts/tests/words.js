// The app's words for a test page: i18n.js's t, has and hint over the real data/i18n/en.json, so a
// stand-in page says what the website says. No page of ours loads its scripts without them.
'use strict';
const fs = require('node:fs');
const path = require('node:path');

const EN = JSON.parse(fs.readFileSync(path.join(__dirname, '..', '..', 'data', 'i18n', 'en.json'), 'utf8'));
const find = (key) => String(key).split('.').reduce((o, p) => (o && typeof o === 'object' ? o[p] : undefined), EN);

module.exports = {
  t: (key, vars) => (typeof find(key) === 'string' ? find(key).replace(/\{\{(\w+)\}\}/g, (m, v) => (vars && v in vars ? String(vars[v]) : m)) : key),
  has: (key) => typeof find(key) === 'string',
  fill(el, key) { el.textContent = module.exports.t(key).replace(/\[\[|\]\]/g, ''); },
  hint(el, key) { if (el && el.setAttribute) el.setAttribute('data-i18n-tip', key); },
};
