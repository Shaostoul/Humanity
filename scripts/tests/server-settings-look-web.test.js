// The website's Server settings looks like the app's page (2026-12-22, docs/design/web-native-parity.md,
// rung 4). It was its own page: bold accent titles, four sets of button styles, colours of its own, about 190
// phrases typed in English, and the browser's plain question box before a peer or an address was forgotten.
//
// Run: node --test scripts/tests/server-settings-look-web.test.js
//
// What it proves:
//  1. The frame and controls are the shared ones, with no bold and no colour of its own; every control has
//     a hint by key; each panel is a part the app has for admins, and says the app's words.
//  2. An admin sees the server's numbers and every panel filled; someone else sees why not, and Chat.
//  3. Remove, Pause and Stop keeping ask on the button itself, in the app's words, and send nothing until
//     the answer; Cancel sends nothing.
//  4. An action's form asks for its confirm word and what it needs, and sends what was typed.
//  5. A phone holds the page with everything open.
//
// 2 to 5 run the page in a headless browser against stand-in answers and skip, saying so, where there is
// none. CI has one. HOS_WEB_DIR points 1 at another copy of web/ (used to see it red).

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const read = (...p) => fs.readFileSync(path.join(...p), 'utf8').replace(/\r\n/g, '\n');
const EN = JSON.parse(read(ROOT, 'data', 'i18n', 'en.json'));

test("the frame and the controls are the shared ones, with the app's parts and words", () => {
  const html = read(WEB, 'pages', 'server-settings.html');
  const css = (html.match(/<style>([\s\S]*?)<\/style>/) || [, ''])[1].replace(/\/\*[\s\S]*?\*\//g, '');
  assert.match(html, /class="hos-page column"/, 'the shared page frame');
  assert.doesNotMatch(css, /font-weight:\s*(500|600|700|800|bold)|text-transform/, 'no bold, no capitals');
  assert.doesNotMatch(css, /#[0-9a-f]{3,8}\b(?!-)/i, 'no colour of its own');
  for (const m of html.matchAll(/<(button|input|select|textarea|summary|a) [^>]*>/g)) {
    assert.match(m[0], /data-i18n-tip=/, 'no hint: ' + m[0].slice(0, 90));
    if (m[1] === 'button') assert.match(m[0], /class="hos-button /, 'the shared button: ' + m[0].slice(0, 90));
  }
  // A [data-term] is a glossary word inside a keyed line.
  assert.doesNotMatch(html.replace(/<(script|style)[\s\S]*?<\/\1>|<!--[\s\S]*?-->|<title[^>]*>/g, ''), /<(h1|h2|h3|p|li|th|summary|span|button)(?![^>]*data-(?:i18n|term))[^>]*>[^<\s]/, 'words by key');
  // Each panel is a part the app has for admins (data/gui/server_settings.json). The app shows them a topic
  // at a time since 2026-12-25; here they stand one under another until this page has its list too.
  const parts = JSON.parse(read(ROOT, 'data', 'gui', 'server_settings.json')).headings.flatMap((h) => h.topics.flatMap((t) => t.parts));
  const panels = { health: 'server_settings.page.health_title', warnings: 'server_settings.alerts.title', flood_more: 'flood.title', line: 'line_admin.title', traffic: 'traffic_admin.title', all_servers: 'all_servers.title', homes: 'homes_admin.title', backups: 'server_settings.page.backups_title',
    channels: 'admin.channels_title', files_page: 'server_settings.page.files_title', linked: 'server_settings.federation.title', actions: 'server_settings.all_actions.title' };
  let onPage = 0;
  for (const [id, key] of Object.entries(panels)) {
    assert.strictEqual((parts.find((p) => p.id === id) || {}).who, 'admin', 'the app has ' + id + ' for admins');
    const w = html.indexOf('<h2 data-i18n="' + key + '"');
    assert.ok(w > onPage, 'the page has ' + key + ' after the one before');
    onPage = w;
  }
  for (const f of ['pages/server-settings-app.js', 'pages/server-settings-console.js', 'pages/backups-admin.js']) {
    assert.doesNotMatch(read(WEB, ...f.split('/')), /\.innerHTML|\bconfirm\(|\balert\(/, f + ': text only, and no box of the browser\'s own');
  }
});

const REGISTRY = {
  categories: [{ id: 'members', label: 'Members', description: 'People.' }, { id: 'system', label: 'System', description: 'The server.' }],
  actions: [
    { id: 'members.verify', category: 'members', label: 'Verify', description: 'A check by the name.', role: 'mod', danger: 'safe', chat: '/verify {name}', inputs: [{ name: 'name', label: 'Name', kind: 'text', required: true }] },
    { id: 'system.wipe', category: 'system', label: 'Wipe a channel', description: 'Deletes its messages.', role: 'admin', danger: 'destructive', confirm_word: 'WIPE', run: 'here', inputs: [{ name: 'count', label: 'How many', kind: 'number', required: true }, { name: 'quiet', label: 'Quietly', kind: 'bool' }] },
  ],
};
/** What the page's requests are answered, and window.__sent, what it asked: [action, inputs, confirm]. */
const MOCK = `(() => {
  const real = window.fetch, sent = window.__sent = [], now = Date.now();
  Object.defineProperty(window, 'getPqSignedAuth', { get: () => async () => ({ key: 'k', timestamp: 1, sig: 's' }), set() {} });
  const alerts = { channels: [{ index: 0, kind: 'telegram', label: 'My phone', enabled: true, address: { set: true, ends: 'ab12' }, chat_id: { set: true, ends: '42' } }, { index: 1, kind: 'discord', label: 'Staff', enabled: false, address: { set: true, host: 'discord.com', ends: '9z' } }] };
  const fed = { own_key: 'ab'.repeat(1952), peers: [{ server_id: 'a', name: 'Alpha', url: 'https://a.example', trust_tier: 2, linked: true, linked_secs: 7200, accord_compliant: true, link: { flow: { state: 'slowed', pauses: 1 }, cursor: { seq: 154 } } }, { server_id: 'b', name: 'Beta', by_key: true, trust_tier: 1, paused: true, status: 'offline' }],
    channels: [{ id: 'global', name: 'global', federated: true }, { id: 'local', name: 'local', federated: false, can_federate: false }] };
  const tier = { sign_ins_per_minute: 6, messages_per_minute: 30 };
  const answers = { 'alerts.list': alerts, 'federation.list': fed,
    'flood.status': { room: { connected: 1034, found: 4100, by: 'memory' }, attack: { on: false, why: 'Nothing unusual in the last five minutes.' }, slots: { newcomers: 2, known: 5, opening: 1, max: 1000, reserved: 200 }, counts: {}, settings: { attack: 'auto', reserved_percent: 20, known_after_days: 30, allowances: { new: tier, member: tier } } },
    'line.status': { other_ship: '0.9.0', asks: { of: 52, first: [{ who: 'a1', name: 'Mia', found: 'X, @humanity', at: Math.floor(now / 1000) - 7200 }, { who: 'b2', name: '', found: '<b>Reddit</b>', at: Math.floor(now / 1000) - 90 }] }, rules: { who: 'verified', people: 200, address_share_percent: 10, friends_share_percent: 0, turn_seconds: 120, kept_minutes: 5, idle_minutes_in_line: 15, idle_minutes_always: 0, staff_go_ahead: true, members_go_ahead: false }, in_world: 200, waiting: 1356, freed: 12, people_now: 104 },
    'homes.status': { rules: { open: false, may_reset: true, map: false, away_days: 30 } },
    'system.servers': { servers: [{ name: 'example.org', does: 'The main one.', here: true, up: true, people: 12, certificate_days: 75, names: 3, astray: [], system: { version: '0.1601.0', disk: { used_pct: 95 }, memory: { total_mb: 6000, used_mb: 900 }, backup: { newest_age_secs: 1800 } } },
      { name: 'example.net', does: 'The <b>second</b>.', here: false, up: true, people: 0, certificate_days: 3, names: 2, astray: ['www.example.net'] }, { name: 'down.example', does: '', here: false, up: false, people: null, certificate_days: null, names: 1, astray: [] }] },
    'traffic.status': { rules: { allowance_gb: 3000, begins_on: 1, count_incoming: false }, used_gb: 1512.3, percent: 50.4, ends: '2027-01-01', lasts: 'until', until: '2026-12-28', person_kb_s: 7.9, counts: 'machine', people: 104 },
    'channels.list': { server_keep_minutes: 525600, channels: [{ id: 'announcements', name: 'announcements', read_level: 'anyone', post_level: 'mods' }, { id: 'lounge', name: 'lounge', read_level: 'members', post_level: 'members', max_chars: 4000, keep_minutes: 30 }] },
    'log.recent': { entries: [{ at: now - 125000, who: 'Shaostoul', label: 'Add a peer', summary: 'Added Alpha.', ok: true }, { at: now - 9e6, who: 'Mira', label: 'Send test', summary: 'The address did not answer.', ok: false }] } };
  const backups = { manual_kept: 10, local_backups: [{ file: 'relay-2026-12-22-0100.db.sealed', size_bytes: 52428800, modified_epoch: Math.floor(now / 1000) - 700 }], sending_key: 'cd'.repeat(600),
    stream: { state: 'up_to_date', words: 'Every change is at https://public.guide.', restorable_from_ms: now - 72 * 36e5, restorable_to_ms: now - 5000, dest_bytes: 5 << 20, dest_objects: 40, snapshots: 3, key_fingerprint: 'ab12 cd34', retention_hours: 72, snapshot_every_hours: 24, alert_after_minutes: 5, last_copy_ms: now - 5000 },
    config: { enabled: true, destination: { kind: 'server', url: 'https://public.guide', summary: 'https://public.guide' } }, host: { senders: [{ label: 'Village', fingerprint: 'f1', used_bytes: 1 << 20, quota_bytes: 20 * 2 ** 30, objects: 12 }] } };
  const stats = { user_count: 41, online_count: 3, total_messages: 12345, message_count_24h: 88, db_size_bytes: 44 << 20, upload_size_bytes: 300 << 20, uptime_seconds: 8239, hourly_messages: [{ hour: 3, count: 12 }, { hour: 20, count: 40 }, { hour: 23, count: 1 }],
    top_channels: [{ channel: 'global', count: 900 }], recent_joins: [{ name: 'Mira', role: 'member', joined_at: '2026-12-21 20:14:03' }, { name: null, role: 'verified', joined_at: '2026-12-20 01:00:00' }], queue: { behind: 3, size: 256, skips: 2 }, world_unread: { what: 'left_out', count: 2 }, game_players: 1, game_entities: 210, game_time_scale: 24,
    system: { version: 'b14c3e8', watchdog_state: 'up', disk: { used_pct: 84, used_bytes: 33e9, total_bytes: 40e9, avail_bytes: 7e9 }, backup: { newest_age_secs: 700, newest_size_bytes: 52428800, count: 48 } }, continuous_backup: { state: 'up_to_date', words: 'Every change is at https://public.guide.' } };
  const flood = answers['flood.connections'] = answers['flood.limits'] = answers['flood.status']; // answered with what is in force then
  const say = (v, status) => Promise.resolve(new Response(JSON.stringify(v), { status: status || 200 }));
  window.fetch = (u, i) => {
    const at = String(u && u.url || u).replace(location.origin, ''), body = i && i.body ? JSON.parse(i.body) : {};
    if (at === '/api/admin/stats') return window.__refuse ? say({}, 403) : say(stats);
    if (at === '/api/server-info') return say({ has_owner: window.__owned });
    if (at === '/api/admin/actions') return say(${JSON.stringify(REGISTRY)});
    if (at === '/api/admin/actions/run') { sent.push([body.action, JSON.parse(body.inputs), body.confirm]);
      if (body.action === 'flood.connections') flood.settings.connections = JSON.parse(body.inputs).most;
      if (body.action === 'flood.limits') Object.assign(flood.settings, JSON.parse(body.inputs));
      return say({ ok: true, message: 'Done by the server.', data: answers[body.action] || answers[body.action.split('.')[0] + '.list'] }); }
    if (at === '/api/admin/backups') { sent.push(['backups ' + body.action, body.params ? JSON.parse(body.params) : {}]); return say({ ok: true, status: backups }); }
    return real(u, i);
  };
})()`;

let server = null, browser = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no Chromium on this machine';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });
async function open(width, refuse, owned = true) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: 'window.__owned = ' + owned + ';window.__refuse = ' + !!refuse + ';' + MOCK }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 900, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/server-settings` }, sessionId);
  const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
  const until = async (fn, arg, what) => {
    for (const end = Date.now() + 120000; ;) {
      const v = await run(fn, arg).catch(() => false);
      if (v) return v;
      if (Date.now() > end) throw new Error('still waiting: ' + what);
      await new Promise((r) => setTimeout(r, 100));
    }
  };
  if (refuse) await until(() => document.getElementById('auth-status').textContent, null, 'the refusal');
  else await until(() => document.querySelector('#federation-list .hos-select') && document.querySelector('#alerts-list .hos-check') && document.querySelector('.channel-access-grid') && document.querySelector('#flood-view .active') && document.querySelector('#traffic-view input') && document.querySelector('#homes-view input') && document.querySelector('#bk-senders .srv-row') && document.querySelector('#actions-list details') && document.querySelector('#system-health dt'), null, 'every panel');
  return { run, until };
}
/** Press the button saying `words` in the row of `list` holding `name`; what the page sent since the last press. */
const press = (p, list, name, words) => p.run(([l, n, w]) => {
  const row = [...document.querySelectorAll(l + ' .srv-row')].find((r) => r.textContent.includes(n));
  const b = [...row.querySelectorAll('button')].find((x) => x.textContent === w);
  if (!b) return 'no button ' + w + ' among ' + [...row.querySelectorAll('button')].map((x) => x.textContent).join(', ');
  window.__sent.length = 0;
  b.click();
  return window.__sent.length;
}, [list, name, words]);

/** The same table as the app's (src/gui/pages/server_settings/all_servers.rs, whose tests hold the same cells and sentences). */
test('every server stands in one table, what nobody told is a dash, and what is wrong is said under it', { skip }, async () => {
  const p = await open(1280);
  await p.until(() => document.querySelectorAll('#all-servers-view tbody tr').length === 3, null, 'the table');
  const got = await p.run(() => ({ rows: [...document.querySelectorAll('#all-servers-view tbody tr')].map((r) => [...r.children].map((c) => c.textContent).join(' | ')), bad: [...document.querySelectorAll('#all-servers-view td.err')].map((c) => c.textContent),
    links: [...document.querySelectorAll('#all-servers-view a')].map((a) => a.href), faults: [...document.querySelectorAll('#all-servers-view p.err')].map((e) => e.textContent), bold: document.querySelectorAll('#all-servers-view b').length }));
  assert.deepStrictEqual(got.rows, ['example.org | Yes | 12 | v0.1601.0 | 95% | 15% | 75 days | 3 of 3 | 30 minutes', 'example.net | Yes | 0 | - | - | - | 3 days | 1 of 2 | -', 'down.example | No | - | - | - | - | - | 1 of 1 | -']);
  assert.deepStrictEqual(got.bad, ['95%', '3 days', '1 of 2', 'No']);
  assert.deepStrictEqual(got.links, ['https://example.net/server-settings', 'https://down.example/server-settings'], 'the others lead to their own page');
  assert.deepStrictEqual(got.faults.map((w) => w.split(/ (is|does|lasts) /)[0]), ['The disk of example.org', 'The name www.example.net', 'The certificate of example.net', 'down.example']);
  assert.strictEqual(got.bold, 0, 'a list is text only');
});

test("an admin sees the server's numbers and every panel; anyone else sees why not", { skip }, async () => {
  const p = await open(1280);
  const got = await p.run(() => ({ facts: Object.fromEntries([...document.querySelectorAll('#system-health dt')].map((e) => [e.textContent, e.nextSibling.textContent])), disk: [...document.querySelectorAll('#system-health dd')].find((e) => e.textContent.includes('84%')).className,
    gate: document.getElementById('auth-gate').offsetHeight, bars: document.querySelectorAll('.srv-bar').length, chart: document.getElementById('activity-chart').getAttribute('aria-label'),
    joins: [...document.querySelectorAll('#recent-joins li')].map((e) => [...e.children].map((c) => c.textContent)), alerts: document.getElementById('alerts-list').textContent, traffic: [...document.querySelectorAll('#traffic-view p')].map((e) => e.textContent), homes: [...document.querySelectorAll('#homes-view input')].map((e) => (e.type === 'checkbox' ? e.checked : e.placeholder)), line: document.getElementById('line-view').textContent, peers: document.getElementById('federation-list').textContent,
    local: [...document.querySelectorAll('#fed-channels input')].map((e) => e.disabled), kind: document.querySelector('[name="bk-kind"]:checked').value, shown: [...document.querySelectorAll('[id^="bk-fields-"]')].filter((e) => !e.hidden).map((e) => e.id) }));
  assert.strictEqual(got.gate, 0, 'the sign-in card is gone');
  assert.strictEqual(got.facts[EN.server_settings.page.health_build], 'b14c3e8');
  assert.strictEqual(got.facts[EN.server_settings.page.health_uptime], '2 h');
  assert.strictEqual(got.facts[EN.server_settings.page.health_messages], '12,345');
  assert.strictEqual(got.facts.Disk, '84% used, 6.5 GB free of 37.3 GB');
  assert.strictEqual(got.disk, 'warn', 'a disk past 80% is said in the warning colour');
  assert.strictEqual(got.facts[EN.server_admin_page.row_backup], '11 min ago (50.0 MB, 48 kept)');
  assert.strictEqual(got.facts[EN.server_admin_page.row_queue], '3 of 256 messages behind; 2 missed some in the last hour');
  assert.strictEqual(got.facts[EN.server_admin_page.row_world_unread], '2 could not be read and were left out');
  assert.strictEqual(got.bars, 24);
  assert.strictEqual(got.chart, 'Messages in each of the last 24 hours: 53 in all, 40 in the busiest hour.');
  assert.deepStrictEqual(got.joins.map((j) => j.slice(0, 2)), [['Mira', 'Member'], ['no name', 'verified']]);
  assert.deepStrictEqual(got.homes, [false, true, false, '30', '', ''], 'homes not open yet, that they may still be reset, their map not shown, how many days one is kept, and the two boxes to hold one for somebody');
  // The same sentences as the app's (src/gui/pages/server_settings/traffic.rs `sentences`).
  assert.deepStrictEqual(got.traffic.slice(0, 5), ['1512.3 of 3000 GB used (50.4%). The count begins again on 1 January 2027.', 'At this rate it lasts until 28 December 2026.',
    'The shared world takes 104 people at once for now, so that the traffic lasts the month.', 'One person in the shared world costs 7.9 KB a second.', EN.traffic_admin.counts_machine]);
  assert.match(got.line, /For now the shared world takes 104 at once/);
  assert.match(got.alerts, /My phoneTelegramends ab12, chat ends 42/);
  assert.match(got.peers, /Alphahttps:\/\/a\.examplelinked for 2 hfollows the Accord/);
  assert.match(got.peers, /Link: slowed down by itself, because it sends a lot; held back 1 time; read up to message 154\./);
  assert.match(got.peers, /Betaat home, it calls this serverpaused by an admin/);
  assert.deepStrictEqual(got.local, [false, true], 'the room that never leaves this server cannot be ticked');
  assert.deepStrictEqual([got.kind, got.shown], ['server', ['bk-fields-server']], 'the form shows what is saved');
  const no = await open(1280, true);
  assert.deepStrictEqual(await no.run(() => [document.getElementById('auth-status').textContent, document.getElementById('dashboard').offsetHeight, document.querySelector('#auth-gate a').getAttribute('href')]), [EN.server_admin_page.gate_not_admin, 0, '/chat']);
});

// The app offers the claim on this page too (server_settings/owner.rs draw_claim). Until 2026-12-25 the website
// wrote it in everybody's chat instead (BUG-771). Seen red then: "still waiting: the offer".
test('a server nobody owns yet offers the claim here, to whoever comes looking', { skip }, async () => {
  const offer = () => { const e = document.getElementById('claim-offer'); return e && e.offsetHeight ? [e.querySelector('span').textContent, e.querySelector('a').textContent, e.querySelector('a').getAttribute('href')] : null; };
  const unowned = await open(412, true, false);
  assert.deepStrictEqual(await unowned.until(offer, null, 'the offer'), [EN.chat_owner.notice, EN.chat_owner.claim_title, '/chat#owner=claim']);
  assert.strictEqual(await unowned.run(() => document.documentElement.scrollWidth), 412, 'a phone holds it');
  const owned = await open(1280, true, true);
  await new Promise((r) => setTimeout(r, 500));
  assert.strictEqual(await owned.run(offer), null, 'no offer where there is an owner');
});

test('forgetting, pausing and stopping ask on the button itself and send nothing until the answer', { skip }, async () => {
  const p = await open(1280);
  for (const [list, name, first, really, action, inputs] of [
    ['#alerts-list', 'My phone', 'Remove it', 'Really remove?', 'alerts.remove', { index: 0 }],
    ['#federation-list', 'Alpha', 'Pause', 'Really pause?', 'federation.pause', { server_id: 'a' }],
    ['#federation-list', 'Beta', 'Remove', 'Really remove?', 'federation.remove', { server_id: 'b' }],
    ['#bk-senders', 'Village', 'Stop keeping them', 'Stop, and delete its copies', 'backups host_remove', { fingerprint: 'f1', delete_copies: true }],
  ]) {
    assert.strictEqual(await press(p, list, name, first), 0, first + ' asks first');
    assert.strictEqual(await press(p, list, name, 'Cancel'), 0, 'Cancel sends nothing');
    assert.strictEqual(await press(p, list, name, first), 0, first + ' is back after Cancel');
    assert.strictEqual(typeof await press(p, list, name, really), 'number', 'the question, in the app\'s words');
    const sent = await p.until(() => window.__sent.length && window.__sent[0], null, action);
    assert.deepStrictEqual(sent.slice(0, 2), [action, inputs]);
  }
});

test("an action's form asks for what it needs and its confirm word, then sends what was typed", { skip }, async () => {
  const p = await open(1280);
  const go = (set) => p.run(async (v) => {
    const row = [...document.querySelectorAll('.srv-action')].find((r) => r.textContent.includes('Wipe a channel'));
    row.closest('details').open = true;
    if (!row.querySelector('.srv-under')) row.querySelector('button').click();
    const [count, quiet, word] = row.querySelectorAll('.srv-fields input');
    count.value = v[0]; quiet.checked = true; word.value = v[1];
    window.__sent.length = 0;
    row.querySelector('.srv-under .primary').click();
    await new Promise((r) => setTimeout(r, 300));
    return [row.querySelector('.srv-status').textContent, window.__sent.filter((x) => x[0] === 'system.wipe')];
  }, set);
  assert.deepStrictEqual(await go(['5', 'wipe']), ['Type WIPE first.', []]);
  assert.deepStrictEqual(await go(['', 'WIPE']), ['How many is needed.', []]);
  assert.deepStrictEqual(await go(['five', 'WIPE']), ['How many must be a whole number.', []]);
  assert.deepStrictEqual(await go(['5', 'WIPE']), ['Done by the server.', [['system.wipe', { count: 5, quiet: true }, 'WIPE']]]);
});

test('an admin reads who asks to be let into the shared world and lets one in, or takes them off the list', { skip }, async () => {
  const p = await open(1280), L = EN.line_admin;
  const rows = await p.until(() => { const r = [...document.querySelectorAll('#line-view .srv-row')].filter((e) => e.querySelector('strong')); return r.length && r.map((e) => [...e.children].map((c) => c.textContent)); }, null, 'the list');
  assert.deepStrictEqual(rows, [['Mia', '2 h ago', 'X, @humanity', L.ask_let_in, L.ask_away], [L.ask_nameless, '1 min ago', '<b>Reddit</b>', L.ask_let_in, L.ask_away]], 'their own words, never as markup');
  const all = await p.run(() => document.getElementById('line-view').textContent);
  assert.ok(all.includes(L.asks_title.replace('{{n}}', '52')) && all.includes(L.asks_more.replace('{{n}}', '50')), all);
  for (const [name, label, action, who] of [['Mia', L.ask_let_in, 'line.let_in', 'a1'], [L.ask_nameless, L.ask_away, 'line.ask_away', 'b2']]) {
    const sent = await p.run(async ([n, w]) => { window.__sent.length = 0; const row = [...document.querySelectorAll('#line-view .srv-row')].find((e) => e.firstChild.textContent === n);
      [...row.querySelectorAll('button')].find((b) => b.textContent === w).click(); await new Promise((r) => setTimeout(r, 300)); return window.__sent.map((s) => s.slice(0, 2)); }, [name, label]);
    assert.deepStrictEqual(sent, [[action, { who }]]);
  }
});

test('who may enter the shared world is one choice of four, each with what it means', { skip }, async () => {
  const p = await open(1280), L = EN.line_admin;
  const choice = await p.until(() => { const s = document.querySelector('#line-view select'); return s && [s.value, [...s.options].map((o) => o.textContent)]; }, null, 'the choice');
  assert.deepStrictEqual(choice, ['verified', [L.who_verified, L.who_visitors, L.who_everybody, L.who_nobody]]);
  assert.ok((await p.run(() => document.getElementById('line-view').textContent)).includes(L.who_verified_is));
  // Above it all: nobody with the released game can come in (src/relay/released_ship.rs).
  assert.strictEqual(await p.run(() => document.querySelector('#line-view > .warn').textContent), L.other_ship.replace('{{version}}', '0.9.0'));
  const sent = await p.run(async () => { window.__sent.length = 0; const s = document.querySelector('#line-view select'); s.value = 'visitors'; s.dispatchEvent(new Event('change'));
    await new Promise((r) => setTimeout(r, 300)); return window.__sent.map((x) => x.slice(0, 2)); });
  assert.deepStrictEqual(sent, [['line.set', { who: 'visitors' }]]);
});

test('a phone holds the page with everything open', { skip }, async () => {
  const p = await open(412);
  const over = await p.run(async () => {
    document.getElementById('adminlog-show').click();
    document.querySelectorAll('.hos-page details').forEach((d) => { d.open = true; });
    document.querySelectorAll('.srv-action button').forEach((b) => b.click());
    ['folder', 's3', 'server'].forEach((k) => { document.getElementById('bk-fields-' + k).hidden = false; });
    await new Promise((r) => setTimeout(r, 400));
    // The channels, the servers and the log scroll sideways in their own boxes.
    return [document.documentElement.scrollWidth, ...[...document.querySelectorAll('.hos-page *')].filter((e) => e.offsetWidth && !e.closest('.channel-access-grid > *, .data-table-wrap > *, #adminlog-scroll table') && e.getBoundingClientRect().right > 413).map((e) => e.tagName + ' ' + e.className + ' ' + e.textContent.slice(0, 40)).slice(0, 5)];
  });
  assert.deepStrictEqual(over, [412], 'past the right edge');
});

// The app's panel says and does the same (server_settings/flood.rs `room`). Seen red 2026-12-26 with the warning's comparison
// turned round: the line that everybody can be disconnected stood under a number that fits.
test('the owner sees how many the server found room for, and fixes that number or one of their own', { skip }, async () => {
  const p = await open(1280);
  const now = () => p.run(() => { const h = [...document.querySelectorAll('#flood-view h3')][0], line = h.nextSibling, next = line.nextSibling, warned = next.classList.contains('err');
    const row = warned ? next.nextSibling : next; return [h.textContent, line.textContent, warned && next.textContent, [...row.querySelectorAll('button')].map((b) => b.textContent)]; });
  const act = async (words, typed) => {
    await p.run(([w, v]) => { const row = [...document.querySelectorAll('#flood-view .srv-row')].find((r) => [...r.children].some((c) => c.textContent === w)); window.__sent.length = 0;
      row.querySelector('input').value = v; [...row.querySelectorAll('button')].find((b) => b.textContent === w).click(); }, [words, typed || '']);
    await new Promise((r) => setTimeout(r, 200));
    return p.run(() => window.__sent.filter((s) => s[0] === 'flood.connections').map((s) => s[1]));
  };
  const F = EN.flood, found = 'about 4,100, ' + F.room_by_memory;
  assert.deepStrictEqual(await now(), [F.room_title, '1,034 connected now. The server makes room for about 4,100 by itself, ' + F.room_by_memory + '.', false, [F.room_fix, 'Fix it at 4,100']]);
  assert.deepStrictEqual(await act(F.room_fix), [], 'an empty box fixes nothing');
  assert.deepStrictEqual(await act('Fix it at 4,100'), [{ most: 4100 }]);
  const fixed = (n) => '1,034 connected now, and you set the most to ' + n + '. By itself the server would take ' + found + '.';
  assert.deepStrictEqual(await now(), [F.room_title, fixed('4,100'), false, [F.room_fix, F.room_let_it]]);
  assert.deepStrictEqual(await act(F.room_fix, '9000'), [{ most: 9000 }]);
  assert.deepStrictEqual(await now(), [F.room_title, fixed('9,000'), F.room_over, [F.room_fix, F.room_let_it]]);
  assert.deepStrictEqual(await act(F.room_let_it), [{ most: 0 }]);
  assert.deepStrictEqual((await now())[3], [F.room_fix, 'Fix it at 4,100']);
});

// The app's panel has the same switch (server_settings/flood.rs `CROWD`).
test('the switch for many people behind one address is off, says what it costs, and sends only itself', { skip }, async () => {
  const p = await open(1280);
  const press = () => p.run((w) => { window.__sent.length = 0; [...document.querySelectorAll('#flood-view label')].find((l) => l.textContent === w).querySelector('input').click(); }, EN.flood.crowd_at_one_address);
  const now = () => p.run((w) => { const i = [...document.querySelectorAll('#flood-view label')].find((l) => l.textContent === w).querySelector('input');
    return [i.checked, window.__sent.filter((s) => s[0] === 'flood.limits').map((s) => s[1])]; }, EN.flood.crowd_at_one_address);
  assert.deepStrictEqual(await now(), [false, []]);
  for (const on of [true, false]) {
    await press();
    await new Promise((r) => setTimeout(r, 200));
    assert.deepStrictEqual(await now(), [on, [{ crowd_at_one_address: on }]], 'the page shows what the server holds then');
  }
});
