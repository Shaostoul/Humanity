// The website's New proposal form lists the kinds of proposal the server takes (GitHub issue 15,
// 2026-12-17), as the desktop's does (src/gui/pages/governance.rs, ProposalKind).
//
// Run: node --test scripts/tests/governance-kinds-web.test.js
//
// Both forms offered three kinds written in their code while the server's
// data/governance/proposal_types.ron has nine, so a kind a server owner added or edited in the file
// showed in neither. The relay now serves the file's rows (GET /api/v2/proposal-types, tested by
// api_v2_governance::proposal_rules_tests::the_server_serves_its_proposal_kinds); this runs the real
// web/pages/governance-app.js against a served list with a DOM stub that keeps what is written to
// it, and the real web/shared/pq-object.js building the proposal (only the identity, the signature
// and the network are stand-ins). HOS_WEB_DIR points it at another copy of web/ (used to see it red).
//
// What it proves:
//  1. The form lists exactly the kinds the server served, in its order, each by its words: ours for
//     a kind we know, the server's own description for one a server owner added. The first kind's
//     scope is said beside it and its voting window is the kind's own.
//  2. Choosing another kind says that kind's scope and starts the window at its default.
//  3. A proposal sent from the form carries the chosen kind and that kind's own scope (there is no
//     Scope choice to pair a kind with the wrong voters).
//  4. Every kind the shipped file lists has its words in data/i18n/en.json (governance.type_<id>).
//
// Red first, 2026-12-17, against web/ as it was before the fix (HOS_WEB_DIR at a copy of web/ with
// the page and its script as they were): 1 failed with "the form lists the kinds the server serves"
// (the three written kinds), 2 and 3 on the same list. 4 reads data/i18n/en.json, not web/: its
// check run over the words file as it was found six of the nine kinds without words.

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const { pathToFileURL } = require('node:url');

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, '..', '..', 'web');
const ROOT = path.join(__dirname, '..', '..');
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));

const DAY = 86400000;
// What a server serves: two shipped kinds and one a server owner added, with no words of ours.
const SERVED = [
  { id: 'treasury_grant', scope: 'local', description: 'Fund a contributor', quorum_fraction: 0.1, pass_threshold: 0.5, default_duration_ms: 7 * DAY },
  { id: 'accord_amendment', scope: 'civilization', description: 'Proposes an update to the Accord', quorum_fraction: 0.5, pass_threshold: 0.66, default_duration_ms: 60 * DAY },
  { id: 'garden_rule', scope: 'local', description: 'A rule for the shared garden', quorum_fraction: 0.05, pass_threshold: 0.5, default_duration_ms: 3 * DAY },
];

function words(key) {
  return key.split('.').reduce((o, k) => (o && typeof o === 'object' ? o[k] : undefined), EN);
}
const i18n = {
  t(key, vars) {
    const w = words(key);
    if (typeof w !== 'string') return key;
    return w.replace(/\{\{(\w+)\}\}/g, (_m, v) => (vars && v in vars ? String(vars[v]) : ''));
  },
  has(key) { return typeof words(key) === 'string'; },
};

// An element that keeps what is written to it; a select's value is its chosen option's.
function element(id, tag) {
  return {
    id, tagName: String(tag || 'div').toUpperCase(), children: [], listeners: {}, dataset: {}, style: {},
    hidden: false, disabled: false, className: '', textContent: '', _value: '', _html: '',
    classList: { add() {}, remove() {}, toggle() {}, contains() { return false; } },
    appendChild(c) { this.children.push(c); return c; },
    addEventListener(type, fn) { (this.listeners[type] = this.listeners[type] || []).push(fn); },
    fire(type) { for (const fn of this.listeners[type] || []) fn({ preventDefault() {} }); },
    focus() {}, setAttribute() {}, getAttribute() { return null; }, remove() {},
    querySelector() { return null; }, querySelectorAll() { return []; },
    get innerHTML() { return this._html; },
    set innerHTML(v) { this._html = String(v); if (this._html === '') this.children = []; },
    get value() {
      if (this.tagName !== 'SELECT') return this._value;
      const o = this.children.find((c) => c.value === this._value) || this.children[0];
      return o ? o.value : '';
    },
    set value(v) { this._value = String(v); },
  };
}

async function settle() {
  for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r));
}

// Runs the page script once, in this realm (so the real pq-object.js it imports shares it), with
// the stubs as its globals. Returns the elements and what was posted.
async function page() {
  const els = {};
  const byId = (id) => (els[id] = els[id] || element(id, id === 'prop-type' ? 'select' : id === 'prop-days' ? 'input' : 'div'));
  byId('propose-form').hidden = true;
  byId('prop-days').value = '7';
  const posted = [];
  const store = {};
  const document = {
    getElementById: byId,
    createElement: (tag) => element('', tag),
    querySelectorAll: () => [],
    querySelector: () => null,
  };
  const window = {
    HumOS: { pq: {
      listProposals: async () => [],
      listObjects: async () => [],
      getProposalTally: async () => ({}),
      postObject: async (s) => { posted.push(s); return { ok: true }; },
    } },
    getPqIdentity: async () => ({ dilithiumPublicHex: 'ab'.repeat(1952), dilithiumSecret: new Uint8Array(4032) }),
    pqSignMessage: async () => new Uint8Array(3309).fill(7),
  };
  const fetch = async (url) => (url === '/api/v2/proposal-types'
    ? { ok: true, json: async () => ({ version: 1, types: SERVED }) }
    : { ok: false, json: async () => ({}) });
  const localStorage = { getItem: (k) => store[k] ?? null, setItem: (k, v) => { store[k] = String(v); }, removeItem: (k) => { delete store[k]; } };
  // The page's import('/shared/...') calls go to the real modules in web/ (node:vm's own import hook
  // needs --experimental-vm-modules, so the calls are renamed to a loader passed in).
  const src = fs.readFileSync(path.join(WEB, 'pages', 'governance-app.js'), 'utf8').replace(/\bimport\(/g, 'pageImport(');
  const pageImport = (spec) => import(pathToFileURL(path.join(WEB, spec)).href);
  const run = vm.runInThisContext('(function (window, document, i18n, fetch, localStorage, pageImport) {\n' + src + '\n})', { filename: 'governance-app.js' });
  run(window, document, i18n, fetch, localStorage, pageImport);
  await settle();
  return { els, posted };
}

test('the form lists the kinds the server serves, each by its words, the first one\'s scope beside it', async () => {
  const { els } = await page();
  const options = els['prop-type'].children.map((o) => [o.value, o.textContent]);
  assert.deepStrictEqual(options.map((o) => o[0]), SERVED.map((k) => k.id), 'the form lists the kinds the server serves');
  assert.deepStrictEqual(options.map((o) => o[1]), [
    EN.governance.type_treasury_grant,
    EN.governance.type_accord_amendment,
    'A rule for the shared garden',
  ], 'ours for a kind we know, the server\'s own words for one it added');
  assert.strictEqual(els['prop-scope'].textContent, i18n.t('governance.kind_scope', { scope: EN.governance.scope_local }), 'the first kind\'s scope is said');
  assert.strictEqual(els['prop-days'].value, '7', 'the first kind\'s own window');
  assert.strictEqual(els['prop-no-kinds'].hidden, true, 'no "the server did not say" while it did');
});

test('choosing a kind says its scope and starts its own voting window', async () => {
  const { els } = await page();
  els['prop-type'].value = 'accord_amendment';
  els['prop-type'].fire('change');
  assert.strictEqual(els['prop-scope'].textContent, i18n.t('governance.kind_scope', { scope: EN.governance.scope_civilization }));
  assert.strictEqual(els['prop-days'].value, '30', 'its 60 days, inside the form\'s 1 to 30');
  els['prop-type'].value = 'garden_rule';
  els['prop-type'].fire('change');
  assert.strictEqual(els['prop-days'].value, '3');
});

test('a proposal sent from the form carries the chosen kind and that kind\'s own scope', async () => {
  const { els, posted } = await page();
  const cbor = await import(pathToFileURL(path.join(WEB, 'shared', 'canonical-cbor.js')).href);
  for (const kind of SERVED) {
    els['prop-type'].value = kind.id;
    els['prop-type'].fire('change');
    els['prop-title'].value = 'A title for ' + kind.id;
    els['prop-body'].value = 'What changes and why.';
    els['propose-form'].fire('submit');
    await settle();
    const sent = posted.pop();
    assert.ok(sent, kind.id + ' was sent');
    const payload = cbor.decodeCanonicalCbor(Uint8Array.from(Buffer.from(sent.payload_b64, 'base64')));
    const get = (k) => (payload instanceof Map ? payload.get(k) : payload[k]);
    assert.strictEqual(get('proposal_type'), kind.id, 'the chosen kind');
    assert.strictEqual(get('scope'), kind.scope, kind.id + ' carries its own scope');
  }
});

test('every kind the shipped file lists has its words', () => {
  const ron = fs.readFileSync(path.join(ROOT, 'data', 'governance', 'proposal_types.ron'), 'utf8');
  const ids = [...ron.matchAll(/^\s*id:\s*"([a-z0-9_]+)"/gm)].map((m) => m[1]);
  assert.ok(ids.length >= 9, 'read the shipped kinds (' + ids.length + ')');
  const missing = ids.filter((id) => !i18n.has('governance.type_' + id));
  assert.deepStrictEqual(missing, [], 'every shipped kind has words');
});
