// A name that cannot be used just now (`name_held`, 2026-11-29, the fifth critic's review): the
// website shows the server's words on the sign-in screen, KEEPS its saved name and does not redial by
// itself, so the person chooses; `name_taken` (a name someone else holds) still forgets the name.
// The relay's half (which reason sends which frame) is src/relay/handlers/name_held_tests.rs; the
// desktop's, src/engine/frame_ws_poll.rs name_held_tests.
//
// Run: node --test scripts/tests/name-held-web.test.js   (in `just rig-tests`)
//
// Seen red 2026-11-29 against app.js without a name_held case: "app.js handles name_held" failed.

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, '..', '..', 'web');
const app = fs.readFileSync(path.join(WEB, 'chat', 'app.js'), 'utf8').replace(/\r\n/g, '\n');

/** The body of `case '<type>': {` up to its `break;`. */
function caseBody(type) {
  const at = app.indexOf("case '" + type + "': {");
  if (at < 0) return null;
  return app.slice(at, app.indexOf('break;', at));
}

test('name_held keeps the saved name and waits for the person; name_taken forgets it', () => {
  const held = caseBody('name_held');
  assert.ok(held, 'app.js handles name_held');
  assert.ok(!held.includes("removeItem('humanity_name')"), 'the saved name is kept');
  assert.ok(held.includes('clearTimeout(reconnectTimer)') && held.includes('ws.onclose = null'), 'nothing redials by itself');
  assert.ok(held.includes('msg.message') && held.includes("getElementById('login-error')"), "the server's words on the sign-in screen");
  assert.ok(held.includes("i18n.t('chat.name_held_status')"), 'the status line by key');
  assert.ok(caseBody('name_taken').includes("removeItem('humanity_name')"), 'name_taken still forgets the name');
});
