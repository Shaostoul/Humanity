// The website's Tasks page looks like the app's (2026-12-21, docs/design/web-native-parity.md,
// rung 4, Life's second page). The operator: "The app is how the web should look with its widgets,
// styling, elements, etc." The app's Tasks (src/gui/pages/tasks.rs) is the title at the title size
// with "Hide suggestions" and "+ New Task" at its right, the two kinds as tabs, a small line saying
// who can see them, "Search:" and "Priority:" before their boxes, then the columns: each name at the
// heading size with its count in a badge and a line under it, the tasks as cards (the title with
// the priority's badge at its right, the steps, the labels as badges, then View), the suggested
// cards at the top of Todo (the label and count, the title, the purpose, a thin bar, the steps as
// check boxes, "Add to my tasks"), and a task's details in a side panel beside the board: "Task
// Detail" and X, the title at the title size in the accent, the priority's badge, "Status:" and
// "Priority:", the steps, then Edit and Delete, Edit giving two lists with Save and Cancel. The
// website's drew no title, an uppercase grey strip of columns each in a colour band, cards with a
// coloured bar at their left and the priority in bold capitals, tick boxes of its own, a drawer
// over a darkened page with rows of move-to and priority buttons, a pop-up form, and page colours
// of its own.
//
// Run: node --test scripts/tests/tasks-look-web.test.js
//
// What it proves:
//  1. The top of the board is the app's: the title, Hide suggestions and + New Task, the kinds as
//     the shared tabs, the line saying who can see them, Search: and Priority: before their boxes.
//  2. The columns and cards are the app's, and Priority: shows only the tasks of the one picked
//     (no suggestions meanwhile, as the app's).
//  3. A suggested card is the app's: the label and count, the title, the purpose, the thin bar,
//     the steps as the shared check boxes, Add to my tasks the shared secondary button.
//  4. The details are the app's: a side panel beside the board, Task Detail and X, the title, the
//     badge, Status: and Priority:, Edit and Delete; Edit gives the two lists, Save keeps them.
//  5. The website's own parts (Kanban and Quests, the scope tabs, the project picker, the new task
//     form, the quests) wear the same shared widgets, and the page has no bold, no colour of its
//     own and no style written into its markup.
//  6. On a phone the details take the board's place, as the app's (BUG-601), and X or the browser's
//     Back brings the board back where it was scrolled to; on a wide window Back is left alone.
//
// HOS_WEB_DIR points the web checks at another copy of web/ (used to see each one red).

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const ROOT = path.resolve(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const read = (p) => fs.readFileSync(p, 'utf8').replace(/\r\n/g, '\n');
const strip = (css) => css.replace(/\/\*[\s\S]*?\*\//g, '');

/** The body of the rule whose selector list is exactly `sel` in `css`. */
function rule(css, sel) {
  const re = /([^{}]+)\{([^{}]*)\}/g;
  let m;
  while ((m = re.exec(css))) if (m[1].trim().replace(/\s+/g, ' ') === sel) return m[2];
  return null;
}

const PAGE = read(path.join(WEB, 'pages', 'tasks.html'));
const CSS = strip((/<style>([\s\S]*?)<\/style>/.exec(PAGE) || [, ''])[1]);
const BODY = PAGE.slice(PAGE.indexOf('<body>'));
const APP = read(path.join(WEB, 'pages', 'tasks-app.js'));
const EN = JSON.parse(read(path.join(ROOT, 'data', 'i18n', 'en.json')));
const word = (k) => k.split('.').reduce((o, p) => (o && typeof o === 'object' ? o[p] : undefined), EN);

/** The start tag of the element with this id in the page. */
function tag(id) {
  const m = new RegExp('<[a-z0-9]+\\b[^>]*\\bid="' + id + '"[^>]*>').exec(BODY);
  assert.ok(m, 'the page has #' + id);
  return m[0];
}
const classes = (t) => ((/\bclass="([^"]*)"/.exec(t) || [, ''])[1]).split(/\s+/);
const isButton = (t, kind) => classes(t).includes('hos-button') && classes(t).includes(kind);

/**
 * Boot tasks-app.js as the browser does (node:vm, a stand-in DOM, the real words), with my own
 * tasks open and holding `tasks`, and the suggested chains `chains`; the elements it wrote, the
 * changes it asked for, and its context.
 */
async function bootTasks(tasks, chains) {
  const t = (k, vars) => {
    const v = word(k);
    let s = typeof v === 'string' ? v : k;
    for (const [n, x] of Object.entries(vars || {})) s = s.split('{{' + n + '}}').join(String(x));
    return s;
  };
  const els = {};
  const el = (id) => els[id] || (els[id] = {
    id, value: '', hidden: false, textContent: '', innerHTML: '', disabled: false, checked: false,
    style: { setProperty() {} }, dataset: {}, className: '', children: [], firstChild: null,
    classList: { _s: new Set(), add(c) { this._s.add(c); }, remove(c) { this._s.delete(c); }, toggle(c, on) { if (on === undefined ? !this._s.has(c) : on) this._s.add(c); else this._s.delete(c); }, contains(c) { return this._s.has(c); } },
    addEventListener() {}, setAttribute(a, v) { this['@' + a] = String(v); }, getAttribute(a) { return this['@' + a] === undefined ? null : this['@' + a]; },
    removeAttribute(a) { delete this['@' + a]; }, querySelector: () => null, querySelectorAll: () => [], focus() {}, remove() {}, insertBefore() {}, appendChild() {},
  });
  const doc = {
    getElementById: el, querySelector: () => null, querySelectorAll: () => [], addEventListener() {},
    body: { classList: el('_body').classList }, createElement: () => el('_made'),
  };
  const store = new Map();
  const list = {
    tasks: () => tasks,
    get: (id) => tasks.find((x) => x.id === id) || null,
    hasChain: (c) => tasks.some((x) => x.chain === c),
  };
  const ctx = {
    document: doc, console: { log() {}, info() {}, warn() {}, error() {}, debug() {} },
    location: { hash: '', host: 'localhost', protocol: 'https:', pathname: '/tasks', search: '' },
    localStorage: { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => store.set(k, String(v)), removeItem: (k) => store.delete(k) },
    i18n: { t, apply() {} }, fetch: () => Promise.reject(new Error('no network in tests')),
    setTimeout: () => 0, clearTimeout() {}, setInterval: () => 0, crypto: globalThis.crypto, Date, URLSearchParams,
    hosOn: { attr: (ev, code) => 'data-on-' + ev + '="' + code + '"', set() {}, ifSelf() {} },
    hosArg: (v) => JSON.stringify(v).replace(/"/g, "'"), hosNum: (n) => String(Number(n)),
    alert() {},
  };
  ctx.window = ctx;
  vm.createContext(ctx);
  vm.runInContext(read(path.join(WEB, 'pages', 'tasks-app.js')), ctx, { filename: 'pages/tasks-app.js' });
  for (let i = 0; i < 10; i++) await new Promise((r) => setImmediate(r));
  const changes = [];
  ctx.__list = list;
  ctx.__chains = chains || [];
  ctx.__changes = changes;
  vm.runInContext(`
    taskKind = 'mine';
    mineState = 'open';
    mine = { store: { list: __list } };
    suggestionChains = __chains;
    mineChange = (id, change) => { __changes.push([id, change]); };
    mineDelete = (id) => { __changes.push([id, 'deleted']); };
  `, ctx);
  return { el, ctx, t, changes, run: (code) => vm.runInContext(code, ctx) };
}

const task = (id, title, status, priority, extra) => Object.assign({ id, title, description: '', status, priority, labels: [], created_at: Date.now() - 60000 }, extra || {});
const WATER = {
  id: 'water', title: 'Water Independence', purpose: 'Never depend on a single water source you do not control.',
  steps: [
    { id: 'understand-consumption', title: 'Know how much water you use', description: 'Count it for a week.' },
    { id: 'filtration', title: 'Make any water safe to drink', description: 'Boil it or filter it.', how_to: 'water-filter' },
  ],
};

test("the top of the board is the app's: the title, Hide suggestions and + New Task, the kinds as tabs, who sees them, Search: and Priority:", () => {
  // The title: the page's own, at the title size (font_size_title), regular, in the text colour.
  assert.match(tag('tasks-heading'), /^<h1\b/, 'the board\'s title is the page\'s title');
  assert.match(tag('tasks-heading'), /data-i18n="tasks\.title"/, 'its words "Tasks", as the app\'s');
  const title = rule(CSS, '.tasks-title') || '';
  assert.match(title, /font-size:\s*var\(--text-3xl\)/, 'at the title size');
  assert.match(title, /color:\s*var\(--text\)/, 'in the text colour');

  // At its right, Hide suggestions (secondary) then + New Task (primary), as the app's header.
  assert.ok(isButton(tag('btn-new-task'), 'primary'), '+ New Task is the shared primary button: ' + tag('btn-new-task'));
  assert.ok(isButton(tag('btn-suggestions'), 'secondary'), 'Hide suggestions the shared secondary button: ' + tag('btn-suggestions'));
  assert.ok(BODY.indexOf('id="btn-suggestions"') < BODY.indexOf('id="btn-new-task"'), 'Hide suggestions before + New Task');
  assert.ok(BODY.indexOf('id="tasks-heading"') < BODY.indexOf('id="btn-suggestions"'), 'both after the title');

  // The kinds: widgets::Button::tab in a row, the shared tabs.
  const kinds = tag('kind-tabs');
  assert.ok(classes(kinds).includes('hos-tabs'), 'the kinds are the shared tab row: ' + kinds);
  assert.match(kinds, /role="tablist"/);
  for (const id of ['kind-mine', 'kind-board']) {
    assert.ok(isButton(tag(id), 'ghost'), id + ' is a shared tab (a ghost button)');
    assert.match(tag(id), /role="tab"/);
  }
  // Who can see them: the small size in the secondary colour.
  const who = rule(CSS, '.kind-who') || '';
  assert.match(who, /font-size:\s*var\(--text-sm\)/, 'who sees them, at the small size');
  assert.match(who, /color:\s*var\(--text-secondary\)/, 'in the secondary colour');

  // Search: and its box (widgets::search_bar), then Priority: and its list (the app's ComboBox).
  assert.match(BODY, /<label for="task-search"[^>]*data-i18n="common\.search_label"[^>]*>Search:<\/label>\s*<input [^>]*id="task-search"/, '"Search:" labels the box, before it');
  assert.ok(classes(tag('task-search')).includes('hos-text'), 'the shared text box');
  assert.doesNotMatch(tag('task-search'), /style=/, 'with no look of its own');
  assert.match(BODY, /<label for="priority-filter"[^>]*data-i18n="tasks\.priority_label"[^>]*>Priority:<\/label>\s*<select [^>]*id="priority-filter"/, '"Priority:" labels its list, before it');
  const pick = BODY.slice(BODY.indexOf('id="priority-filter"'), BODY.indexOf('</select>', BODY.indexOf('id="priority-filter"')));
  for (const [value, key] of [['', 'tasks.all'], ['low', 'tasks.priority_low'], ['medium', 'tasks.priority_medium'], ['high', 'tasks.priority_high'], ['critical', 'tasks.priority_critical']]) {
    assert.match(pick, new RegExp('<option value="' + value + '"[^>]*data-i18n="' + key.replace('.', '\\.') + '"'), 'the list offers ' + word(key));
  }
  assert.match(tag('priority-filter'), /data-i18n-tip="tasks\.priority_filter_hint"/, 'with the app\'s hint');

  // My tasks' Project: (tasks.rs: the names in data/tasks/default_projects.json), before Search:.
  assert.match(BODY, /<label for="mine-project-filter"[^>]*data-i18n="tasks\.project_label"[^>]*>Project:<\/label>\s*<select [^>]*id="mine-project-filter"/, 'My tasks have "Project:" and its list, as the app\'s');
  assert.ok(BODY.indexOf('id="mine-project-filter"') < BODY.indexOf('id="task-search"'), 'above Search:, as the app\'s');
  assert.match(tag('mine-project-filter'), /data-i18n-tip="tasks\.project_filter_hint"/, 'with the app\'s hint');
  assert.match(BODY.slice(BODY.indexOf('id="mine-project-filter"')), /^[^]*?<option value=""[^>]*data-i18n="tasks\.all_projects"/, 'All Projects first');
  assert.match(BODY, /<select id="f-mine-project"[^>]*data-i18n-tip="tasks\.new_project_hint"[^>]*><option value=""[^>]*data-i18n="tasks\.project_none"/, 'and the new task form picks one, None first');
  assert.match(APP, /fetch\('\/data\/tasks\/default_projects\.json'\)/, 'the names come from the app\'s data file');
});

test("the columns and cards are the app's, and Priority: shows only the tasks of the one picked", async () => {
  // A column's name at the heading size in the text colour, its count in a badge, a line under.
  const head = rule(CSS, '.col-header') || '';
  assert.match(head, /font-size:\s*var\(--text-xl\)/, 'the column\'s name at the heading size');
  assert.match(head, /color:\s*var\(--text\)/, 'in the text colour');
  assert.match(head, /border-bottom:\s*1px solid var\(--border\)/, 'with egui\'s line under it');
  assert.doesNotMatch(head, /background/, 'no colour band');
  const count = rule(CSS, '.col-count') || '';
  assert.match(count, /background:\s*var\(--bg-secondary\)/, 'the count in the app\'s badge colour');
  assert.match(count, /border-radius:\s*var\(--badge-radius\)/, 'with the badge corner');
  assert.doesNotMatch(CSS, /text-transform:\s*uppercase/, 'no uppercase anywhere on the page');

  const page = await bootTasks([
    task('a1', 'Plant the spring greens', 'todo', 'high', { labels: ['garden'], description: 'Rows of kale and chard.' }),
    task('a2', 'First Steps', 'todo', 'medium', { chain: 'water' }),
    task('a3', 'Ship the Laws page', 'done', 'low'),
  ], [WATER]);
  page.run('renderBoard()');
  const todo = page.el('col-backlog').innerHTML;
  const card = (/<div class="[^"]*\bhos-card\b[^"]*"[^>]*>[\s\S]*?Plant the spring greens[\s\S]*?(?=<div class="[^"]*\bhos-card\b|$)/.exec(todo) || [''])[0];
  assert.ok(card, 'a task is the shared card: ' + todo.slice(0, 300));
  assert.doesNotMatch(card.slice(0, card.indexOf('>')), /role="button"/, 'the card itself is no button: View opens it, as the app\'s');
  assert.match(card, /<span class="hos-badge sm[^"]*\bprio-high\b[^"]*"[^>]*>High<\/span>/, 'the priority as the app\'s small badge, in its colour');
  assert.ok(card.indexOf('Plant the spring greens') < card.indexOf('>High<'), 'the badge at the title\'s right');
  assert.match(card, /class="card-desc"[^>]*>Rows of kale and chard\.</, 'the description\'s start, small and muted');
  assert.match(card, /<span class="hos-badge sm info"[^>]*>garden<\/span>/, 'a label as the app\'s small badge in the info colour');
  assert.match(card, /<button [^>]*class="hos-button secondary"[^>]*data-i18n-tip="tasks\.view_hint"[^>]*>View<\/button>/, 'View, the shared secondary button with its hint');
  assert.doesNotMatch(card, /\bago\b|\d+s\b/, 'no age on the card, as the app\'s');
  assert.match(todo, /Steps: 0 of 2/, 'a task made from a chain says how far along its steps are');
  assert.match(page.el('col-in_progress').innerHTML, new RegExp(word('tasks.no_tasks_column')), 'an empty column says "No tasks", as the app\'s');
  assert.ok(page.el('count-backlog').textContent === '2', 'the count is the column\'s tasks, not the suggestions');

  // Priority: High shows only the high one, and no suggestions while it is set (they have none).
  page.el('priority-filter').value = 'high';
  page.run('renderBoard()');
  const high = page.el('col-backlog').innerHTML;
  assert.match(high, /Plant the spring greens/, 'the high task stays');
  assert.doesNotMatch(high, /First Steps/, 'the medium one goes');
  assert.doesNotMatch(page.el('col-done').innerHTML, /Ship the Laws page/, 'and the low one');
  assert.equal(page.run('visibleSuggestions().length'), 0, 'no suggestions while a priority is picked');

  // Project: garden shows only the tasks labelled garden, and no suggestions either.
  page.el('priority-filter').value = '';
  page.el('mine-project-filter').value = 'garden';
  page.run('renderBoard()');
  assert.match(page.el('col-backlog').innerHTML, /Plant the spring greens/, 'the garden task stays');
  assert.doesNotMatch(page.el('col-backlog').innerHTML, /First Steps/, 'the others go');
  assert.equal(page.run('visibleSuggestions().length'), 0, 'no suggestions while a project is picked');

  // My tasks not open (no identity here): the locked words alone, as the app's (tasks.rs returns
  // after them): the header's buttons, the filters, the form and the columns wait.
  page.run("mineState = 'none'; renderBoard()");
  assert.ok(page.el('_body').classList.contains('mine-closed'), 'the page says My tasks are closed');
  assert.equal(page.el('mine-locked').hidden, false, 'the locked words show');
  assert.equal(page.el('mine-locked').textContent, word('tasks.mine_locked_web'), 'in the page\'s words');
  assert.equal(page.el('col-backlog').innerHTML, '', 'not in a column');
  // The one difference (2026-12-22): the app always has an identity, a visitor here may not, so the
  // learn-by-doing cards show under the words (learn-by-doing-web.test.js sees them on the screen).
  assert.equal(page.el('mine-start').hidden, false, 'the learn-by-doing cards show');
  assert.match(CSS, /body\.kind-mine\.mine-closed \.mine-gate\s*\{\s*display:\s*none/, 'closed, what waits is hidden');
  for (const id of ['btn-suggestions', 'btn-new-task', 'mine-project-filter', 'task-search', 'priority-filter']) {
    const at = BODY.indexOf('id="' + id + '"');
    const holder = id.startsWith('btn-') ? tag(id) : BODY.slice(BODY.lastIndexOf('<div', at), at);
    assert.ok(classes(id.startsWith('btn-') ? holder : (/<div [^>]*>/.exec(holder) || [''])[0]).includes('mine-gate'), id + ' waits while My tasks are closed');
  }
  assert.ok(classes(tag('new-task-form')).includes('mine-gate'), 'and the form');
  assert.match(BODY, /<div class="kanban mine-gate">/, 'and the columns');
  page.run("mineState = 'open'; renderBoard()");
  assert.ok(!page.el('_body').classList.contains('mine-closed'), 'open, they come back');
  assert.equal(page.el('mine-locked').hidden, true, 'and the locked words go');
});

test("a suggested card is the app's: the label and count, the title, the purpose, the thin bar, the shared check boxes, Add to my tasks", async () => {
  const page = await bootTasks([], [WATER]);
  const html = page.run(`renderSuggestion(__chains[0], { 'water:understand-consumption': true })`);
  assert.match(html, /^<div class="card-suggested"/, 'the shared suggested card');
  assert.match(html, /<span class="card-suggested-label">Suggested<\/span>/, 'its label');
  assert.match(html, /1 of 2/, 'the count');
  assert.match(html, /class="sg-title"[^>]*>Water Independence</, 'the title');
  assert.match(html, /class="sg-purpose"[^>]*>Never depend/, 'the purpose');
  assert.match(html, /class="sg-bar"><span style="width:50%">/, 'the thin bar, half filled');
  const boxes = html.match(/<input type="checkbox" class="hos-check"[^>]*>/g) || [];
  assert.equal(boxes.length, 2, 'each step the shared check box: ' + html);
  assert.match(boxes[0], /\bchecked\b/, 'the ticked step ticked');
  assert.doesNotMatch(boxes[1], /\bchecked\b/, 'the other not');
  assert.match(boxes[0], /aria-label="Know how much water you use"/, 'named by its step, as the app\'s');
  assert.match(html, /<button type="button" class="hos-button secondary" data-add="water"[^>]*>Add to my tasks<\/button>/, 'Add to my tasks, the shared secondary button');
  // An open step's Go there and the how-to: the app's small secondary buttons.
  page.run(`suggestionOpen.water = 'filtration'`);
  const open = page.run(`renderSuggestion(__chains[0], {})`);
  assert.match(open, /<a class="hos-button secondary small"[^>]*href="\/how-to#water-filter"[^>]*>Open the how-to<\/a>/, 'the how-to, a small secondary button');
  const small = rule(CSS, '.hos-button.small') || '';
  assert.match(small, /font-size:\s*var\(--text-sm\)/, 'the app\'s small button writes at the small size');
});

test("the details are the app's: a side panel beside the board, Task Detail and X, the title, Status: and Priority:, Edit and Delete", async () => {
  // A side panel 280 to 360 wide in the side panel colour with its 12 point margin, beside the
  // board (egui::Panel::right), not a drawer over a darkened page.
  const panel = rule(CSS, '#detail-panel') || '';
  assert.match(panel, /background:\s*var\(--bg-sidebar\)/, 'in the side panel colour');
  assert.match(panel, /padding:\s*12px/, 'with its 12 point margin');
  assert.match(panel, /min-width:\s*280px/, 'at least 280 points wide');
  assert.match(panel, /max-width:\s*360px/, 'at most 360');
  assert.match(panel, /border-left:\s*1px solid var\(--border\)/, 'egui\'s line at its edge');
  assert.doesNotMatch(panel, /position:\s*(fixed|absolute)/, 'beside the board, not over it');
  assert.doesNotMatch(BODY, /detail-overlay/, 'no darkened page under it');
  assert.ok(BODY.indexOf('id="detail-panel"') > BODY.indexOf('id="board-area"') && BODY.indexOf('id="detail-panel"') < BODY.indexOf('id="quests-content"'), 'it sits beside the board');
  assert.match(tag('detail-heading'), /data-i18n="tasks\.detail_title"/, '"Task Detail" heads it');
  assert.match(rule(CSS, '.detail-heading') || '', /font-size:\s*var\(--text-xl\)/, 'at the heading size');
  assert.ok(isButton(tag('detail-close'), 'secondary'), 'X is the shared secondary button: ' + tag('detail-close'));
  const titleCss = rule(CSS, '.detail-title') || '';
  assert.match(titleCss, /font-size:\s*var\(--text-3xl\)/, 'the task\'s title at the title size');
  assert.match(titleCss, /color:\s*var\(--accent\)/, 'in the accent');

  const page = await bootTasks([task('a1', 'First Steps', 'todo', 'medium', { chain: 'water' })], [WATER]);
  page.run(`openMineDetail('a1')`);
  assert.equal(page.el('detail-panel').hidden, false, 'the panel shows');
  assert.equal(page.el('detail-title').textContent, 'First Steps');
  assert.match(page.el('detail-badges').innerHTML, /<span class="hos-badge sm prio-medium">Medium<\/span>/, 'the priority\'s badge');
  const rows = page.el('detail-rows').innerHTML;
  assert.match(rows, /Status:<\/span>\s*<span[^>]*>Todo<\/span>/, 'Status: Todo');
  assert.match(rows, /Priority:<\/span>\s*<span[^>]*>Medium<\/span>/, 'Priority: Medium');
  assert.match(page.el('detail-steps').innerHTML, /class="hos-check"/, 'the chain\'s steps, tickable');
  const acts = page.el('detail-actions').innerHTML;
  assert.match(acts, /<button class="hos-button primary"[^>]*data-on-click="editDetail\(\)"[^>]*>Edit<\/button>/, 'Edit, primary');
  assert.match(acts, /<button class="hos-button danger"[^>]*>Delete<\/button>/, 'Delete, danger');
  assert.doesNotMatch(page.el('detail-meta').innerHTML || '', /\S/, 'no other rows for a task of mine, as the app\'s');

  // Edit: two lists, then Save and Cancel; Save keeps what was picked.
  page.run('editDetail()');
  const editing = page.el('detail-rows').innerHTML;
  assert.match(editing, /<select id="detail-status-select" class="hos-select"[^>]*data-i18n-tip="tasks\.edit_status_hint"/, 'Status: becomes a list');
  assert.match(editing, /<select id="detail-priority-select" class="hos-select"[^>]*data-i18n-tip="tasks\.edit_priority_hint"/, 'and Priority:');
  const saving = page.el('detail-actions').innerHTML;
  assert.match(saving, /<button class="hos-button primary"[^>]*data-on-click="saveDetailEdit\(\)"[^>]*>Save<\/button>/, 'Save, primary');
  assert.match(saving, /<button class="hos-button secondary"[^>]*data-on-click="cancelDetailEdit\(\)"[^>]*>Cancel<\/button>/, 'Cancel, secondary');
  page.el('detail-status-select').value = 'done';
  page.el('detail-priority-select').value = 'high';
  page.run('saveDetailEdit()');
  assert.deepEqual(page.changes, [['a1', { status: 'done', priority: 'high' }]], 'Save changes the task as picked');
  assert.match(page.el('detail-actions').innerHTML, />Edit</, 'and the panel reads again');
  page.run('editDetail(); cancelDetailEdit()');
  assert.equal(page.changes.length, 1, 'Cancel changes nothing');
  page.run('closeDetail()');
  assert.equal(page.el('detail-panel').hidden, true, 'X closes the panel');

  // A board task: the same panel, with the board's own parts (its number, when it was made, the
  // test votes as the shared buttons), and its Edit also asks who does it, sent in one update.
  page.run(`
    taskKind = 'board';
    allTasks = [{ id: 7, title: 'Wire the relay', description: 'Both ends.', status: 'testing', priority: 'critical', assignee: 'Sam', labels: '["scope:city","ui"]', created_at: Date.now() - 60000 }];
    __sent = [];
    taskWs = { send: (m) => __sent.push(JSON.parse(m)) };
    whenTaskWsBound = async () => true;
    openDetail(7);
  `);
  assert.equal(page.el('detail-panel').hidden, false, 'View on a board card opens the same panel');
  assert.match(page.el('detail-badges').innerHTML, /<span class="hos-badge sm prio-critical">Critical<\/span>/, 'its priority badge');
  assert.match(page.el('detail-rows').innerHTML, /Assignee:<\/span>\s*<span>Sam<\/span>/, 'who does it, as the app\'s row');
  assert.match(page.el('detail-desc').innerHTML, /<div class="hos-card detail-desc">Both ends\.<\/div>/, 'the description in a card');
  assert.match(page.el('detail-labels').innerHTML, /<span class="hos-badge sm info">ui<\/span>/, 'its labels (not its scope)');
  assert.equal(page.el('detail-id').textContent, word('tasks.task_id_label') + ' #7', 'its number, as the app\'s "Task ID: #7"');
  assert.match(page.el('detail-meta').innerHTML, new RegExp(word('tasks.created')), 'when it was made');
  const votes = page.el('detail-test-panel').innerHTML;
  assert.match(votes, /<button class="hos-button secondary" [^>]*castOwnerVote\(7,'pass'\)/, 'the test votes are the shared buttons');
  assert.doesNotMatch(votes, /style=/, 'with no look of their own');
  assert.doesNotMatch(page.el('detail-actions').innerHTML, /Delete/, 'no Delete on the board, as the app\'s');
  page.run('editDetail()');
  const boardEdit = page.el('detail-rows').innerHTML;
  assert.match(boardEdit, /<label for="detail-status-select">Status:<\/label>/, 'boardEdit, the row\'s words label its list');
  assert.match(boardEdit, /<option value="testing" selected>/, 'the board\'s four statuses, Testing among them');
  assert.match(boardEdit, /<label for="detail-assignee-input">Assignee:<\/label> <input id="detail-assignee-input" class="hos-text"[^>]*value="Sam"/, 'and who does it, the shared text box');
  page.el('detail-status-select').value = 'done';
  page.el('detail-priority-select').value = 'high';
  page.el('detail-assignee-input').value = 'Ana';
  await page.run('saveDetailEdit()');
  assert.deepEqual(page.run('JSON.stringify(__sent)'), JSON.stringify([{ type: 'task_update', task_id: 7, status: 'done', priority: 'high', assignee: 'Ana' }]), 'Save sends all three in one update to the relay');
  assert.match(page.el('detail-rows').innerHTML, /Done<\/span>[\s\S]*High<\/span>[\s\S]*Ana<\/span>/, 'and the panel shows them at once');
});

test("the website's own parts wear the shared widgets, and the page has no bold, no colour of its own and no style in its markup", () => {
  // Kanban and Quests: the shared tab row.
  const views = /<div [^>]*class="[^"]*\bhos-tabs\b[^"]*\bview-tabs\b[^"]*"[^>]*>([\s\S]*?)<\/div>/.exec(BODY);
  assert.ok(views, 'Kanban and Quests are the shared tab row');
  assert.match(views[0], /role="tablist"/);
  assert.equal((views[1].match(/class="hos-button ghost[^"]*"[^>]*role="tab"/g) || []).length, 2, 'each a shared tab');
  // The scope tabs (the board's own, from data/tasks/scopes.json) are shared tabs too.
  assert.ok(classes(tag('scope-tabs')).includes('hos-tabs'), 'the scope tabs are the shared tab row');
  assert.match(APP, /class="hos-button ghost scope-tab"[^`]*role="tab"/, 'each scope a shared tab');
  // The project picker is the app's list box; + New Project the secondary button.
  assert.ok(classes(tag('project-selector-btn')).includes('hos-select'), 'the project picker looks like the app\'s list');
  assert.match(BODY, /class="hos-button secondary"[^>]*data-on-click="openProjectModal\(\)"/, '+ New Project the shared secondary button');
  // The new task form: a card in the page above the columns, as the app's, not a pop-up.
  const form = tag('new-task-form');
  assert.ok(classes(form).includes('hos-card'), 'the new task form is the shared card: ' + form);
  assert.ok(BODY.indexOf('id="new-task-form"') < BODY.search(/class="kanban\b/), 'above the columns');
  assert.doesNotMatch(BODY, /class="modal-overlay"/, 'no pop-up for it');
  assert.ok(isButton(tag('btn-submit'), 'primary'), 'Create is the shared primary button');
  assert.match(tag('btn-submit'), /data-i18n="tasks\.create"/, 'its words the app\'s "Create"');
  for (const id of ['f-title', 'f-desc', 'f-labels']) assert.ok(classes(tag(id)).includes('hos-text'), id + ' is the shared text box');
  // The quests: a side panel and cards as Notes', the shared buttons, check boxes and text box.
  assert.match(rule(CSS, '#quest-sidebar') || '', /background:\s*var\(--bg-sidebar\)/, 'the quests\' side panel in the side panel colour');
  assert.ok(isButton(tag('add-quest-btn'), 'success'), '+ Add Quest the shared success button');
  assert.ok(classes(tag('quest-search')).includes('hos-text'), 'the quest search the shared text box');
  assert.match(APP, /<input type="checkbox" class="hos-check"[^\n]*quest_toggleDone/, 'a quest\'s tick the shared check box');
  assert.match(APP, /class="quest-card hos-card/, 'a quest the shared card');

  // No bold, no colour of the page's own, no style written into the markup.
  assert.doesNotMatch(CSS, /font-weight:\s*(bold|[6-9]00)/, 'no bold: the app draws none');
  assert.doesNotMatch(CSS, /#[0-9a-fA-F]{3,8}\b|rgba?\(/, 'no colour of the page\'s own: theme tokens only');
  assert.doesNotMatch(CSS, /--(tk|col)-[a-z-]+\s*:/, 'no page colours');
  assert.doesNotMatch(CSS, /--bg-panel\s*:/, 'and the theme\'s panel colour is not redefined');
  assert.doesNotMatch(BODY.replace(/style="display:none"/g, ''), /\bstyle="/, 'no style in the markup but display:none');
  assert.doesNotMatch(BODY, /stroke="#|fill="#/, 'the spiral drawn in the theme\'s colour');
  // The script writes no colour into a style (a project's or a scope's own colour is the person's
  // or the data's, carried as a custom property), and the old priority colours are gone.
  assert.doesNotMatch(APP, /style="[^"]*#[0-9a-fA-F]{3,6}|\.style\.(background|color|borderColor)\s*=|cssText|priorityColor/, 'the script writes no colours of its own');
  assert.doesNotMatch(APP, /font-weight|text-transform/, 'and draws no bold or capitals');
});

const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const skip = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser() ? false : 'no browser found here';

test("on a phone a task's details take the board's place, and X or Back returns to it where it was", { skip }, async () => {
  const server = await PW.serve(), browser = await PW.openBrowser();
  try {
    const at = async (width) => {
      const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
      const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
      await browser.cdp('Page.enable', {}, sessionId);
      await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 900, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
      await browser.cdp('Emulation.setCPUThrottlingRate', { rate: 6 }, sessionId); // a slow phone: the browser's own scroll after Back comes late
      // The board's tasks are the server's answer, so the page's own reading of it, which can come late, brings the same.
      const tasks = Array.from({ length: 14 }, (_, i) => ({ id: i + 1, title: 'Task ' + (i + 1), description: '', status: 'backlog', priority: 'high', assignee: '', labels: '[]', created_at: Date.now() }));
      await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: `(() => { const real = window.fetch; window.fetch = (u, i) => (new URL(u, location.href).pathname === '/api/tasks' ? Promise.resolve(new Response(${JSON.stringify(JSON.stringify({ tasks }))}, { status: 200, headers: { 'content-type': 'application/json' } })) : real(u, i)); })()` }, sessionId);
      await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/tasks` }, sessionId);
      return PW.run(browser.cdp, sessionId, async () => {
        const until = async (f, what) => { for (let i = 0; i < 300; i++) { let ok = false; try { ok = f(); } catch { /* not there yet */ } if (ok) return; await new Promise((r) => setTimeout(r, 50)); } throw new Error('never came: ' + what + ' ' + JSON.stringify({ ...now(), hidden: panel().hidden, h: document.documentElement.scrollHeight, restore: history.scrollRestoration, popped: window.popped, at: location.href })); };
        const rest = () => new Promise((r) => setTimeout(r, 600)); // a person's moment, and time for the browser's own late scroll
        window.popped = 0; addEventListener('popstate', () => { window.popped += 1; });
        const panel = () => document.getElementById('detail-panel'), tall = (q) => document.querySelector(q).offsetHeight;
        const now = () => ({ details: tall('#detail-panel') > 0, board: tall('#board-area') > 0, tabs: tall('.view-tabs') > 0, y: Math.round(scrollY), steps: history.length });
        await until(() => typeof setTaskKind === 'function' && window.i18n && document.querySelector('.nav-parts, .hub-nav, nav'), 'the page');
        setTaskKind('board');
        await until(() => allTasks.length === 14 && document.querySelectorAll('#board-area [data-id], #board-area .task-card').length >= 14, 'the cards');
        for (let tall = 0, same = 0; same < 10; await new Promise((r) => setTimeout(r, 50))) { const h = document.documentElement.scrollHeight; same = h === tall ? same + 1 : 0; tall = h; } // its last parts have come
        const d = {}; scrollTo(0, 400); await rest(); d.before = now();
        openDetail(3); await rest(); d.open = now(); d.wide = Math.round(panel().getBoundingClientRect().width);
        if (innerWidth <= 600) { history.back(); await until(() => panel().hidden, 'the board, by Back'); await rest(); d.back = now(); openDetail(3); await rest(); }
        document.getElementById('detail-close').click();
        await until(() => panel().hidden, 'the board, by X'); await rest();
        d.closed = now(); d.path = location.pathname;
        return d;
      });
    };
    const p = await at(412);
    assert.deepEqual([p.before.details, p.before.board, p.before.y > 300], [false, true, true], 'the board, scrolled down: ' + p.before.y);
    assert.deepEqual([p.open.details, p.open.board, p.open.tabs, p.open.y, p.wide], [true, false, false, 0, 412], 'the details alone, from their top, at the full width');
    assert.deepEqual([p.back.details, p.back.board, p.back.y], [false, true, p.before.y], "Back: the board where it was, and still on this page");
    assert.deepEqual([p.closed.details, p.closed.board, p.closed.y, p.path], [false, true, p.before.y, '/tasks'], 'X: the same');
    const w = await at(1280);
    assert.deepEqual([w.open.details, w.open.board, w.open.tabs], [true, true, true], 'on a wide window they stand beside the board');
    assert.equal(w.open.steps, w.before.steps, 'and Back is left alone');
    assert.ok(w.closed.board && !w.closed.details, 'X closes them');
  } finally { await browser.close(); server.close(); }
});

test('the checks can fail', () => {
  assert.equal(rule('.a { x: 1 }', '.b'), null, 'a rule the page lacks is not found');
  assert.throws(() => tag('no-such-element-here'), 'an element the page lacks fails');
  assert.deepEqual(classes('<b class="hos-button primary">'), ['hos-button', 'primary']);
  assert.ok(isButton('<b class="hos-button primary">', 'primary') && !isButton('<b class="btn-new">', 'primary'));
});
