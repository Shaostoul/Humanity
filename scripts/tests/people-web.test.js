// The People page on the website (2026-12-19), the mirror of the desktop's People page:
// web/pages/people.html and people-app.js of src/gui/pages/people.rs.
//
// Run: node --test scripts/tests/people-web.test.js
//
// What it proves:
//  1. people.html shows the desktop page's words, by key, in the desktop page's order: its five
//     parts' headings in the order people.rs `body` draws its parts, and the `people.*` words of
//     people.rs in the same sequence (hints aside, and the words only a state draws, such as
//     "Asking", which the script draws). A word added to one app and not the other, or moved, fails.
//  2. Its links open what the desktop's buttons open: the Rules page, Settings > Privacy (a section
//     the Settings page opens from its address), Credits and Thanks in the Library; the words load
//     before the page's own script; the Identity page was taken in, not kept beside it.
//  3. people-app.js draws this server's answers as the desktop does: the three counts in the
//     desktop's order, who runs the server, the listed staff with their roles, the directory with
//     how many more there are, every name as text; Search asks for what was typed; a row's Look up
//     puts the person's DID in the box and asks the four look-up questions, drawn part by part; a
//     server too old to answer says so.
//  4. A DID is checked as the desktop checks it (did:hum: and base58 of 16 bytes), and each
//     look-up answer is read the way identity_lookup.rs reads it.
//  5. The contributions log is read and worded as the desktop reads and words it.
//  6. The front door's "Restore from recovery phrase" opens the chat's restore form (/chat#restore),
//     only for a browser with no account yet.
//
// SEEN RED (2026-12-19), each break made in a copy (HOS_WEB_DIR) with the rest passing: people.html
// with its Look someone up card moved above the directory failed 1 ("the parts in the desktop's
// order"); people-app.js with its connected and in-the-world counts swapped failed 3 ("the counts
// in the desktop's order"); isDid taking any did:hum: failed 4 ("15 bytes is not a DID").
const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const H = require('./files-web-harness.js');
const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PEOPLE = require(path.join(WEB, 'pages', 'people-app.js'));

const json = (rel) => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const EN = json('data/i18n/en.json');
const HTML = fs.readFileSync(path.join(WEB, 'pages', 'people.html'), 'utf8');
const RS = fs.readFileSync(path.join(ROOT, 'src', 'gui', 'pages', 'people.rs'), 'utf8');
const LOOK_UP_RS = fs.readFileSync(path.join(ROOT, 'src', 'gui', 'pages', 'people', 'look_up.rs'), 'utf8');

/** en.json's words by key, {{placeholders}} filled, [[term]] marks shown as their words. */
function t(key, vars) {
  let v = key.split('.').reduce((o, k) => (o && typeof o === 'object' ? o[k] : undefined), EN);
  if (typeof v !== 'string') return key;
  v = v.replace(/\[\[([^\]|]+)(?:\|[^\]]+)?\]\]/g, '$1');
  return v.replace(/\{\{(\w+)\}\}/g, (_m, k) => (vars && vars[k] != null ? String(vars[k]) : ''));
}

function all(el) {
  const out = [];
  (function walk(e) { for (const c of e.children || []) { out.push(c); walk(c); } })(el);
  return out;
}

/** Base58 (Bitcoin's alphabet), for making DIDs here. */
function base58(bytes) {
  const A = '123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz';
  let n = 0n;
  for (const b of bytes) n = (n << 8n) | BigInt(b);
  let out = '';
  while (n > 0n) { out = A[Number(n % 58n)] + out; n /= 58n; }
  for (const b of bytes) { if (b !== 0) break; out = '1' + out; }
  return out;
}
const didOf = (bytes) => 'did:hum:' + base58(bytes);

test('1. people.html shows the desktop People page\'s words, by key, in its order', () => {
  // The parts, in the order body() draws them, and their headings in that order on the website.
  const body = RS.slice(RS.indexOf('fn body('), RS.indexOf('fn waiting_or_failed'));
  const calls = ['counts_part(', 'staff_part(', 'directory_part(', 'look_up::draw(', 'builders_part('];
  const at = calls.map((c) => body.indexOf(c));
  assert.ok(at.every((i) => i > 0), 'people.rs body draws every part: ' + at);
  assert.deepStrictEqual([...at].sort((a, b) => a - b), at, 'the desktop draws them in this order');
  const headings = [...HTML.matchAll(/<h2 class="hos-card-title" data-i18n="([a-z_.]+)"/g)].map((m) => m[1]);
  assert.deepStrictEqual(headings, ['people.counts_title', 'people.staff_title', 'people.directory_title', 'people.look_up_title', 'people.builders_title'], 'the parts in the desktop\'s order');
  assert.ok(LOOK_UP_RS.includes('t("people.look_up_title")'), 'Look someone up is titled the same on the desktop');

  // Every people.* word the website shows, in the desktop's sequence.
  const web = [...HTML.matchAll(/ data-i18n="(people\.[a-z_0-9]+)"/g)].map((m) => m[1]);
  const shown = new Set(web);
  const desktop = [];
  for (const m of RS.slice(RS.indexOf('fn body(')).matchAll(/t\("(people\.[a-z_0-9]+)"\)/g)) {
    if (shown.has(m[1]) && !desktop.includes(m[1])) desktop.push(m[1]);
  }
  // Look someone up's title is drawn by look_up.rs, between the directory and the builders.
  desktop.splice(desktop.indexOf('people.builders_title'), 0, 'people.look_up_title');
  assert.ok(web.length >= 14, 'the website names its words: ' + web.length);
  assert.deepStrictEqual(web, desktop, 'the same keys in the same order');
  for (const k of new Set([...HTML.matchAll(/data-i18n(?:-tip|-placeholder|-aria-label)?="([a-z_]+\.[a-z_0-9.]+)"/g)].map((m) => m[1]))) {
    assert.notStrictEqual(t(k), k, k + ' is a key of data/i18n/en.json');
  }
});

test('2. its links open what the desktop\'s buttons open; the words load first; no Identity page', () => {
  const href = (key) => {
    const m = new RegExp('href="([^"]+)"[^>]* data-i18n="' + key.replace('.', '\\.') + '"').exec(HTML);
    return m && m[1];
  };
  assert.strictEqual(href('people.staff_rules'), '/rules');
  assert.ok(RS.includes('Press::Read') || RS.includes('GuiPage::Rules'), 'the desktop opens Rules too');
  assert.strictEqual(href('people.directory_listing'), '/settings#privacy');
  assert.ok(RS.includes('SettingsCategory::Privacy'), 'the desktop opens Settings > Privacy');
  const settings = fs.readFileSync(path.join(WEB, 'pages', 'settings.html'), 'utf8');
  const settingsJs = fs.readFileSync(path.join(WEB, 'pages', 'settings-front.js'), 'utf8').replace(/\r\n/g, '\n');
  assert.ok(settings.includes('id="sec-privacy"'), 'Settings has a Privacy section');
  assert.match(settingsJs, /window\.addEventListener\('hashchange', showFromAddress\);/, 'and opens the section its address names (settings-front-web.test.js opens it)');
  assert.strictEqual(href('people.credits_open'), '/library#credits');
  assert.ok(RS.includes('CREDITS_DOC: &str = "credits"'), 'the desktop opens the same Library page');
  const lib = json('data/library/catalog.json');
  assert.ok(JSON.stringify(lib).includes('"src":"CREDITS.md"'), 'CREDITS.md is in the Library (slug "credits")');
  const pos = (s) => HTML.indexOf(s);
  assert.ok(pos('src="/shared/i18n.js"') > 0 && pos('src="/shared/i18n.js"') < pos('src="/pages/people-app.js"'), 'the words load before the page');
  assert.ok(pos('src="/shared/pq-identity.js"') > 0 && pos('src="/shared/pq-identity.js"') < pos('src="/pages/people-app.js"'), 'and the DID maker');
  assert.ok(!fs.existsSync(path.join(WEB, 'pages', 'identity.html')) && !fs.existsSync(path.join(WEB, 'pages', 'identity-app.js')), '/identity was taken in, not kept beside it');
});

/** The page's boxes, as people.html has them. */
function pageDoc() {
  const doc = H.fakeDocument();
  const ids = [['people-counts', 'div'], ['people-runs-it', 'p'], ['people-staff', 'div'], ['people-search-form', 'form'],
    ['people-search', 'input'], ['people-directory', 'div'], ['look-up', 'section'], ['people-my-did', 'div'],
    ['people-my-did-value', 'code'], ['people-my-did-copy', 'button'], ['people-look-up-form', 'form'], ['people-did', 'input'],
    ['people-found', 'div'], ['people-contributions', 'div']];
  for (const [id, tag] of ids) {
    const e = doc.createElement(tag);
    e.setAttribute('id', id);
    doc.body.appendChild(e);
  }
  return doc;
}

const KEY_C = '0c'.repeat(1952);
const member = (name, role, key) => ({ public_key: key, name, role, joined_at: '2026-11-02 10:00:00' });

test('3. the page draws this server\'s answers as the desktop does; Search and Look up ask', async () => {
  // The counts, in the desktop's order (people.rs count_tiles).
  const desktopTiles = [...RS.slice(RS.indexOf('fn count_tiles')).matchAll(/\("(people\.count_[a-z_]+)", c\.([a-z_]+), "/g)].slice(0, 3).map((m) => [m[1], m[2]]);
  const info = { member_count: 12, users_online: 5, game_players: 2 };
  assert.deepStrictEqual(PEOPLE.countTiles(info).map((x) => [x[0], x[1]]), desktopTiles.map(([k, f]) => [k, info[f]]), 'the counts in the desktop\'s order');

  const doc = pageDoc();
  const lookedUp = [];
  const routes = [
    [H.at('/api/server-info'), () => H.respond(200, info)],
    [H.at('/api/server-operator'), () => H.respond(200, { operator: { responsible: '<i>River Co-op</i>' } })],
    [(c) => H.path0(c.url) === '/api/members' && H.queryOf(c.url).get('staff') === 'true', () => H.respond(200, { members: [member('Ann', 'admin', '0a'.repeat(1952)), member('Ben', 'mod', '0b'.repeat(1952))], total: 2 })],
    [(c) => H.path0(c.url) === '/api/members' && H.queryOf(c.url).get('search') === 'zed', () => H.respond(200, { members: [], total: 0 })],
    [H.at('/api/members'), () => H.respond(200, { members: [member('<b>Ann</b>', 'admin', '0a'.repeat(1952)), member('Cat', 'member', KEY_C)], total: 60 })],
    [H.at('/data/contributions.json'), () => H.respond(200, { contributions: [] })],
    [(c) => c.url.startsWith('/api/v2/did/'), (c) => { lookedUp.push(c.url); return H.respond(200, { current_pubkey_b64: 'A'.repeat(40), crypto_suite: 'dilithium3', source: 'membership' }); }],
    [(c) => c.url.startsWith('/api/v2/trust/'), (c) => { lookedUp.push(c.url); return H.respond(404, 'none'); }],
    [(c) => c.url.startsWith('/api/v2/ai-status/'), (c) => { lookedUp.push(c.url); return H.respond(500, 'down'); }],
    [(c) => c.url.startsWith('/api/v2/credentials'), (c) => { lookedUp.push(c.url); return H.respond(200, [{ schema_id: 'member_v1', issuer_did: 'did:hum:x', revoked: true }]); }],
  ];
  const { fetch, calls } = H.fakeFetch(routes);
  const made = [];
  const page = PEOPLE.createPeople({
    document: doc, fetch, t,
    didForPubkey: (bytes) => { made.push(bytes.length + ':' + bytes[0]); return Promise.resolve(didOf(bytes.slice(0, 16))); },
    myKeyHex: () => Promise.resolve(null),
    copy: () => Promise.resolve(),
    location: { host: 'people.example' },
  });
  await page.loadAll();
  await H.settle();

  const texts = (id) => all(doc.getElementById(id)).map((e) => e.textContent);
  assert.deepStrictEqual(texts('people-counts').filter((s) => /^\d+$/.test(s)), ['12', '5', '2'], 'the three numbers');
  assert.strictEqual(doc.getElementById('people-runs-it').textContent, '<i>River Co-op</i>', 'who runs it, as text');
  assert.ok(texts('people-staff').includes('Ben') && texts('people-staff').includes(t('server_settings.page.role_moderator')), 'Ben, a moderator, named with his role');
  const dir = texts('people-directory');
  assert.ok(dir.includes('<b>Ann</b>'), 'a name is shown as text, never markup');
  assert.ok(dir.includes(t('people.joined', { date: '2026-11-02' })), 'when they joined, the day only');
  assert.ok(dir.includes(t('people.directory_more', { shown: 2, total: 60 })), 'how many more are listed');
  assert.ok(calls.some((c) => c.url === '/api/members?staff=true&limit=50'), 'the staff asked for by ?staff=true');
  assert.ok(calls.some((c) => c.url === '/api/members?limit=50'), 'the directory asked for its first page');

  // Search.
  doc.getElementById('people-search').value = '  zed ';
  doc.getElementById('people-search-form').dispatch('submit');
  await H.settle();
  assert.ok(calls.some((c) => c.url === '/api/members?limit=50&search=zed'), 'Search asks for what was typed, trimmed');
  assert.strictEqual(doc.getElementById('people-directory').textContent, t('people.directory_none_match', { search: 'zed' }));

  // A row's Look up (the directory again, Cat's row).
  await page.loadDirectory('');
  await H.settle();
  const looks = all(doc.getElementById('people-directory')).filter((e) => e.tagName === 'BUTTON');
  assert.strictEqual(looks.length, 2, 'a Look up on each directory row');
  looks[1].click();
  await H.settle();
  assert.deepStrictEqual(made, ['1952:12'], 'Cat\'s key, as bytes, made into a DID');
  const did = didOf(new Uint8Array(16).fill(12));
  assert.strictEqual(doc.getElementById('people-did').value, did, 'the box holds Cat\'s DID');
  assert.strictEqual(lookedUp.length, 4, 'the four look-up questions');
  const found = texts('people-found');
  assert.ok(found.includes(t('identity.found_by_membership')), 'the resolution, found by membership');
  assert.ok(found.includes(t('identity.nothing_said')), 'a 404 is nothing said');
  assert.ok(found.includes(t('identity.lookup_server_said', { code: 500 })), 'another failure says what the server said');
  assert.ok(found.includes(t('identity.credentials', { count: '1' })) && found.includes(t('identity.credential_ended')), 'the credentials, an ended one marked');

  // A server too old to know the routes.
  const old = H.fakeFetch([]);
  const doc2 = pageDoc();
  await PEOPLE.createPeople({ document: doc2, fetch: old.fetch, t, didForPubkey: () => Promise.resolve(''), myKeyHex: () => Promise.resolve(null), copy: () => Promise.resolve(), location: { host: 'x' } }).loadAll();
  await H.settle();
  assert.strictEqual(doc2.getElementById('people-counts').textContent, t('people.old_server'), 'a server too old to answer says so');
  assert.strictEqual(doc2.getElementById('people-runs-it').textContent, t('server_operator.not_said'));
});

test('4. a DID is checked, and each look-up answer read, as the desktop does', () => {
  assert.ok(PEOPLE.isDid(didOf(new Uint8Array(16).fill(7))), '16 bytes is a DID');
  assert.ok(PEOPLE.isDid(didOf(new Uint8Array([0, 0, ...new Array(14).fill(9)]))), 'leading zero bytes are its leading 1s');
  assert.ok(!PEOPLE.isDid(didOf(new Uint8Array(15).fill(7))), '15 bytes is not a DID');
  assert.ok(!PEOPLE.isDid(didOf(new Uint8Array(17).fill(7))), '17 bytes is not a DID');
  assert.ok(!PEOPLE.isDid('did:key:' + base58(new Uint8Array(16).fill(7))), 'only did:hum');
  assert.ok(!PEOPLE.isDid('did:hum:0OIl'), 'not base58');
  assert.strictEqual(PEOPLE.directoryUrl('a&staff=true'), '/api/members?limit=50&search=a%26staff%3Dtrue', 'typing cannot add a question');
  assert.strictEqual(PEOPLE.directoryUrl('Ann Lee'), '/api/members?limit=50&search=Ann+Lee', 'a space as the desktop encodes it');
  assert.ok(RS.includes('const DIRECTORY_PAGE: usize = 50;') && PEOPLE.DIRECTORY_PAGE === 50, 'the same page size');
  assert.strictEqual(PEOPLE.resolutionOf({ crypto_suite: 'x' }), null, 'no key: unreadable');
  assert.deepStrictEqual(PEOPLE.trustOf({ total: 0.5, sub_scores: { z: 0.1, a: 0.2, n: 'x' } }), { total: 0.5, parts: [['a', 0.2], ['z', 0.1]] }, 'parts by name, numbers only');
  assert.deepStrictEqual(PEOPLE.aiOf({ subject_class: 'ai_agent', operator_did: '' }), { subject_class: 'ai_agent', operator_did: null, compliant: false });
  assert.strictEqual(PEOPLE.credentialsOf(new Array(80).fill({ schema_id: 's' })).length, 50, 'at most 50, as the desktop shows');
  assert.strictEqual(PEOPLE.roleKey('owner'), 'server_settings.page.role_owner');
  assert.strictEqual(PEOPLE.roleKey('moderator'), 'server_settings.page.role_moderator');
  assert.strictEqual(PEOPLE.joinedDay('2026-11-02 10:00:00'), '2026-11-02');
});

test('5. the contributions log is read and worded as the desktop does', () => {
  const log = PEOPLE.contributionsNewestFirst({ contributions: [
    { id: '2026-01-01-a', title: 'A', taken_in: '2026-01-02', via: 'app' },
    { id: '2026-03-01-b', title: 'B', taken_in: '2026-03-02', via: 'github', release: 'v0.2' },
    { id: '2026-03-01-c', title: 'C', taken_in: '2026-03-02', via: 'app', name: 'Kit' },
  ] });
  assert.deepStrictEqual(log.map((c) => c.id), ['2026-03-01-c', '2026-03-01-b', '2026-01-01-a'], 'newest first, then by id (credits::load_contributions)');
  assert.deepStrictEqual(PEOPLE.contributionLines(log[0], t), [t('credits.contributors_by', { title: 'C', name: 'Kit' }), t('credits.contributors_when', { date: '2026-03-02' }) + ' ' + t('credits.contributors_from_app')]);
  assert.deepStrictEqual(PEOPLE.contributionLines(log[1], t)[1], t('credits.contributors_when', { date: '2026-03-02' }) + ' ' + t('credits.contributors_release', { version: '0.2' }) + ' ' + t('credits.contributors_from_github'));
  assert.strictEqual(PEOPLE.contributionLines(log[2], t)[0], t('credits.contributors_by', { title: 'A', name: t('credits.contributors_unnamed') }), 'no name: someone who asked not to be named');
});

test('6. the start page\'s Restore from recovery phrase opens the chat\'s restore form', () => {
  const start = fs.readFileSync(path.join(WEB, 'pages', 'start.html'), 'utf8');
  assert.match(start, /<a href="\/chat#restore"[^>]* data-i18n="front_door\.welcome_restore"/, 'the link opens the chat at #restore');
  const ui = fs.readFileSync(path.join(WEB, 'chat', 'chat-ui.js'), 'utf8').replace(/\r\n/g, '\n');
  const src = /function restoreWanted\(hash, savedName\) \{[\s\S]*?\n\}/.exec(ui);
  assert.ok(src, 'chat-ui.js decides by restoreWanted');
  const restoreWanted = new Function(src[0] + '\nreturn restoreWanted;')();
  assert.strictEqual(restoreWanted('#restore', null), true, 'no account here: the restore form opens');
  assert.strictEqual(restoreWanted('#restore', 'ann'), false, 'an account here: it connects as before');
  assert.strictEqual(restoreWanted('', null), false, 'only when asked');
  assert.match(ui, /if \(words\) openLoginRestoreModal\(\{ tab: 'seed', words, name \}\);\n  else openRestoreFromAddress\(\);/, 'asked once the page is ready');
});
