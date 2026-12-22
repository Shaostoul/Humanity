// The website's Settings, Server Info: its four figures come from what the server really sends (BUG-646).
// The page asked GET /api/stats for `online`, `registered` and `uptime`, which it has never sent, so three
// of the four stayed "-" for ever.
//
// Run: node --test scripts/tests/settings-server-info-web.test.js

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const read = (...p) => fs.readFileSync(path.join(...p), 'utf8').replace(/\r\n/g, '\n');
const APP = read(WEB, 'pages', 'settings-app.js'), HTML = read(WEB, 'pages', 'settings.html');
const EN = JSON.parse(read(ROOT, 'data', 'i18n', 'en.json'));
const t = (key, vars) => key.split('.').reduce((o, k) => o[k], EN).replace(/\{\{(\w+)\}\}/g, (_, k) => vars[k]);

/** settings-app.js's serverFigures, run on its own. */
function figures(info, health) {
  const start = APP.indexOf('function serverFigures(');
  assert.ok(start > 0, 'settings-app.js has serverFigures');
  const ctx = vm.createContext({ window: { i18n: { t } }, info, health });
  return { ...vm.runInContext(APP.slice(start, APP.indexOf('\n}\n', start) + 3) + ';serverFigures(info, health)', ctx) };
}

// Seen red 2026-12-22 with `member_count` misspelled, and on the page before it (HOS_WEB_DIR).
test('each figure is one the server sends, and has its card', () => {
  const sent = { users_online: 3, member_count: 12, version: 'abc1234-1' };
  const shown = figures(sent, { uptime_seconds: 3441 });
  assert.deepEqual(shown, { 'ki-info-connected': '3', 'ki-info-directory': '12', 'ki-info-version': 'abc1234-1', 'ki-info-uptime': '57m 21s' });
  for (const id of Object.keys(shown)) assert.ok(HTML.includes(`id="${id}">-</div>`), 'the page has ' + id);
  const answer = read(ROOT, 'src', 'relay', 'api.rs').match(/pub struct ServerInfoResponse \{[\s\S]*?\n\}/)[0];
  for (const field of Object.keys(sent)) assert.match(answer, new RegExp(`pub ${field}:`), '/api/server-info sends ' + field);
  assert.match(read(ROOT, 'src', 'relay', 'mod.rs'), /"uptime_seconds": uptime/, '/health sends uptime_seconds');
});

test('a long run is in days, and what the server did not say keeps its dash', () => {
  assert.equal(figures(null, { uptime_seconds: 2 * 86400 + 3 * 3600 + 4 * 60 })['ki-info-uptime'], '2d 3h 4m');
  assert.equal(figures(null, { uptime_seconds: 3 * 3600 + 60 })['ki-info-uptime'], '3h 1m');
  assert.deepEqual(figures(null, null), {});
  assert.deepEqual(figures({ error: 'no' }, {}), {});
});

// The public count leaves out members who did not choose to be listed (BUG-241), so it is not "Registered".
test("the counts are named as the People page names them", () => {
  assert.match(HTML, /id="ki-info-connected">-<\/div><div class="stat-label" data-i18n="people\.count_connected"/);
  assert.match(HTML, /id="ki-info-directory">-<\/div><div class="stat-label" data-i18n="people\.count_directory"/);
});
