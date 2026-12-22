/* ── Words ──
 * Every word this page shows comes from data/i18n/ by key, through
 * /shared/i18n.js, which tasks.html loads (with its English, i18n-en.js) before
 * this file; a test that runs this file loads the same two first
 * (scripts/tests/erase-sign-up-again.test.js). */

/* ── Fibonacci scope definitions ──
 * The taxonomy lives in data/tasks/scopes.json (infinite-of-x); boot() fetches
 * it before init(). The literal below is only the offline emergency fallback. */
let SCOPES = [
  { n:1,  key:'self',   label:'Self',   color:'#ff6b6b', desc:'Personal health, body, daily needs' },
  { n:8,  key:'city',   label:'City',   color:'#0fbcf9', desc:'Project level, HumanityOS (default)' },
  { n:55, key:'cosmos', label:'Cosmos', color:'#dfe6e9', desc:'Interstellar civilization' },
];
function defaultScope() {
  return SCOPES.find(s => s.key === 'city') || SCOPES[SCOPES.length - 1];
}

/* ── Skill XP curve (data/skills/xp_curve.json, the game's rule; this copy only if the fetch
 * fails, held to the file by scripts/tests/xp-curve-web.test.js, BUG-248) ── */
let XP_PER_LEVEL = [100,282,519,800,1118,1469,1852,2262,2700,3162];
let XP_BASE = 100;
/** XP to go from level L to L + 1: the table, then the game's rule past it (no top level). */
function xpToNext(level) { return XP_PER_LEVEL[level] || Math.floor(XP_BASE * Math.pow(level + 1, 1.5)); }

let allTasks = [];
// Default to 'city', which is where tasks with no explicit scope actually land
// (see getTaskScope) and what the create form pre-selects. Defaulting to
// 'cosmos' hid the common case and made the board look empty on load.
let activeScope = 'city';
let openDetailId = null; // track currently open detail drawer for real-time updates

/* ── The kinds of task (docs/design/tasks.md, 2026-11-02, BUG-217) ──
 * Two kinds, one shown at a time, each with a line saying who can see it:
 *  - My tasks (`taskKind` 'mine', first): kept in this browser only, encrypted,
 *    and carried to my other devices as sealed notes to myself through my own
 *    mailbox (/shared/mine-tasks.js). No server can read them. They need the
 *    identity Chat keeps in this browser (pq-relay-auth.js); the page reads the
 *    mailbox itself on its own signed-in socket.
 *  - This server's board ('board'): the server's tasks (allTasks below), public
 *    to its members; the relay decides who may change them (BUG-221).
 * The two are never merged. The last kind chosen is remembered in this browser. */
const TASK_KIND_KEY = 'hos_tasks_kind';
let taskKind = 'mine';
let mine = null;            // { store, ids } once my tasks are open
let mineState = 'opening';  // 'opening', 'open', or 'none' (no identity this page can open)
let mineFetchRef = null;    // this page's own mailbox fetch waiting for its page (the chat's rule, 10o O1)
let mineFetchAfter = 0;     // where that fetch started
let mineQueue = Promise.resolve(); // mail is taken one frame at a time, in the order it came

/* ── My tasks' projects (tasks.rs: TasksPageState.projects): the names in
 * data/tasks/default_projects.json, each a label on the task; Project: shows only the tasks with
 * the one picked, and the new task form adds the one picked. The board's projects are its own
 * (below). ── */
let mineProjects = [];

/** Put My tasks' project names into Project: and the new task form's list. */
function fillMineProjects() {
  for (const id of ['mine-project-filter', 'f-mine-project']) {
    const sel = document.getElementById(id);
    if (!sel || typeof document.createElement !== 'function') continue;
    while (sel.options && sel.options.length > 1) sel.remove(1);
    for (const name of mineProjects) {
      const o = document.createElement('option');
      o.value = name;
      o.textContent = name;
      sel.appendChild(o);
    }
  }
}

/** The project picked in My tasks' Project: ('' for All Projects). */
function mineProjectPicked() {
  return taskKind === 'mine' ? document.getElementById('mine-project-filter')?.value || '' : '';
}

/* ── Project state ── */
let activeProject = null;  // null = all projects, 'default' = uncategorized
let projects = [];
let editingProjectId = null; // non-null when editing an existing project

const PROJECT_COLORS = [
  '#4488ff', '#e53935', '#f0a500', '#4ec87a', '#a29bfe',
  '#0fbcf9', '#ff6b6b', '#ff9f43', '#ffd32a', '#05c46b',
  '#7f8fa6', '#e85d04', '#c8f', '#fa4', '#4cf',
];
const PROJECT_ICONS = ['📋', '🚀', '🏠', '🔧', '🎯', '🌍', '💡', '🎨', '📦', '🔬', '🏗️', '⚡', '🛡️', '📊', '🎮', '🌱'];

/* ── Init ── */
function init() {
  // A click on a task notice opens /tasks?task=<id> (notifications rung 3): that task, which is
  // a board task, opens on the board.
  const wanted = typeof URLSearchParams === 'function' && typeof location !== 'undefined'
    ? parseInt(new URLSearchParams(location.search || '').get('task'), 10) : NaN;
  try { if (localStorage.getItem(TASK_KIND_KEY) === 'board') taskKind = 'board'; } catch { /* storage blocked: My tasks first */ }
  if (wanted > 0) taskKind = 'board';
  applyKind();
  openMine();
  buildScopeTabs();
  buildScopeSelect();
  buildProjectColorPicker();
  buildProjectIconPicker();
  loadTasks().then(() => { if (wanted > 0 && allTasks.some(t => t.id === wanted)) openDetail(wanted); });
  loadProjects();
  loadSuggestions();
  // Suggested cards are redrawn into the first column, so their clicks are
  // caught once on the column itself (and on the detail drawer's steps).
  document.getElementById('col-backlog').addEventListener('click', onSuggestionClick);
  document.getElementById('mine-start').addEventListener('click', onSuggestionClick);
  document.getElementById('detail-steps').addEventListener('click', onSuggestionClick);
  // Connect to relay for real-time updates if user has an identity
  setTimeout(ensureTaskWs, 1000);
}

function buildScopeTabs() {
  const container = document.getElementById('scope-tabs');
  // Each scope a shared tab (widgets::Button::tab), its number in the scope's own colour.
  container.innerHTML = SCOPES.map(s => `
    <button class="hos-button ghost scope-tab" role="tab" aria-selected="${s.key === activeScope}"
            data-key="${s.key}" ${hosOn.attr('click', `setScope(${hosArg(s.key)})`)} data-i18n-tip="tasks.scope_tab_hint">
      <span class="scope-fib scope-ink" style="--scope-c:${s.color}">${s.n}</span>
      <span class="scope-label">${s.label}</span>
    </button>`).join('');
  i18n.apply(container);
}

function buildScopeSelect() {
  const sel = document.getElementById('f-scope');
  sel.innerHTML = SCOPES.map(s =>
    `<option value="${s.key}"${s.key === 'city' ? ' selected' : '' /* i18n-exempt: an attribute, not words */}>${s.n}·${s.label}, ${s.desc}</option>`
  ).join('');
}

function setScope(key) {
  activeScope = key;
  document.querySelectorAll('.scope-tab').forEach(t => t.setAttribute('aria-selected', String(t.dataset.key === key)));
  renderBoard();
  renderControls();
}

/* ── Data loading ── */
async function loadTasks() {
  try {
    const res = await fetch('/api/tasks');
    console.log('[tasks] HTTP', res.status);
    if (!res.ok) throw new Error('HTTP ' + res.status);
    const data = await res.json();
    allTasks = data.tasks || [];
    renderBoard();
    renderControls();
    renderProjectSelectorBtn();
  } catch (e) {
    console.error('[tasks] load error:', e);
    // The board could not be read; My tasks need no server, so they still show.
    if (taskKind === 'mine') { renderBoard(); return; }
    document.getElementById('col-backlog').innerHTML = `<div class="empty-col">⚠️ ${i18n.t('tasks.load_failed')}<br><small>${esc(e.message)}</small></div>`;
  }
}

/* ── Scope helpers ── */
function getTaskScope(task) {
  try {
    const labels = JSON.parse(task.labels || '[]');
    const sl = labels.find(l => l.startsWith('scope:'));
    return sl ? sl.replace('scope:', '') : 'city';
  } catch { return 'city'; }
}

function getNonScopeLabels(task) {
  // "scope:" and "chain:" labels are links the page reads, not tags a person wrote.
  try { return JSON.parse(task.labels || '[]').filter(l => !l.startsWith('scope:') && !l.startsWith('chain:')); }
  catch { return []; }
}

/** The learn-by-doing chain a task was added from (one of my own: its `chain`;
 *  a board task: its "chain:<id>" label), or null. */
function getTaskChain(task) {
  if (task && typeof task.chain === 'string') return suggestionChains.find(c => c.id === task.chain) || null;
  try {
    const l = JSON.parse(task.labels || '[]').find(x => x.startsWith('chain:'));
    return l ? suggestionChains.find(c => c.id === l.slice('chain:'.length)) || null : null;
  } catch { return null; }
}

/** The priority picked in Priority: ('' for All), as the app's priority list. */
function priorityPicked() {
  return document.getElementById('priority-filter')?.value || '';
}

function scopedTasks() {
  const q = (document.getElementById('task-search')?.value || '').trim().toLowerCase();
  const prio = priorityPicked();
  return allTasks.filter(t => {
    if (prio && t.priority !== prio) return false;
    // Project filter
    if (activeProject !== null) {
      const taskProject = t.project || 'default';
      if (taskProject !== activeProject) return false;
    }
    if (getTaskScope(t) !== activeScope) return false;
    if (!q) return true;
    return t.title.toLowerCase().includes(q) ||
           (t.description || '').toLowerCase().includes(q) ||
           (t.assignee || '').toLowerCase().includes(q);
  });
}

/* ── Render ── */
function renderBoard() {
  if (taskKind === 'mine') { renderMineBoard(); return; }
  const tasks = scopedTasks();
  // Whole-board empty state: a wall of "-" reads as broken. Say plainly what to
  // do. This board loads tasks from the server, so a logged-out or empty
  // visitor sees a friendly line instead of a void.
  const boardEl = document.getElementById('board') || document.getElementById('col-backlog')?.parentElement;
  if (!tasks.length && boardEl) {
    const anyAtAll = allTasks.length > 0;
    const msg = anyAtAll
      ? i18n.t('tasks.empty_scope')
      : i18n.t('tasks.empty_board');
    ['backlog','in_progress','testing','done'].forEach(status => {
      const c = document.getElementById('count-' + status);
      if (c) c.textContent = '0';
    });
    const first = document.getElementById('col-backlog');
    if (first) first.innerHTML = `<div class="empty-col">${esc(msg)}</div>`;
    ['in_progress','testing','done'].forEach(s => {
      const col = document.getElementById('col-' + s);
      if (col) col.innerHTML = '';
    });
    renderSuggestions();
    return;
  }
  ['backlog','in_progress','testing','done'].forEach(status => {
    const col = document.getElementById('col-' + status);
    const count = document.getElementById('count-' + status);
    const filtered = tasks.filter(t => t.status === status);
    count.textContent = filtered.length;
    if (!filtered.length) { col.innerHTML = emptyColumn(); return; }
    try {
      col.innerHTML = filtered.map(renderCard).join('');
      i18n.apply(col);
    } catch (e) {
      col.innerHTML = `<div class="empty-col">⚠️ ${i18n.t('tasks.render_error')}<br><small>${esc(e.message)}</small></div>`;
      console.error('renderCard error in', status, e);
    }
  });
  renderSuggestions();
}

function renderControls() {
  const scope = SCOPES.find(s => s.key === activeScope) || defaultScope();
  document.getElementById('scope-desc').innerHTML =
    `<strong class="scope-ink" style="--scope-c:${scope.color}">${scope.n}·${scope.label}</strong>: ${scope.desc}`;
  const tasks = scopedTasks();
  const ip = allTasks.filter(t => t.status === 'in_progress').length;
  // The counts are numbers, so their markup can ride in a word's placeholder.
  document.getElementById('stats-bar').innerHTML =
    `<span class="stat-pill">${i18n.t('tasks.stat_total', { n: `<span>${allTasks.length}</span>` })}</span>` +
    `<span class="stat-pill">${i18n.t('tasks.stat_visible', { n: `<span>${tasks.length}</span>` })}</span>` +
    `<span class="stat-pill">${i18n.t('tasks.stat_active', { n: `<span>${ip}</span>` })}</span>`;
}

/** An empty column says so, as the app's ("No tasks"). */
function emptyColumn() {
  return `<div class="empty-col">${esc(i18n.t('tasks.no_tasks_column'))}</div>`;
}

/** The priority's small badge in its colour (tasks.rs: badge_sm and priority_color). */
function priorityBadge(p) {
  const known = ['low', 'medium', 'high', 'critical'].includes(p) ? p : 'low';
  return `<span class="hos-badge sm prio-${known}">${esc(priorityName(p))}</span>`;
}

/**
 * A task as the app's card (tasks.rs draw_board, widgets::card): the title wrapping beside the
 * priority's badge, the description's first 80 letters small and muted, how far along a chain's
 * steps are, who does it, the labels as small badges, then the board's number and View, the one
 * way in (the card itself is not a button, as the app's is not). `more` is the board's own
 * badges (the scope, the test votes); `mineCard` picks which details View opens.
 */
function taskCard(task, labels, mineCard, more, number) {
  const desc = String(task.description || '');
  const short = [...desc].slice(0, 80).join('') + ([...desc].length > 80 ? '...' : '');
  const who = task.assignee ? `<div class="card-who">${esc(i18n.t('tasks.card_assignee', { name: task.assignee }))}</div>` : '';
  const tags = (more || '') + labels.slice(0, 3).map(l => `<span class="hos-badge sm info">${esc(l)}</span>`).join('');
  return `<div class="hos-card task-card">
    <div class="card-top"><span class="card-title">${esc(task.title || '')}</span>${priorityBadge(task.priority)}</div>
    ${desc ? `<div class="card-desc">${esc(short)}</div>` : ''}
    ${chainStepsLine(getTaskChain(task))}
    ${who}
    ${tags ? `<div class="card-tags">${tags}</div>` : ''}
    <div class="card-foot">${number ? `<span class="card-id">#${esc(number)}</span>` : ''}<button type="button" class="hos-button secondary" ${mineCard ? hosOn.attr('click', `openMineDetail(${hosArg(task.id)})`) : hosOn.attr('click', `openDetail(${hosNum(task.id)})`)} data-i18n-tip="tasks.view_hint">${esc(i18n.t('tasks.view'))}</button></div>
  </div>`;
}

/** One of the board's tasks: the card, with its scope and its test votes (the board's own). */
function renderCard(task) {
  const scope = SCOPES.find(s => s.key === getTaskScope(task)) || defaultScope();
  let tally = '';
  if (task.status === 'testing' || task.status === 'done') {
    const tv = loadVotes()[task.id] || {};
    const passes = (tv.community||[]).filter(v=>v.result==='pass').length + (tv.owner==='pass'?1:0);
    const fails  = (tv.community||[]).filter(v=>v.result==='fail').length + (tv.owner==='fail'?1:0);
    if (passes || fails) {
      tally = `<span class="test-tally">${esc(i18n.t('tasks.pass_count', { n: passes }))} · ${esc(i18n.t('tasks.fail_count', { n: fails }))}</span>`;
    } else if (task.status === 'testing') {
      tally = `<span class="test-tally">${esc(i18n.t('tasks.waiting_testing'))}</span>`;
    }
  }
  const more = `<span class="hos-badge sm scope-badge" style="--scope-c:${scope.color}">${scope.n}·${esc(scope.label)}</span>` + tally;
  return taskCard(task, getNonScopeLabels(task), false, more, String(task.id));
}

/* ── Suggested guides (2026-10-30) ──
 * The learn-by-doing chains (data/onboarding/quests.json) as SUGGESTED cards at
 * the top of the first column, or under the locked words for someone with no
 * identity here (their ticks need none): the twin of the desktop Tasks page
 * (src/gui/pages/tasks.rs, draw_suggestion), where they replaced a separate
 * "Learn by doing" side panel at the operator's request ("Shouldn't those be
 * cards in like the Todo section"). A step's tick is kept in this browser under
 * humanity_quest_progress, keyed "chain:step", the store the front door's Start here
 * reads too (pages/index-app.js).
 *
 * "Add to my tasks" makes the chain one of My tasks in one click (2026-11-02,
 * docs/design/tasks.md), as the desktop app does: kept in this browser and sent
 * sealed to my other devices, never readable by a server. Until then it opened
 * the server's New Task form, because this page was only the server's board.
 * The cards show on My tasks only, and a chain made into a task stays away
 * while that task exists. Once the chains become how-tos
 * (docs/design/how-to.md, increment 6) these cards are fed by how-tos instead. */
const SUGGEST_PROGRESS_KEY = 'humanity_quest_progress';
let suggestionChains = [];
let suggestionsShown = true;   // the Hide suggestions button; for this visit only
let suggestionOpen = {};       // chain id -> the step whose words are showing

function suggestionRead(key) {
  try { return JSON.parse(localStorage.getItem(key) || '{}') || {}; } catch { return {}; }
}
function suggestionWrite(key, value) {
  try { localStorage.setItem(key, JSON.stringify(value)); } catch { /* storage blocked: the change lasts this visit */ }
}

async function loadSuggestions() {
  try {
    const res = await fetch('/data/onboarding/quests.json');
    if (!res.ok) throw new Error('HTTP ' + res.status);
    const data = await i18n.texts('onboarding/quests.json', await res.json());
    suggestionChains = Array.isArray(data.chains) ? data.chains : [];
  } catch (e) {
    console.warn('[tasks] suggested guides not loaded:', e);
    suggestionChains = [];
  }
  renderBoard();
  reopenDetail();
}

/** The chains to suggest now: on My tasks only, not hidden, not already one of
 *  my tasks, and matching the search box. All of them while My tasks cannot open here. */
function visibleSuggestions() {
  // Not while a priority or a project is picked: a suggestion has neither, so it could never
  // match (tasks.rs).
  if (taskKind === 'mine' && mineState === 'none') return suggestionChains;
  if (!suggestionsShown || taskKind !== 'mine' || mineState !== 'open' || priorityPicked() || mineProjectPicked()) return [];
  const list = mine.store.list;
  const q = (document.getElementById('task-search')?.value || '').trim().toLowerCase();
  return suggestionChains.filter(c => {
    if (list.hasChain(c.id)) return false;
    if (!q) return true;
    return [c.title, c.purpose, ...c.steps.map(s => s.title)].some(w => String(w || '').toLowerCase().includes(q));
  });
}

/** How many of a chain's steps are ticked. */
function chainDone(chain, progress) {
  return chain.steps.filter(s => progress[chain.id + ':' + s.id]).length;
}

/** The "Steps: 1 of 4" line on a task added from a chain (empty for any other task). */
function chainStepsLine(chain) {
  if (!chain) return '';
  const done = chainDone(chain, suggestionRead(SUGGEST_PROGRESS_KEY));
  return `<div class="card-steps">${i18n.t('tasks.card_steps', { done, total: chain.steps.length })}</div>`;
}

/** A chain's steps (tasks.rs draw_steps): the shared check box and a title each; the open step
 *  also shows its words and where to do it, as small secondary buttons. Shared by the suggested
 *  card and the details panel. */
function renderChainSteps(chain, progress) {
  const open = suggestionOpen[chain.id];
  return chain.steps.map(s => {
    const ticked = !!progress[chain.id + ':' + s.id];
    const isOpen = open === s.id;
    let more = '';
    if (isOpen) {
      const outside = /^https?:/.test(s.link || '');
      const go = s.link
        ? `<a class="hos-button secondary small" href="${esc(s.link)}"${outside ? ' target="_blank" rel="noopener"' /* i18n-exempt: attributes */ : ''} data-i18n-tip="tasks.suggested_go_hint">${i18n.t('tasks.suggested_go')}</a>`
        : '';
      const howTo = s.how_to
        ? `<a class="hos-button secondary small" href="/how-to#${encodeURIComponent(s.how_to)}" data-i18n-tip="tasks.suggested_how_to_hint">${i18n.t('tasks.suggested_how_to')}</a>`
        : '';
      more = `<div class="sg-step-words">${esc(s.description)}</div>` + (go || howTo ? `<div class="sg-acts">${go}${howTo}</div>` : '');
    }
    return `<div class="sg-step${ticked ? ' done' : '' /* i18n-exempt: a class name */}">
      <input type="checkbox" class="hos-check" data-chain="${esc(chain.id)}" data-tick="${esc(s.id)}"${ticked ? ' checked' : '' /* i18n-exempt: an attribute */} aria-label="${esc(s.title)}" data-i18n-tip="tasks.suggested_tick_hint">
      <div class="sg-step-main">
        <button type="button" class="sg-step-title" data-chain="${esc(chain.id)}" data-step="${esc(s.id)}" aria-expanded="${isOpen}" data-i18n-tip="tasks.suggested_step_hint">${esc(s.title)}</button>
        ${more}
      </div>
    </div>`;
  }).join('');
}

/** One suggested card. */
function renderSuggestion(chain, progress) {
  const total = chain.steps.length;
  const done = chainDone(chain, progress);
  const count = done === total
    ? i18n.t('tasks.suggested_all_done', { total })
    : i18n.t('tasks.suggested_progress', { done, total });
  const pct = total ? Math.round(done / total * 100) : 0;
  return `<div class="card-suggested" data-suggestion="${esc(chain.id)}">
    <div class="sg-head">
      <span class="card-suggested-label">${i18n.t('tasks.suggested')}</span>
      <span class="sg-count${done === total ? ' all-done' : '' /* i18n-exempt: a class name */}">${count}</span>
    </div>
    <div class="sg-title">${esc(chain.title)}</div>
    <div class="sg-purpose">${esc(chain.purpose || '')}</div>
    <div class="sg-bar"><span style="width:${pct}%"></span></div>
    <div class="sg-steps">${renderChainSteps(chain, progress)}</div>
    ${mineState === 'none' ? '' /* no My tasks here to add it to */ : `<button type="button" class="hos-button secondary" data-add="${esc(chain.id)}" data-i18n-tip="tasks.suggested_add_hint">${i18n.t('tasks.suggested_add')}</button>`}
  </div>`;
}

/** Draw the suggested cards at the top of the first column (or take them away); under the locked
 *  words while My tasks cannot open here. */
function renderSuggestions() {
  const col = document.getElementById(taskKind === 'mine' && mineState === 'none' ? 'mine-start' : 'col-backlog');
  if (!col) return;
  let box = document.getElementById('suggested-cards');
  const chains = visibleSuggestions();
  if (!chains.length) { if (box) box.remove(); return; }
  if (!box) {
    box = document.createElement('div');
    box.id = 'suggested-cards';
    box.className = 'suggested-cards';
  }
  // Always first, above the person's own tasks (renderBoard rewrites the rest); with no identity here,
  // under the line that says so.
  if (col.id === 'mine-start') col.appendChild(box);
  else if (col.firstChild !== box) col.insertBefore(box, col.firstChild);
  const progress = suggestionRead(SUGGEST_PROGRESS_KEY);
  box.innerHTML = chains.map(c => renderSuggestion(c, progress)).join('');
  i18n.apply(box);
}

/** The steps of a task added from a chain, in the detail drawer. */
function renderDetailSteps(task) {
  const el = document.getElementById('detail-steps');
  if (!el) return;
  const chain = task ? getTaskChain(task) : null;
  if (!chain) { el.innerHTML = ''; return; }
  el.innerHTML = `<span class="detail-label">${i18n.t('tasks.detail_steps')}</span>` +
    `<div class="sg-steps">${renderChainSteps(chain, suggestionRead(SUGGEST_PROGRESS_KEY))}</div>`;
  i18n.apply(el);
}

/** Clicks on a suggested card or on the drawer's steps (one listener each). */
function onSuggestionClick(e) {
  const tick = e.target.closest('[data-tick]');
  if (tick) {
    const key = tick.dataset.chain + ':' + tick.dataset.tick;
    const progress = suggestionRead(SUGGEST_PROGRESS_KEY);
    progress[key] = !progress[key];
    suggestionWrite(SUGGEST_PROGRESS_KEY, progress);
    renderBoard();
    if (openDetailId != null) renderDetailSteps(detailTask());
    return;
  }
  const step = e.target.closest('[data-step]');
  if (step) {
    const c = step.dataset.chain;
    suggestionOpen[c] = suggestionOpen[c] === step.dataset.step ? null : step.dataset.step;
    renderSuggestions();
    if (openDetailId != null) renderDetailSteps(detailTask());
    return;
  }
  const add = e.target.closest('[data-add]');
  if (add) suggestionAdd(add.dataset.add);
}

/** Add to my tasks: the chain becomes one of my own tasks, linked to it, in one
 *  click (never twice: a task made from it already adds nothing). */
function suggestionAdd(chainId) {
  const chain = suggestionChains.find(c => c.id === chainId);
  if (!chain || mineState !== 'open' || mine.store.list.hasChain(chain.id)) return;
  mineAdd({ title: chain.title, description: chain.purpose || '', chain: chain.id });
}

/** The Hide suggestions / Show suggestions button. */
function toggleSuggestions() {
  suggestionsShown = !suggestionsShown;
  const key = suggestionsShown ? 'tasks.hide_suggestions' : 'tasks.show_suggestions';
  setWords(document.getElementById('btn-suggestions'), key, i18n.t(key));
  renderSuggestions();
}

/* ── The new task form: a card above the columns, which + New Task shows and hides, as the
 * app's (tasks.rs: task_show_new_form). ── */
function toggleNewTask() {
  const form = document.getElementById('new-task-form');
  if (!form.hidden) { closeNewTask(); return; }
  form.hidden = false;
  document.getElementById('form-msg').innerHTML = '';
  document.getElementById('f-scope').value = activeScope;
  buildProjectSelect();
  document.getElementById('f-title').focus();
}

function closeNewTask() {
  document.getElementById('new-task-form').hidden = true;
}

/* ── Relay socket: live board updates + task edits ──
 * The relay binds a socket to a person only after proof of the key. The page
 * sends `identify` with the person's Dilithium3 public key, the relay replies
 * `identify_challenge {nonce}`, and the page signs
 *   "hum/identify/v2\n" + audience + "\n" + nonce + "\n" + public_key_hex
 * and returns `identify_response {sig_b64}` (src/relay/relay.rs, Inc3b). Until
 * that check passes the relay drops every task message on the socket without
 * a reply, and closes the socket after 30 seconds.
 * The key comes from the identity Chat keeps in this browser
 * (getPqIdentity in /shared/pq-relay-auth.js, derived by /chat/pq.js): the
 * same key Chat signs in with, and no WebCrypto Ed25519 is needed, so it also
 * works on older phone browsers. */
let taskWs = null;
let taskWsBound = false;     // true once the relay accepted the proof (its peer_list arrived)
let taskWsPending = null;    // resolve fn waiting for task_created confirmation
let taskWsWaiters = [];      // callbacks waiting for the socket to bind (true) or fail (false)
let taskWsRefusal = '';      // the relay's reason when it refused this page's sign-in
let taskWsRetryMs = 5000;    // reconnect delay, doubles up to a minute while the link keeps dropping
let taskWsRetryTimer = null;
let taskIdentity = null;     // { dilithiumPublicHex, dilithiumSecret } once derived

/**
 * The identify_response answering the relay's challenge on the socket opened at `socketUrl`, or null
 * if it could not be signed: pq.js pqIdentifyResponse, the sign-in signed over
 * `hum/identify/v2\n{audience}\n{nonce}\n{key}` for the address this page opened, never one the
 * server names (2026-11-21), and only for a nonce of a relay's shape.
 */
async function taskIdentifyResponse(identity, nonce, socketUrl) {
  if (!identity || !identity.dilithiumSecret || !identity.dilithiumPublicHex || !nonce) return null;
  if (typeof window.pqIdentifyResponse !== 'function') return null;
  return window.pqIdentifyResponse(identity.dilithiumSecret, identity.dilithiumPublicHex, socketUrl, nonce);
}

/** This browser's Dilithium3 identity, or null when Chat has not set one up here. */
async function loadTaskIdentity() {
  if (taskIdentity) return taskIdentity;
  if (typeof window.getPqIdentity !== 'function') return null;
  try { taskIdentity = await window.getPqIdentity(); } catch { taskIdentity = null; }
  return taskIdentity;
}

function settleTaskWsWaiters(ok) {
  const waiters = taskWsWaiters;
  taskWsWaiters = [];
  waiters.forEach(fn => fn(ok));
}

/** The relay said no: remember why, stop retrying, and close (it would hold the socket open 30s). */
function refuseTaskWs(ws, reason) {
  taskWsRefusal = reason || i18n.t('tasks.refused_default');
  console.warn('[tasks] sign-in refused:', taskWsRefusal);
  settleTaskWsWaiters(false);
  try { ws.close(); } catch {}
}

/** What to tell the person when an edit needs the signed-in socket and it is not there. */
function taskSignInHelp() {
  if (taskWsRefusal) return i18n.t('tasks.signin_refused', { reason: taskWsRefusal });
  if (!localStorage.getItem('humanity_key_backup')) {
    return i18n.t('tasks.signin_open_chat');
  }
  return i18n.t('tasks.signin_failed');
}

/** Resolves true once the socket is signed in, false if it cannot be (no identity, refused, timeout). */
function whenTaskWsBound(timeoutMs) {
  if (taskWs && taskWsBound && taskWs.readyState === WebSocket.OPEN) return Promise.resolve(true);
  return new Promise(resolve => {
    let done = false;
    const timer = setTimeout(() => finish(false), timeoutMs || 8000);
    function finish(ok) { if (done) return; done = true; clearTimeout(timer); resolve(ok); }
    taskWsWaiters.push(finish);
    if (!taskWs) {
      // A click is a fresh request, so an earlier refusal gets one more try.
      taskWsRefusal = '';
      clearTimeout(taskWsRetryTimer);
      ensureTaskWs().then(started => { if (!started) settleTaskWsWaiters(false); });
    }
  });
}

/** Open the socket and sign in. Resolves true if a socket is open or on its way, false if there is no identity. */
async function ensureTaskWs() {
  if (taskWs) return true;
  const id = await loadTaskIdentity();
  if (!id) return false;
  if (taskWs) return true; // another call opened it while the key was being derived
  const proto = location.protocol === 'https:' ? 'wss:' : 'ws:';
  const ws = new WebSocket(`${proto}//${location.host}/ws`);
  taskWs = ws;
  taskWsBound = false;
  ws.addEventListener('open', () => {
    // A placeholder name is never sent: the relay registers any real-looking
    // name to the key, so a made-up default would claim a name for this person.
    // The name is the one Chat saved in this browser ('humanity_name', written
    // by /chat/app.js and the profile editor). With none, the relay signs this
    // socket in under the name already registered to the key (2026-10-02), so
    // the board never shows the person to others as nameless.
    const name = (localStorage.getItem('humanity_name') || '').trim() || null;
    ws.send(JSON.stringify({ type: 'identify', public_key: id.dilithiumPublicHex, display_name: name }));
  });
  ws.addEventListener('message', e => {
    try {
      const m = JSON.parse(e.data);
      // ── Sign-in phase: nothing else counts until the relay accepts the proof ──
      if (!taskWsBound) {
        if (m.type === 'identify_challenge') {
          // A busy server may ask a newcomer for a short calculation too (/shared/puzzle.js,
          // docs/design/flood-defense.md); null is the person's Cancel.
          const answerP = (m.puzzle && window.HosPuzzle) ? window.HosPuzzle.forChallenge(m) : Promise.resolve(undefined);
          Promise.all([taskIdentifyResponse(id, m.nonce, ws.url), answerP]).then(([resp, answer]) => {
            if (answer === null) { refuseTaskWs(ws, i18n.t('puzzle.cancelled_refusal')); return; }
            if (!resp) { refuseTaskWs(ws, i18n.t('tasks.refused_sign_check')); return; }
            if (answer) resp.puzzle = answer;
            if (ws.readyState === WebSocket.OPEN) ws.send(JSON.stringify(resp));
          });
        } else if (m.type === 'peer_list') {
          // The relay sends peer_list first thing after it binds the socket.
          taskWsBound = true;
          taskWsRefusal = '';
          taskWsRetryMs = 5000;
          settleTaskWsWaiters(true);
          requestProjectList();
          mineSignedIn();
        } else if (m.type === 'account_erased') {
          // This identity's account was erased on this server (BUG-135): the relay remembers
          // that for a while and signs nothing up for it, then closes. A refusal, so the page
          // says why and waits for the next click instead of retrying every few seconds.
          // Coming back is the person's choice, made on the Chat page.
          refuseTaskWs(ws, m.partial === true
            ? i18n.t('tasks.refused_erase_unfinished')
            : i18n.t('tasks.refused_erased'));
        } else if (m.type === 'retry_later') {
          // A fault that passes (a database error while checking the name, 2026-11-29): the relay
          // closes the socket, and the close handler tries again with its backoff.
          return;
        } else if (m.type === 'name_taken' || m.type === 'name_held' || m.type === 'system') {
          // name_held (2026-11-29): the name cannot be used just now; a refusal with the server's
          // words, as name_taken, so the page says why instead of waiting.
          const text = String(m.message || '');
          // The flood defense's words for the owner's own door at its cap (src/relay/flood.rs TOO_MANY_OPENING): the relay closes the socket, and the close handler backs off.
          if (m.type === 'system' && text.startsWith('Too many connections are opening')) return;
          refuseTaskWs(ws, text);
        }
        return;
      }
      // My mailbox (my own tasks' notes, docs/design/tasks.md): a page of my own fetch, or live mail.
      if (m.type === 'dm_batch') { mineInOrder(() => mineTakeBatch(m)); return; }
      if (m.type === 'dm_new') { mineInOrder(() => mineTakeLive(m)); return; }
      if (m.type === 'resync') { mineInOrder(() => mineResync()); boardResync(); return; }
      // Resolve pending create promise
      if (m.type === 'task_created' && taskWsPending) { taskWsPending(m.task); taskWsPending = null; }
      if (m.type === 'system' && m.message && taskWsPending && !m.message.startsWith('__')) { taskWsPending(null, m.message); taskWsPending = null; }
      // Real-time board updates, add/update tasks without full reload
      if (m.type === 'task_created') {
        if (!allTasks.find(t => t.id === m.task.id)) { allTasks.push(m.task); renderBoard(); }
      }
      if (m.type === 'task_updated') {
        const idx = allTasks.findIndex(t => t.id === m.task.id);
        if (idx >= 0) { allTasks[idx] = { ...allTasks[idx], ...m.task }; } else { allTasks.push(m.task); }
        renderBoard();
        if (!document.getElementById('detail-panel').hidden && openDetailId === m.task.id) openDetail(m.task.id);
      }
      if (m.type === 'task_moved') {
        const t = allTasks.find(t => t.id === m.id);
        if (t) { t.status = m.status; renderBoard(); }
      }
      if (m.type === 'task_deleted') {
        allTasks = allTasks.filter(t => t.id !== m.id);
        renderBoard();
        if (openDetailId === m.id) closeDetail();
      }
      // Project real-time updates (the relay answers project_list with project_list_response)
      if (m.type === 'project_list_response') {
        projects = m.projects || [];
        renderProjectDropdown();
        renderProjectSelectorBtn();
      }
      if (m.type === 'project_created') {
        if (m.project && !projects.find(p => p.id === m.project.id)) {
          projects.push(m.project);
          renderProjectDropdown();
        }
      }
      if (m.type === 'project_updated') {
        if (m.project) {
          const idx = projects.findIndex(p => p.id === m.project.id);
          if (idx >= 0) projects[idx] = { ...projects[idx], ...m.project };
          else projects.push(m.project);
          renderProjectDropdown();
          renderProjectSelectorBtn();
        }
      }
      if (m.type === 'project_deleted') {
        projects = projects.filter(p => p.id !== m.id);
        if (activeProject === m.id) { activeProject = null; renderBoard(); renderControls(); }
        renderProjectDropdown();
        renderProjectSelectorBtn();
      }
      // Decode task_comment_added system messages
      if (m.type === 'system' && m.message && m.message.startsWith('__task_comment__:')) {
        try {
          const c = JSON.parse(m.message.slice('__task_comment__:'.length));
          const t = allTasks.find(t => t.id === c.task_id);
          if (t) t.comment_count = (t.comment_count || 0) + 1;
          if (openDetailId === c.task_id) loadTaskComments(c.task_id);
        } catch {}
      }
    } catch {}
  });
  ws.addEventListener('close', () => {
    if (taskWs !== ws) return;
    taskWs = null;
    taskWsBound = false;
    settleTaskWsWaiters(false);
    // After a refusal, retrying would only repeat it (and spend the relay's
    // per-connection allowance); the next click tries again instead.
    if (taskWsRefusal) return;
    clearTimeout(taskWsRetryTimer);
    taskWsRetryTimer = setTimeout(ensureTaskWs, taskWsRetryMs);
    taskWsRetryMs = Math.min(taskWsRetryMs * 2, 60000);
  });
  return true;
}

async function submitTask() {
  const title = document.getElementById('f-title').value.trim();
  const apiKey = document.getElementById('f-apikey').value.trim();
  const msg = document.getElementById('form-msg');

  if (!title) { msg.innerHTML = `<div class="msg-error">${i18n.t('tasks.title_required')}</div>`; return; }

  const rawLabels = document.getElementById('f-labels').value.trim();
  const labelArr = rawLabels ? rawLabels.split(/[,\uFF0C\u3001]/).map(l => l.trim()).filter(Boolean) : [];
  // On My tasks the form makes one of my own: kept here, sent sealed to my other
  // devices, nothing to the board (docs/design/tasks.md).
  if (taskKind === 'mine') {
    if (mineState !== 'open') { msg.innerHTML = `<div class="msg-error">${esc(i18n.t('tasks.mine_locked_web'))}</div>`; return; }
    // A new one of mine starts in Todo, its project (if one is picked) a label, as the app's.
    const project = document.getElementById('f-mine-project')?.value || '';
    if (project && !labelArr.includes(project)) labelArr.push(project);
    mineAdd({ title, description: document.getElementById('f-desc').value.trim(), priority: document.getElementById('f-priority').value, status: 'todo', labels: labelArr });
    document.getElementById('f-title').value = '';
    document.getElementById('f-desc').value = '';
    document.getElementById('f-labels').value = '';
    const projectList = document.getElementById('f-mine-project');
    if (projectList) projectList.value = '';
    closeNewTask();
    return;
  }
  labelArr.push('scope:' + document.getElementById('f-scope').value);

  const body = {
    title,
    description: document.getElementById('f-desc').value.trim(),
    priority: document.getElementById('f-priority').value,
    status: document.getElementById('f-status').value,
    labels: JSON.stringify(labelArr),
    project: document.getElementById('f-project').value || 'default',
  };
  const assignee = document.getElementById('f-assignee').value.trim();
  if (assignee) body.assignee = assignee;

  const btn = document.getElementById('btn-submit');
  btn.disabled = true;
  setWords(btn, 'tasks.creating', i18n.t('tasks.creating'));

  // Use API key if provided; otherwise use relay WebSocket (signed-in users).
  if (apiKey) {
    try {
      const res = await fetch('/api/tasks', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', 'Authorization': 'Bearer ' + apiKey },
        body: JSON.stringify(body),
      });
      const data = await res.json();
      if (!res.ok) throw new Error(data.message || 'HTTP ' + res.status);
      msg.innerHTML = `<div class="msg-success">✓ ${i18n.t('tasks.task_created', { id: data.id })}</div>`;
      setTimeout(() => { closeNewTask(); loadTasks(); }, 800);
    } catch(e) {
      msg.innerHTML = `<div class="msg-error">${i18n.t('tasks.error_message', { message: esc(e.message) })}</div>`;
    } finally {
      btn.disabled = false;
      setWords(btn, 'tasks.create', i18n.t('tasks.create'));
    }
  } else {
    // Relay WebSocket path: the socket must be signed in (see ensureTaskWs),
    // or the relay drops task_create without a word.
    if (!await whenTaskWsBound()) {
      msg.innerHTML = `<div class="msg-error">${esc(taskSignInHelp())}</div>`;
      btn.disabled = false;
      setWords(btn, 'tasks.create', i18n.t('tasks.create'));
      return;
    }
    try {
      const task = await new Promise((resolve, reject) => {
        taskWsPending = (task, err) => err ? reject(new Error(err)) : resolve(task);
        taskWs.send(JSON.stringify({ type: 'task_create', ...body }));
        setTimeout(() => { if (taskWsPending) { taskWsPending = null; reject(new Error('Timeout')); } }, 5000);
      });
      msg.innerHTML = `<div class="msg-success">✓ ${i18n.t('tasks.task_created', { id: task?.id || '?' })}</div>`;
      setTimeout(() => { closeNewTask(); loadTasks(); }, 800);
    } catch(e) {
      msg.innerHTML = `<div class="msg-error">${i18n.t('tasks.error_message', { message: esc(e.message) })}</div>`;
    } finally {
      btn.disabled = false;
      setWords(btn, 'tasks.create', i18n.t('tasks.create'));
    }
  }
}

/* ── A task's details (tasks.rs: the detail panel, egui::Panel::right): beside the board, "Task
 * Detail" and X, the title at the title size in the accent, the priority's badge, Status: and
 * Priority: (and who does it), the description in a card, a chain's steps, the labels, then Edit
 * (and Delete, for a task of mine). Edit turns Status: and Priority: into lists (the board's who
 * does it into a box) with Save and Cancel, as the app's. The board's own extras: its number, when
 * it was made, the test votes and the comments. One drawing for both kinds. ── */
let detailEditing = false;

/** The column names of the kind shown, in order. */
function detailStatuses() {
  return taskKind === 'mine' ? ['todo', 'in_progress', 'done'] : ['backlog', 'in_progress', 'testing', 'done'];
}

/** Draw the open task's details into the panel, and show it. */
function drawDetail() {
  const t = detailTask();
  if (!t) { closeDetail(); return; }
  const isMine = taskKind === 'mine';
  const put = (id, html) => {
    const el = document.getElementById(id);
    if (el) { el.innerHTML = html; i18n.apply(el); }
  };
  const statusOf = isMine ? mineStatusName : statusName;
  const row = (key, value) => `<div class="detail-row"><span>${esc(i18n.t(key))}</span> <span>${value}</span></div>`;
  // Editing, the row's words name its control (a label for it), for a screen reader too.
  const pickRow = (key, id, hint, values, nameOf, current) =>
    `<div class="detail-row"><label for="${id}">${esc(i18n.t(key))}</label> <select id="${id}" class="hos-select" data-i18n-tip="${hint}">${values.map(v =>
      `<option value="${v}"${v === current ? ' selected' : '' /* i18n-exempt: an attribute */}>${esc(nameOf(v))}</option>`).join('')}</select></div>`;

  document.getElementById('detail-title').textContent = t.title || '';
  let badges = priorityBadge(t.priority);
  if (!isMine) {
    const scope = SCOPES.find(s => s.key === getTaskScope(t)) || defaultScope();
    badges += `<span class="hos-badge sm scope-badge" style="--scope-c:${scope.color}">${scope.n}·${esc(scope.label)}</span>`;
  }
  put('detail-badges', badges);

  let rows;
  if (detailEditing) {
    rows = pickRow('tasks.status_label', 'detail-status-select', 'tasks.edit_status_hint', detailStatuses(), statusOf, t.status) +
      pickRow('tasks.priority_label', 'detail-priority-select', 'tasks.edit_priority_hint', ['low', 'medium', 'high', 'critical'], priorityName, t.priority);
    if (!isMine) {
      rows += `<div class="detail-row"><label for="detail-assignee-input">${esc(i18n.t('tasks.assignee_label'))}</label> <input id="detail-assignee-input" class="hos-text" type="text" value="${esc(t.assignee || '')}" placeholder="${esc(i18n.t('tasks.unassigned'))}" maxlength="80" data-i18n-tip="tasks.assignee_input_hint"></div>`;
    }
  } else {
    rows = row('tasks.status_label', esc(statusOf(t.status))) + row('tasks.priority_label', esc(priorityName(t.priority)));
    if (t.assignee) rows += row('tasks.assignee_label', esc(t.assignee));
  }
  put('detail-rows', rows);

  put('detail-desc', t.description
    ? `<span class="detail-label">${esc(i18n.t('tasks.description'))}</span><div class="hos-card detail-desc">${esc(t.description)}</div>`
    : '');
  renderDetailSteps(t);
  const labels = isMine ? (t.labels || []) : getNonScopeLabels(t);
  put('detail-labels', labels.length
    ? `<span class="detail-label">${esc(i18n.t('tasks.labels'))}</span><div class="detail-labels">${labels.map(l => `<span class="hos-badge sm info">${esc(l)}</span>`).join('')}</div>`
    : '');

  // The board's number for the task and when it was made (my own tasks' ids mean nothing to read).
  document.getElementById('detail-id').textContent = isMine ? '' : i18n.t('tasks.task_id_label') + ' #' + t.id;
  if (isMine) {
    put('detail-meta', '');
  } else {
    const created = t.created_at ? new Date(t.created_at).toLocaleString() : '-';
    const age = t.created_at ? i18n.t('tasks.time_ago', { time: timeAgo(t.created_at) }) : '';
    put('detail-meta', `<div class="detail-meta-row"><span>${esc(i18n.t('tasks.created'))}</span><span>${esc(created)}${age ? ' · ' + esc(age) : ''}</span></div>`);
  }

  let actions;
  if (detailEditing) {
    actions = `<button class="hos-button primary" ${hosOn.attr('click', 'saveDetailEdit()')} data-i18n-tip="tasks.save_edit_hint">${esc(i18n.t('common.save'))}</button>` +
      `<button class="hos-button secondary" ${hosOn.attr('click', 'cancelDetailEdit()')} data-i18n-tip="tasks.cancel_edit_hint">${esc(i18n.t('common.cancel'))}</button>`;
  } else {
    actions = `<button class="hos-button primary" ${hosOn.attr('click', 'editDetail()')} data-i18n-tip="tasks.edit_hint">${esc(i18n.t('common.edit'))}</button>`;
    if (isMine) actions += `<button class="hos-button danger" ${hosOn.attr('click', `mineDelete(${hosArg(t.id)})`)} data-i18n-tip="tasks.delete_mine_hint">${esc(i18n.t('common.delete'))}</button>`;
  }
  put('detail-actions', actions);

  put('detail-test-panel', !isMine && (t.status === 'testing' || t.status === 'done') ? renderTestPanel(t) : '');
  showDetailPanel();
}

/* On a phone, or a window as narrow, the details take the board's place until X or the browser's own
   Back, as the app's do (tasks.rs `details_panel`, BUG-601); wider, they stand beside the board and
   Back leaves the page. tasks.html hides the rest of the page then (body.task-open). */
let detailInHistory = false;
let boardScroll = null; // where the board was scrolled to when a phone's details covered it

function showDetailPanel() {
  const panel = document.getElementById('detail-panel');
  if (!panel.hidden) return;
  const narrow = !!window.matchMedia && window.matchMedia('(max-width: 600px)').matches;
  if (narrow) boardScroll = [window.scrollY, document.getElementById('kanban-content').scrollTop];
  panel.hidden = false;
  document.body.classList.add('task-open');
  if (!narrow) return;
  // The board's place is kept here: a browser's own scroll after Back comes late on a slow phone, to the
  // place it had noted, which may be older than this.
  history.scrollRestoration = 'manual';
  history.pushState(null, '');
  detailInHistory = true;
  window.scrollTo(0, 0);
  document.getElementById('kanban-content').scrollTop = 0;
}

/** Put the details away, and the board back where it was. */
function hideDetail() {
  document.getElementById('detail-panel').hidden = true;
  document.body.classList.remove('task-open');
  openDetailId = null;
  detailEditing = false;
  detailInHistory = false;
  if (!boardScroll) return;
  window.scrollTo(0, boardScroll[0]);
  document.getElementById('kanban-content').scrollTop = boardScroll[1];
  boardScroll = null;
}

if (window.addEventListener) window.addEventListener('popstate', () => {
  if (detailInHistory) hideDetail();
  history.scrollRestoration = 'auto';
});

/** View on one of the board's cards. */
function openDetail(id) {
  openDetailId = id;
  detailEditing = false;
  if (!allTasks.some(t => t.id === id)) return;
  drawDetail();
  loadTaskComments(id);
}

/** Edit: Status: and Priority: become lists, with Save and Cancel. */
function editDetail() {
  detailEditing = true;
  drawDetail();
}

/** Cancel: the task stays as it was. */
function cancelDetailEdit() {
  detailEditing = false;
  drawDetail();
}

/** Save: the task takes what was picked (one of mine at once; the board's through the relay). */
async function saveDetailEdit() {
  const t = detailTask();
  if (!t) { closeDetail(); return; }
  const status = document.getElementById('detail-status-select')?.value || t.status;
  const priority = document.getElementById('detail-priority-select')?.value || t.priority;
  if (taskKind === 'mine') {
    detailEditing = false;
    mineChange(t.id, { status, priority });
    drawDetail();
    return;
  }
  const assignee = (document.getElementById('detail-assignee-input')?.value || '').trim();
  if (!await whenTaskWsBound()) {
    alert(taskSignInHelp());
    return;
  }
  // One update for all three (msg_handlers.rs handle_raw_task_update reads each it is given).
  taskWs.send(JSON.stringify({ type: 'task_update', task_id: t.id, status, priority, assignee }));
  // Shown at once, the relay's word following (task_updated).
  Object.assign(t, { status, priority, assignee: assignee || null });
  detailEditing = false;
  renderBoard();
  drawDetail();
}

async function loadTaskComments(taskId) {
  const el = document.getElementById('detail-comments');
  if (!el) return;
  try {
    const res = await fetch(`/api/tasks/${taskId}/comments`);
    if (!res.ok) { el.innerHTML = ''; return; }
    const data = await res.json();
    const comments = data.comments || [];
    el.innerHTML = comments.length === 0 ? `<div class="comments-none">${esc(i18n.t('tasks.no_comments'))}</div>` :
      comments.map(c => `<div class="comment">
        <div class="comment-who">${esc(c.author_name)}</div>
        <div class="comment-words">${esc(c.content)}</div>
        <div class="comment-when">${esc(new Date(c.created_at * 1000).toLocaleString())}</div>
      </div>`).join('');
  } catch { el.innerHTML = ''; }
}

// The open task's comment: its Post button and the box's Enter (were inline handlers, which could
// name openDetailId; a page handler reaches only window names, and a top-level let is not one).
function submitOpenComment() {
  submitComment(openDetailId);
}
// The comment box: Enter posts the comment, Shift+Enter starts a new line.
function commentBoxKeydown(event) {
  if (event.key === 'Enter' && !event.shiftKey) {
    event.preventDefault();
    submitOpenComment();
  }
}

async function submitComment(taskId) {
  const input = document.getElementById('comment-input');
  const content = (input && input.value || '').trim();
  if (!content) return;
  input.disabled = true;
  if (await whenTaskWsBound()) {
    taskWs.send(JSON.stringify({ type: 'task_comment', task_id: taskId, content }));
    input.value = '';
    // Update comment count optimistically
    const t = allTasks.find(t => t.id === taskId);
    if (t) t.comment_count = (t.comment_count || 0) + 1;
    await new Promise(r => setTimeout(r, 500));
    await loadTaskComments(taskId);
  } else {
    alert(taskSignInHelp());
  }
  input.disabled = false;
  input.focus();
}

function closeDetail() {
  const back = detailInHistory;
  hideDetail();
  if (back) history.back(); // the step showDetailPanel took, so Back still leaves the page
}

/* ═══════════════════════════════════════════════════════════════
   My own tasks (docs/design/tasks.md rung 1, 2026-11-02)
   Kept in this browser, encrypted; carried to my other devices as
   sealed notes to myself (/shared/mine-tasks.js). The board's list
   never touches them.
   ═══════════════════════════════════════════════════════════════ */

/** The task the details panel shows: one of mine or one of the board's. */
function detailTask() {
  if (openDetailId == null) return null;
  if (taskKind === 'mine') return mine ? mine.store.list.get(openDetailId) : null;
  return allTasks.find(t => t.id === openDetailId) || null;
}

/** Draw the open details again, their task having changed. */
function reopenDetail() {
  if (openDetailId == null || document.getElementById('detail-panel').hidden) return;
  // Never undo what the person is picking: an edit under way keeps its lists (a task deleted
  // meanwhile still closes).
  if (detailEditing && detailTask()) return;
  if (taskKind === 'mine') openMineDetail(openDetailId); else openDetail(openDetailId);
}

/** Show `kind` ('mine' or 'board'), remember it in this browser, and draw. */
function setTaskKind(kind) {
  if ((kind !== 'mine' && kind !== 'board') || kind === taskKind) return;
  taskKind = kind;
  try { localStorage.setItem(TASK_KIND_KEY, kind); } catch { /* storage blocked: for this visit */ }
  closeDetail();
  applyKind();
  renderBoard();
  renderControls();
}

/** The page's parts for the kind shown: the switch, the line saying who can
 *  see it, the first column's name, the hints that name where a new task goes,
 *  and (by a class on the body) the parts that belong to the board only. */
function applyKind() {
  const isMine = taskKind === 'mine';
  if (document.body && document.body.classList) document.body.classList.toggle('kind-mine', isMine);
  for (const k of ['mine', 'board']) {
    const tab = document.getElementById('kind-' + k);
    if (!tab) continue;
    tab.setAttribute('aria-selected', String(taskKind === k));
  }
  const whoKey = isMine ? 'tasks.kind_mine_who' : 'tasks.kind_board_who';
  setWords(document.getElementById('kind-who'), whoKey, i18n.t(whoKey));
  const colKey = isMine ? 'tasks.status_todo' : 'tasks.status_backlog';
  setWords(document.getElementById('col-backlog-label'), colKey, i18n.t(colKey));
  const tip = (id, key) => {
    const el = document.getElementById(id);
    if (!el) return;
    el.setAttribute('data-i18n-tip', key);
    el.setAttribute('data-tip-desc', i18n.t(key));
  };
  tip('btn-new-task', isMine ? 'tasks.new_task_mine_hint' : 'tasks.new_task_hint');
  tip('btn-submit', isMine ? 'tasks.create_task_mine_hint' : 'tasks.create_task_hint');
  renderMineNotice();
}

/** Open my own tasks: the identity Chat keeps in this browser, the key they
 *  are kept under, and my DM keys, all from the same seed (pq-relay-auth.js). */
async function openMine() {
  try {
    const H = window.HosMineTasks;
    if (!H || typeof window.getPqTasksKey !== 'function' || typeof window.getPqDmKeys !== 'function' || !window.indexedDB) throw new Error('not on this page');
    const id = await loadTaskIdentity();
    const key = id && await window.getPqTasksKey();
    const dm = key && await window.getPqDmKeys();
    if (!id || !key || !dm) throw new Error('no identity this page can open');
    const store = await H.openStore(id.dilithiumPublicHex, key, window.indexedDB);
    await store.load();
    mine = { store, ids: { me: id.dilithiumPublicHex, dilithiumSecret: id.dilithiumSecret, kyberPublicB64: dm.kyberPublicB64, kyberSecret: dm.kyberSecret } };
    mineState = 'open';
  } catch (e) {
    console.info('[tasks] my own tasks are not open here:', e && e.message);
    mineState = 'none';
  }
  renderBoard();
  if (mineState === 'open') mineSignedIn();
}

/** Take the mail one frame at a time, in the order it came. */
function mineInOrder(fn) {
  const next = mineQueue.then(fn, fn);
  mineQueue = next.catch(() => {});
  return next;
}

/** The page's socket is signed in: send what waited, then read my mailbox
 *  from where this page last read on this server. */
function mineSignedIn() {
  if (mineState !== 'open' || !taskWs || !taskWsBound) return;
  const waiting = mine.store.list.unsent.slice();
  if (waiting.length) mineInOrder(() => mineSendKept(waiting));
  mineFetch(mine.store.list.hw[location.host] || 0);
}

/** Ask for my mailbox from after `after`, with a fresh ref: only the page carrying it is this page's. */
function mineFetch(after) {
  if (!taskWs || !taskWsBound || taskWs.readyState !== WebSocket.OPEN) { mineFetchRef = null; return; }
  const bytes = crypto.getRandomValues(new Uint8Array(12));
  mineFetchRef = 'tasks-' + Array.from(bytes, b => b.toString(16).padStart(2, '0')).join('');
  mineFetchAfter = Number(after) || 0;
  taskWs.send(JSON.stringify({ type: 'dm_fetch', after_id: mineFetchAfter, ref: mineFetchRef }));
}

/** A page of my mailbox. Every device of mine receives every page, so only
 *  this page's own counts; its task notes from me are merged in. */
async function mineTakeBatch(m) {
  if (mineState !== 'open' || !mineFetchRef || m.ref !== mineFetchRef) return;
  const myRef = mineFetchRef;
  const list = mine.store.list;
  let lastId = mineFetchAfter;
  let changed = false;
  for (const item of m.messages || []) {
    if (item.id > lastId) lastId = item.id;
    if (!item.content || item.door === 'org') continue; // door mail: the Organisations page's
    if (list.apply(await HosMineTasks.takeEnvelope(item.content, mine.ids))) changed = true;
  }
  if (lastId > (list.hw[location.host] || 0)) list.hw[location.host] = lastId;
  await mine.store.save();
  if (changed) { renderBoard(); reopenDetail(); }
  if (mineFetchRef !== myRef) return;
  if (m.done === false) { mineFetch(lastId); return; }
  mineFetchRef = null;
}

/** Live mail: a note from another of my devices shows at once. */
async function mineTakeLive(m) {
  if (mineState !== 'open' || !m.content) return;
  const list = mine.store.list;
  const changed = m.door !== 'org' && list.apply(await HosMineTasks.takeEnvelope(m.content, mine.ids)); // door mail: the Organisations page's
  // The read position moves on live mail only once this page's own fetch is
  // done (the chat's rule, 10o O1): rows before it may not have been read yet.
  // And only to the very next number (BUG-466, 2026-12-08; the chat's
  // handleDmNew): one past that means mail between was skipped on the way (a
  // socket behind the relay's broadcast channel), so my mailbox is fetched again
  // from the read position, whose page brings it and moves the position past it.
  const hw = list.hw[location.host] || 0;
  const id = Number(m.id);
  const moved = !mineFetchRef && id === hw + 1;
  const skipped = !mineFetchRef && id > hw + 1;
  if (moved) list.hw[location.host] = id;
  if (changed || moved) await mine.store.save();
  if (changed) { renderBoard(); reopenDetail(); }
  if (skipped) mineFetch(hw);
}

/** `resync` (BUG-466): this page's socket fell behind the relay's broadcast
 *  channel and the relay skipped what it missed: live mail (the last note too,
 *  which no later one would reveal) or a page of this page's fetch. My mailbox
 *  is fetched again from the read position, once it is open here. */
function mineResync() {
  if (mineState === 'open') mineFetch(mine.store.list.hw[location.host] || 0);
}

/** `resync` for the server's board (BUG-466 (1), 2026-12-08; the desktop asks again too,
 *  tasks.rs ask_board_again): a task made, changed, moved or deleted, a project, or a comment
 *  may have been among the frames skipped. The board is read again whole (`/api/tasks`, as when
 *  the page opened), the projects asked for again, and an open task's drawer drawn again from
 *  what came, its comments read again with it, or closed when its task is gone. A read that
 *  fails leaves the board shown as it is (loadTasks would put its error in place of a column). */
async function boardResync() {
  requestProjectList();
  try {
    const res = await fetch('/api/tasks');
    if (!res.ok) return;
    allTasks = (await res.json()).tasks || [];
  } catch (e) {
    console.warn('[tasks] read again failed:', e);
    return;
  }
  renderBoard();
  renderControls();
  renderProjectSelectorBtn();
  if (taskKind !== 'board' || openDetailId == null) return;
  if (allTasks.some(t => t.id === openDetailId)) reopenDetail(); else closeDetail();
}

/** The latest versions of `ids` as notes to myself, in my own mailbox. False
 *  when the socket is not signed in or a note could not be sealed. */
async function mineSend(ids) {
  const list = mine.store.list;
  const records = ids.map(id => list.record(id)).filter(Boolean);
  if (!records.length) return true;
  const open = () => taskWs && taskWsBound && taskWs.readyState === WebSocket.OPEN;
  if (!open()) return false;
  const ts = Date.now();
  for (const text of HosMineTasks.noteTexts(records)) {
    const put = await HosMineTasks.sealSelfNote(text, ts, mine.ids);
    if (!put || !open()) return false;
    taskWs.send(JSON.stringify(put));
  }
  return true;
}

/** Keep a change (marked unsent, so a closed page loses nothing), send it, then clear the mark. */
async function mineSendKept(ids) {
  const list = mine.store.list;
  list.markUnsent(ids);
  await mine.store.save();
  if (await mineSend(ids)) {
    list.unsent = list.unsent.filter(id => !ids.includes(id));
    await mine.store.save();
  }
  renderMineNotice();
}

/** The words for a problem with my saved tasks (/shared/mine-tasks.js openStore problem()), and their hints. */
const MINE_NOTICES = {
  kept: { words: 'tasks.mine_kept_aside_web', hint: 'tasks.mine_kept_aside_web_hint' },
  unreadable: { words: 'tasks.mine_unreadable_web', hint: 'tasks.mine_unreadable_web_hint' },
};

/** Say on My tasks, plainly, when my saved tasks did not open as they were: kept aside as a copy,
 *  or not readable just now (nothing is saved over them), and that tasks from my other devices
 *  come back as their notes arrive. Hidden otherwise. */
function renderMineNotice() {
  const el = document.getElementById('mine-notice');
  if (!el) return;
  const problem = mine && typeof mine.store.problem === 'function' ? mine.store.problem() : null;
  const notice = taskKind === 'mine' && problem ? MINE_NOTICES[problem.kind] : null;
  if (!notice) { el.style.display = 'none'; return; }
  setWords(el, notice.words, i18n.t(notice.words));
  el.setAttribute('data-i18n-tip', notice.hint);
  el.setAttribute('data-tip-desc', i18n.t(notice.hint));
  el.style.display = '';
}

/** A change made here: draw it, then keep and send it. */
function mineChanged(id) {
  renderBoard();
  reopenDetail();
  return mineInOrder(() => mineSendKept([id]));
}

/** A new task of my own: {title, description, priority, status, labels, chain}. Its id, or null. */
function mineAdd(fields) {
  if (mineState !== 'open') return null;
  const id = mine.store.list.add(fields, Date.now());
  mineChanged(id);
  return id;
}

function mineChange(id, change) {
  if (mineState === 'open' && mine.store.list.change(id, change, Date.now())) mineChanged(id);
}

function mineDelete(id) {
  if (mineState !== 'open' || !mine.store.list.remove(id, Date.now())) return;
  closeDetail();
  mineChanged(id);
}

/** A status's name on My tasks: its first column is To do (the board's is Backlog). */
function mineStatusName(s) {
  return s === 'todo' ? i18n.t('tasks.status_todo') : statusName(s);
}

/** My tasks' columns: the record's status, and the column it is drawn in. */
const MINE_COLUMNS = [['todo', 'backlog'], ['in_progress', 'in_progress'], ['done', 'done']];

/** Draw My tasks: three columns (no Testing: its votes are the board's), the suggestions first. */
function renderMineBoard() {
  const put = (col, html, n) => {
    const c = document.getElementById('col-' + col);
    if (c) { c.innerHTML = html; i18n.apply(c); }
    const k = document.getElementById('count-' + col);
    if (k) k.textContent = String(n);
  };
  put('testing', '', 0);
  renderMineNotice();
  // Not open: the locked words alone under the kinds, as the app's (tasks.rs returns after them);
  // the body's mine-closed hides the header's buttons, the filters, the form and the columns.
  const closed = mineState !== 'open';
  document.body.classList.toggle('mine-closed', closed);
  const locked = document.getElementById('mine-locked');
  if (locked) {
    locked.hidden = !closed;
    locked.textContent = closed ? i18n.t(mineState === 'opening' ? 'common.loading' : 'tasks.mine_locked_web') : '';
  }
  const start = document.getElementById('mine-start');
  if (start) start.hidden = mineState !== 'none';
  if (closed) {
    put('backlog', '', 0);
    put('in_progress', '', 0);
    put('done', '', 0);
    renderSuggestions();
    return;
  }
  const q = (document.getElementById('task-search')?.value || '').trim().toLowerCase();
  const prio = priorityPicked();
  const proj = mineProjectPicked();
  const tasks = mine.store.list.tasks()
    .filter(t => !prio || t.priority === prio)
    .filter(t => !proj || (t.labels || []).includes(proj))
    .filter(t => !q || [t.title, t.description, ...(t.labels || [])].some(w => String(w || '').toLowerCase().includes(q)));
  const none = !tasks.length && !visibleSuggestions().length;
  for (const [status, col] of MINE_COLUMNS) {
    const list = tasks.filter(t => t.status === status);
    const empty = col === 'backlog' && none ? `<div class="empty-col">${esc(i18n.t('tasks.empty_body'))}</div>` : emptyColumn();
    put(col, list.length ? list.map(renderMineCard).join('') : empty, list.length);
  }
  renderSuggestions();
}

/** One of my tasks as the app's card (its id is 32 hex, so it is safe in View's click). */
function renderMineCard(t) {
  return taskCard(t, t.labels || [], true, '', '');
}

/** View on one of my cards: its details (drawDetail). */
function openMineDetail(id) {
  const t = mine && mine.store.list.get(id);
  if (!t) { closeDetail(); return; }
  openDetailId = id;
  detailEditing = false;
  drawDetail();
}

/* ── Test votes ──
 * Kept in this browser's localStorage and nowhere else: they are never sent
 * to the server, so nobody else sees them. They used to carry an Ed25519
 * signature that nothing ever checked, and that failed silently on browsers
 * without WebCrypto Ed25519. A signature implies someone verifies it, so it is
 * gone, and the panel says plainly where the votes live. */
const VOTES_KEY = 'hos_task_votes';
function loadVotes() { try { return JSON.parse(localStorage.getItem(VOTES_KEY)) || {}; } catch { return {}; } }
function saveVotes(v) { localStorage.setItem(VOTES_KEY, JSON.stringify(v)); }

/**
 * Cast the owner/determining test vote on a task (this browser only).
 * Toggling the same result clears it.
 */
function castOwnerVote(taskId, result) {
  const v = loadVotes();
  if (!v[taskId]) v[taskId] = { owner: null, community: [] };
  v[taskId].owner = v[taskId].owner === result ? null : result;
  saveVotes(v);
  openDetail(taskId);
  renderBoard();
}

/**
 * Cast a tester vote (advisory, this browser only). Re-voting replaces the
 * previous one; voting the same result again clears it.
 */
function castCommunityVote(taskId, result) {
  const v = loadVotes();
  if (!v[taskId]) v[taskId] = { owner: null, community: [] };
  if (!Array.isArray(v[taskId].community)) v[taskId].community = [];
  const mine = v[taskId].community.find(x => x.device === '_local');
  if (mine && mine.result === result) {
    v[taskId].community = v[taskId].community.filter(x => x.device !== '_local');
  } else if (mine) {
    mine.result = result;
    mine.time = Date.now();
  } else {
    v[taskId].community.push({ device: '_local', result, time: Date.now() });
  }
  saveVotes(v);
  openDetail(taskId);
  renderBoard();
}

/**
 * Build the test-voting panel HTML for the task detail drawer.
 * Owner vote is the determining vote; community votes are advisory.
 */
function renderTestPanel(task) {
  const tv = loadVotes()[task.id] || { owner: null, community: [] };
  const ownerPass = tv.owner === 'pass';
  const ownerFail = tv.owner === 'fail';
  const community = tv.community || [];
  const cPass = community.filter(v=>v.result==='pass').length;
  const cFail = community.filter(v=>v.result==='fail').length;
  const totalPass = cPass + (ownerPass?1:0);
  const totalFail = cFail + (ownerFail?1:0);
  const mineVote = (community.find(v => v.device === '_local') || {}).result;
  // A vote's button: the shared secondary button, the one cast looking primary (Button::active).
  const cast = (on) => on ? 'hos-button secondary active' : 'hos-button secondary'; // i18n-exempt: class names
  const id = task.id;

  const communityRows = community.length
    ? community.map(v => `
        <div class="test-vote-item">
          <span class="hos-badge sm ${v.result === 'pass' ? 'success' : 'danger'}">${esc(i18n.t(v.result === 'pass' ? 'tasks.vote_pass' : 'tasks.vote_fail'))}</span>
          <span>${v.device === '_local' ? esc(i18n.t('tasks.vote_you')) : esc(v.name || i18n.t('tasks.vote_anonymous'))}</span>
          <span class="test-vote-time">${v.time ? esc(i18n.t('tasks.time_ago', { time: timeAgo(v.time) })) : ''}</span>
        </div>`).join('')
    : `<div class="test-note">${esc(i18n.t('tasks.no_votes'))}</div>`;

  return `
    <div class="test-panel">
      <span class="detail-label">${esc(i18n.t('tasks.test_results'))}</span>
      <div class="test-note">${esc(i18n.t('tasks.votes_local_note'))}</div>
      ${totalPass || totalFail
        ? `<div class="test-summary">
             <span class="test-summary-pass">${esc(i18n.t('tasks.pass_count', { n: totalPass }))}</span>
             <span class="test-summary-fail">${esc(i18n.t('tasks.fail_count', { n: totalFail }))}</span>
           </div>`
        : ''}
      <span class="detail-label">${esc(i18n.t('tasks.your_vote'))}</span>
      <div class="test-vote-row">
        <button class="${cast(ownerPass)}" ${hosOn.attr('click', `castOwnerVote(${hosNum(id)},'pass')`)} data-i18n-tip="tasks.owner_pass_hint">${esc(i18n.t('tasks.vote_pass'))}</button>
        <button class="${cast(ownerFail)}" ${hosOn.attr('click', `castOwnerVote(${hosNum(id)},'fail')`)} data-i18n-tip="tasks.owner_fail_hint">${esc(i18n.t('tasks.vote_fail'))}</button>
      </div>
      <div class="test-community-header">
        <span>${esc(i18n.t('tasks.tester_votes'))}</span>
        <span>${esc(i18n.t('tasks.pass_count', { n: cPass }))} · ${esc(i18n.t('tasks.fail_count', { n: cFail }))}</span>
      </div>
      ${communityRows}
      <div class="test-vote-row">
        <button class="${cast(mineVote === 'pass')}" ${hosOn.attr('click', `castCommunityVote(${hosNum(id)},'pass')`)} data-i18n-tip="tasks.tester_works_hint">${esc(i18n.t('tasks.vote_works'))}</button>
        <button class="${cast(mineVote === 'fail')}" ${hosOn.attr('click', `castCommunityVote(${hosNum(id)},'fail')`)} data-i18n-tip="tasks.tester_broken_hint">${esc(i18n.t('tasks.vote_broken'))}</button>
      </div>
    </div>`;
}

/* ═══════════════════════════════════════════════════════════════
   Projects, project selector, CRUD, filtering
   ═══════════════════════════════════════════════════════════════ */

/** Fetch projects from REST API */
async function loadProjects() {
  try {
    const res = await fetch('/api/projects');
    if (!res.ok) { console.warn('[projects] HTTP', res.status); return; }
    const data = await res.json();
    projects = data || [];
    renderProjectDropdown();
    renderProjectSelectorBtn();
  } catch (e) {
    console.warn('[projects] load error:', e);
  }
}

/** Also request project_list via WS once the socket is signed in */
function requestProjectList() {
  if (taskWs && taskWsBound && taskWs.readyState === WebSocket.OPEN) {
    taskWs.send(JSON.stringify({ type: 'project_list' }));
  }
}

/** Build the project select in the task create modal */
function buildProjectSelect() {
  const sel = document.getElementById('f-project');
  if (!sel) return;
  let html = `<option value="default">${i18n.t('tasks.project_general_default')}</option>`;
  projects.forEach(p => {
    const icon = p.icon || '📋';
    const selected = activeProject === p.id ? ' selected' : '';
    html += `<option value="${esc(p.id)}"${selected}>${icon} ${esc(p.name)}</option>`;
  });
  sel.innerHTML = html;
  // Pre-select active project if set
  if (activeProject && activeProject !== 'default') {
    sel.value = activeProject;
  }
}

/** Render the project selector button text/icon */
function renderProjectSelectorBtn() {
  const iconEl = document.getElementById('proj-btn-icon');
  const dotEl = document.getElementById('proj-btn-dot');
  const labelEl = document.getElementById('proj-btn-label');
  const countEl = document.getElementById('project-task-count');
  if (!iconEl || !dotEl || !labelEl) return;

  if (activeProject === null) {
    iconEl.textContent = '📋';
    dotEl.style.removeProperty('--proj-c');
    setWords(labelEl, 'tasks.all_projects', i18n.t('tasks.all_projects'));
    if (countEl) countEl.textContent = i18n.tn('tasks.task_count', allTasks.length);
  } else if (activeProject === 'default') {
    iconEl.textContent = '📋';
    dotEl.style.setProperty('--proj-c', 'var(--text-muted)');
    setWords(labelEl, 'tasks.project_general', i18n.t('tasks.project_general'));
    const cnt = allTasks.filter(t => !t.project || t.project === 'default').length;
    if (countEl) countEl.textContent = i18n.tn('tasks.task_count', cnt);
  } else {
    const proj = projects.find(p => p.id === activeProject);
    if (proj) {
      iconEl.textContent = proj.icon || '📋';
      if (proj.color) dotEl.style.setProperty('--proj-c', proj.color); else dotEl.style.removeProperty('--proj-c');
      // A project's own name is the person's words, not the page's: no key on it.
      labelEl.removeAttribute('data-i18n');
      labelEl.textContent = proj.name;
      const cnt = allTasks.filter(t => t.project === proj.id).length;
      if (countEl) countEl.textContent = i18n.tn('tasks.task_count', cnt);
    }
  }
}

/** Render the project dropdown menu */
function renderProjectDropdown() {
  const dd = document.getElementById('project-dropdown');
  if (!dd) return;
  let html = '';

  // All Projects option
  html += `<button class="project-dropdown-item${activeProject === null ? ' active' : ''}"
    ${hosOn.attr('click', `setActiveProject(null)`)} data-i18n-tip="tasks.all_projects_hint">
    <span class="proj-icon">📋</span>
    <span>${i18n.t('tasks.all_projects')}</span>
  </button>`;

  html += '<div class="project-dropdown-sep"></div>';

  // Default / General project
  const defaultCount = allTasks.filter(t => !t.project || t.project === 'default').length;
  html += `<button class="project-dropdown-item${activeProject === 'default' ? ' active' : ''}"
    ${hosOn.attr('click', `setActiveProject('default')`)} data-i18n-tip="tasks.project_general_hint">
    <span class="proj-icon">📋</span>
    <span class="proj-dot" style="--proj-c:var(--text-muted)"></span>
    <span>${i18n.t('tasks.project_general')}</span>
    <span class="proj-vis">${defaultCount}</span>
  </button>`;

  // User projects
  projects.forEach(p => {
    const icon = p.icon || '📋';
    const vis = p.visibility === 'private' ? '🔒' : p.visibility === 'members-only' ? '👥' : '';
    const cnt = p.task_count != null ? p.task_count : allTasks.filter(t => t.project === p.id).length;
    html += `<button class="project-dropdown-item${activeProject === p.id ? ' active' : ''}"
      ${hosOn.attr('click', `setActiveProject(${hosArg(p.id)})`)} ${hosOn.attr('contextmenu', `event.preventDefault();openProjectSettings(${hosArg(p.id)})`)} data-i18n-tip="tasks.project_item_hint">
      <span class="proj-icon">${icon}</span>
      <span class="proj-dot"${p.color ? ` style="--proj-c:${esc(p.color)}"` : '' /* i18n-exempt: an attribute */}></span>
      <span>${esc(p.name)}</span>
      <span class="proj-vis">${vis} ${cnt}</span>
    </button>`;
  });

  html += '<div class="project-dropdown-sep"></div>';

  // Create new project
  html += `<button class="project-dropdown-item create-item" ${hosOn.attr('click', `closeProjectDropdown();openProjectModal()`)} data-i18n-tip="tasks.new_project_button_hint">
    <span class="proj-icon">+</span>
    <span>${i18n.t('tasks.project_create_new')}</span>
  </button>`;

  dd.innerHTML = html;
  i18n.apply(dd);
}

function toggleProjectDropdown() {
  const dd = document.getElementById('project-dropdown');
  if (!dd) return;
  const isOpen = dd.classList.contains('open');
  if (isOpen) {
    closeProjectDropdown();
  } else {
    renderProjectDropdown();
    dd.classList.add('open');
    // Close on outside click
    setTimeout(() => {
      document.addEventListener('click', _closeDropdownOutside, { once: true, capture: true });
    }, 0);
  }
}

function closeProjectDropdown() {
  const dd = document.getElementById('project-dropdown');
  if (dd) dd.classList.remove('open');
}

function _closeDropdownOutside(e) {
  const sel = document.getElementById('project-selector');
  if (sel && !sel.contains(e.target)) {
    closeProjectDropdown();
  } else {
    // Re-add listener if click was inside
    setTimeout(() => {
      document.addEventListener('click', _closeDropdownOutside, { once: true, capture: true });
    }, 0);
  }
}

/** Set active project and re-render */
function setActiveProject(id) {
  activeProject = id;
  closeProjectDropdown();
  renderProjectSelectorBtn();
  renderBoard();
  renderControls();
}

/** Build color picker swatches in the project modal */
function buildProjectColorPicker() {
  const container = document.getElementById('pf-colors');
  if (!container) return;
  container.innerHTML = PROJECT_COLORS.map((c, i) =>
    `<div role="button" tabindex="0" class="color-swatch${i === 0 ? ' selected' : ''}" style="--swatch-c:${c}"
      data-color="${c}" aria-label="${i18n.t('tasks.color_swatch_label', { n: i + 1 })}" ${hosOn.attr('click', `selectProjectColor(this)`)} data-i18n-tip="tasks.color_swatch_hint"></div>`
  ).join('') + `<input type="color" value="${PROJECT_COLORS[0]}" id="pf-color-custom" class="color-custom"
    ${hosOn.attr('change', `selectProjectColorCustom(this.value)`)} title="${i18n.t('tasks.custom_color')}" data-i18n-tip="tasks.custom_color_hint">`;
  i18n.apply(container);
}

/** Build icon picker in the project modal */
function buildProjectIconPicker() {
  const container = document.getElementById('pf-icons');
  if (!container) return;
  container.innerHTML = PROJECT_ICONS.map((ic, i) =>
    `<div role="button" tabindex="0" class="icon-option${i === 0 ? ' selected' : '' /* i18n-exempt: a class name */}" data-icon="${ic}" ${hosOn.attr('click', `selectProjectIcon(this)`)} data-i18n-tip="tasks.icon_option_hint">${ic}</div>`
  ).join('');
  i18n.apply(container);
}

function selectProjectColor(el) {
  document.querySelectorAll('#pf-colors .color-swatch').forEach(s => s.classList.remove('selected'));
  el.classList.add('selected');
}

function selectProjectColorCustom(color) {
  document.querySelectorAll('#pf-colors .color-swatch').forEach(s => s.classList.remove('selected'));
  document.getElementById('pf-color-custom').value = color;
}

function selectProjectIcon(el) {
  document.querySelectorAll('#pf-icons .icon-option').forEach(s => s.classList.remove('selected'));
  el.classList.add('selected');
}

function getSelectedProjectColor() {
  const selected = document.querySelector('#pf-colors .color-swatch.selected');
  if (selected) return selected.dataset.color;
  return document.getElementById('pf-color-custom').value || PROJECT_COLORS[0];
}

function getSelectedProjectIcon() {
  const selected = document.querySelector('#pf-icons .icon-option.selected');
  return selected ? selected.dataset.icon : '📋';
}

/** Open the create/edit project modal */
function openProjectModal(existingId) {
  editingProjectId = existingId || null;
  const modal = document.getElementById('project-modal-overlay');
  const title = document.getElementById('project-modal-title');
  const btn = document.getElementById('btn-project-submit');
  const msg = document.getElementById('project-form-msg');
  if (msg) msg.innerHTML = '';

  if (editingProjectId) {
    const p = projects.find(x => x.id === editingProjectId);
    setWords(title, 'tasks.project_edit', i18n.t('tasks.project_edit'));
    setWords(btn, 'tasks.project_save_changes', i18n.t('tasks.project_save_changes'));
    if (p) {
      document.getElementById('pf-name').value = p.name;
      document.getElementById('pf-desc').value = p.description || '';
      // Select color
      document.querySelectorAll('#pf-colors .color-swatch').forEach(s => {
        s.classList.toggle('selected', s.dataset.color === p.color);
      });
      if (!document.querySelector('#pf-colors .color-swatch.selected')) {
        document.getElementById('pf-color-custom').value = p.color || PROJECT_COLORS[0];
      }
      // Select icon
      document.querySelectorAll('#pf-icons .icon-option').forEach(s => {
        s.classList.toggle('selected', s.dataset.icon === (p.icon || '📋'));
      });
      // Visibility
      const vis = p.visibility || 'public';
      document.querySelectorAll('input[name="pf-visibility"]').forEach(r => { r.checked = r.value === vis; });
    }
  } else {
    setWords(title, 'tasks.project_new', i18n.t('tasks.project_new'));
    setWords(btn, 'tasks.project_create', i18n.t('tasks.project_create'));
    document.getElementById('pf-name').value = '';
    document.getElementById('pf-desc').value = '';
    buildProjectColorPicker();
    buildProjectIconPicker();
    document.querySelector('input[name="pf-visibility"][value="public"]').checked = true;
  }

  modal.classList.add('open');
  setTimeout(() => document.getElementById('pf-name').focus(), 50);
}

function closeProjectModal() {
  document.getElementById('project-modal-overlay').classList.remove('open');
  editingProjectId = null;
}

/** Submit create or update project via REST API */
async function submitProject() {
  const name = document.getElementById('pf-name').value.trim();
  const msg = document.getElementById('project-form-msg');
  const btn = document.getElementById('btn-project-submit');

  if (!name) { msg.innerHTML = `<div class="msg-error">${i18n.t('tasks.name_required')}</div>`; return; }

  const body = {
    name,
    description: document.getElementById('pf-desc').value.trim(),
    color: getSelectedProjectColor(),
    icon: getSelectedProjectIcon(),
    visibility: document.querySelector('input[name="pf-visibility"]:checked')?.value || 'public',
  };

  btn.disabled = true;

  try {
    if (editingProjectId) {
      // Update via REST
      const res = await fetch('/api/projects/' + editingProjectId, {
        method: 'PATCH',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(body),
      });
      if (!res.ok) {
        const data = await res.json().catch(() => ({}));
        throw new Error(data.message || 'HTTP ' + res.status);
      }
      const updated = await res.json().catch(() => body);
      const idx = projects.findIndex(p => p.id === editingProjectId);
      if (idx >= 0) projects[idx] = { ...projects[idx], ...body, ...updated };
      msg.innerHTML = `<div class="msg-success">${i18n.t('tasks.project_updated')}</div>`;
    } else {
      // Create via WS if signed in, else REST
      if (taskWs && taskWsBound && taskWs.readyState === WebSocket.OPEN) {
        taskWs.send(JSON.stringify({ type: 'project_create', ...body }));
        msg.innerHTML = `<div class="msg-success">${i18n.t('tasks.project_created')}</div>`;
      } else {
        const res = await fetch('/api/projects', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify(body),
        });
        if (!res.ok) {
          const data = await res.json().catch(() => ({}));
          throw new Error(data.message || 'HTTP ' + res.status);
        }
        const created = await res.json();
        if (created && created.id) projects.push(created);
        msg.innerHTML = `<div class="msg-success">${i18n.t('tasks.project_created')}</div>`;
      }
    }
    renderProjectDropdown();
    renderProjectSelectorBtn();
    setTimeout(closeProjectModal, 600);
  } catch (e) {
    msg.innerHTML = `<div class="msg-error">${i18n.t('tasks.error_message', { message: esc(e.message) })}</div>`;
  } finally {
    btn.disabled = false;
  }
}

/** Open project settings (edit), triggered by right-click on dropdown item */
function openProjectSettings(id) {
  closeProjectDropdown();
  openProjectModal(id);
}

/** Delete a project via REST API */
async function deleteProject(id) {
  if (!await holdConfirm(i18n.t('tasks.delete_project_confirm'), { seconds: 3 })) return;
  try {
    const res = await fetch('/api/projects/' + id, { method: 'DELETE' });
    if (!res.ok) throw new Error('HTTP ' + res.status);
    projects = projects.filter(p => p.id !== id);
    if (activeProject === id) activeProject = null;
    // Reassign tasks locally
    allTasks.forEach(t => { if (t.project === id) t.project = 'default'; });
    renderProjectDropdown();
    renderProjectSelectorBtn();
    renderBoard();
    renderControls();
    closeProjectModal();
  } catch (e) {
    alert(i18n.t('tasks.delete_project_failed', { message: e.message }));
  }
}

/* ── Helpers ── */
function esc(s) {
  return String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
}

/** A priority's name in the person's language ('medium' -> "Medium"); an
 *  unknown value from the server shows as it came. */
function priorityName(p) {
  const names = {
    low: i18n.t('tasks.priority_low'),
    medium: i18n.t('tasks.priority_medium'),
    high: i18n.t('tasks.priority_high'),
    critical: i18n.t('tasks.priority_critical'),
  };
  return names[p] || String(p);
}

/** A column's name in the person's language ('in_progress' -> "In Progress"). */
function statusName(s) {
  const names = {
    backlog: i18n.t('tasks.status_backlog'),
    in_progress: i18n.t('tasks.status_in_progress'),
    testing: i18n.t('tasks.status_testing'),
    done: i18n.t('tasks.status_done'),
  };
  return names[s] || String(s).replace(/_/g, ' ');
}

/** Show a key's words in an element this script relabels (a heading, a
 *  button), and keep the key on it, so a change of language refills it with
 *  the words it shows now rather than the ones it started with. */
function setWords(el, key, words) {
  if (!el) return;
  el.setAttribute('data-i18n', key);
  el.textContent = words;
}

function timeAgo(ms) {
  const s = Math.floor((Date.now() - ms) / 1000);
  if (s < 60) return i18n.t('tasks.time_seconds', { n: s });
  if (s < 3600) return i18n.t('tasks.time_minutes', { n: Math.floor(s/60) });
  if (s < 86400) return i18n.t('tasks.time_hours', { n: Math.floor(s/3600) });
  return i18n.t('tasks.time_days', { n: Math.floor(s/86400) });
}

/* Escape key */
document.addEventListener('keydown', e => {
  if (e.key === 'Escape') { closeDetail(); closeNewTask(); closeProjectModal(); closeProjectDropdown(); quest_closeModal(); }
  if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') quest_saveQuest();
});

/* ── Boot: hydrate the data-driven registries, then init. Both files are
 * same-origin static JSON; on failure the embedded fallbacks keep the page
 * functional offline. ── */
Promise.allSettled([
  fetch('/data/tasks/scopes.json').then(r => r.ok ? r.json() : null).then(d => window.i18n.texts('tasks/scopes.json', d)).then(d => { // in the reader's language
    if (d && Array.isArray(d.scopes) && d.scopes.length) SCOPES = d.scopes;
  }),
  fetch('/data/skills/xp_curve.json').then(r => r.ok ? r.json() : null).then(d => {
    if (d && Array.isArray(d.xp_per_level) && d.xp_per_level.length) {
      XP_PER_LEVEL = d.xp_per_level;
      XP_BASE = d.base || XP_BASE;
    }
  }),
  fetch('/data/tasks/default_projects.json').then(r => r.ok ? r.json() : null).then(d => {
    if (d && Array.isArray(d.projects)) mineProjects = d.projects.filter(p => typeof p === 'string' && p);
  }),
]).then(() => { fillMineProjects(); init(); });

/* ═══════════════════════════════════════════════════════════════
   View tab switching (Kanban / Quests)
   ═══════════════════════════════════════════════════════════════ */
function switchView(view) {
  document.querySelectorAll('.view-tab').forEach(t => t.setAttribute('aria-selected', String(t.dataset.view === view)));
  document.getElementById('kanban-content').style.display = view === 'kanban' ? 'flex' : 'none';
  document.getElementById('quests-content').style.display = view === 'quests' ? '' : 'none';
  document.getElementById('hint-kanban').style.display = view === 'kanban' ? '' : 'none';
  document.getElementById('hint-quests').style.display = view === 'quests' ? '' : 'none';
  document.body.classList.toggle('task-open', view === 'kanban' && !document.getElementById('detail-panel').hidden);
}

/* ═══════════════════════════════════════════════════════════════
   Quests, local quest tracker (localStorage hos_quests_v1)
   All functions prefixed with quest_ to avoid collisions.
   ═══════════════════════════════════════════════════════════════ */
const QUEST_STORAGE_KEY = 'hos_quests_v1';
let quest_list = [];
let quest_currentFilter = 'all';
let quest_editingId = null;

function quest_load() {
  try { quest_list = JSON.parse(localStorage.getItem(QUEST_STORAGE_KEY)) || []; }
  catch(e) { quest_list = []; }
}
function quest_save() {
  localStorage.setItem(QUEST_STORAGE_KEY, JSON.stringify(quest_list));
}
function quest_uid() {
  return Date.now().toString(36) + Math.random().toString(36).slice(2, 7);
}
function quest_esc(s) {
  return (s || '').replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;').replace(/'/g,'&#39;');
}

function quest_setFilter(f) {
  quest_currentFilter = f;
  document.querySelectorAll('.q-cat').forEach(el => el.classList.toggle('active', el.dataset.filter === f));
  const heading = document.getElementById('quest-heading');
  if (f === 'all') setWords(heading, 'tasks.quest_cat_all', i18n.t('tasks.quest_cat_all'));
  else if (f === 'daily') setWords(heading, 'tasks.quest_heading_daily', i18n.t('tasks.quest_heading_daily'));
  else if (f === 'story') setWords(heading, 'tasks.quest_heading_story', i18n.t('tasks.quest_heading_story'));
  else if (f === 'side') setWords(heading, 'tasks.quest_heading_side', i18n.t('tasks.quest_heading_side'));
  else if (f === 'personal') setWords(heading, 'tasks.quest_heading_personal', i18n.t('tasks.quest_heading_personal'));
  else if (f === 'done') setWords(heading, 'tasks.quest_cat_done', i18n.t('tasks.quest_cat_done'));
  else setWords(heading, 'tasks.title', i18n.t('tasks.title'));
  quest_renderList();
}

/** A quest type's name in the person's language ('daily' -> "Daily"). */
function quest_typeName(type) {
  const names = {
    daily: i18n.t('tasks.quest_cat_daily'),
    story: i18n.t('tasks.quest_cat_story'),
    side: i18n.t('tasks.quest_cat_side'),
    personal: i18n.t('tasks.quest_cat_personal'),
  };
  return names[type] || String(type);
}

function quest_renderList() {
  const search = (document.getElementById('quest-search').value || '').toLowerCase();
  const list = document.getElementById('quest-list');

  // Update counts
  const counts = { all:0, daily:0, story:0, side:0, personal:0, done:0 };
  quest_list.forEach(q => {
    if (!q.done) { counts.all++; counts[q.type] = (counts[q.type] || 0) + 1; }
    else counts.done++;
  });
  Object.keys(counts).forEach(k => {
    const el = document.getElementById('cnt-' + k);
    if (el) el.textContent = counts[k];
  });

  let visible = quest_list.filter(q => {
    if (quest_currentFilter === 'done')  return q.done;
    if (quest_currentFilter !== 'all')   return !q.done && q.type === quest_currentFilter;
    return !q.done;
  });
  if (search) {
    visible = visible.filter(q =>
      q.title.toLowerCase().includes(search) ||
      (q.desc || '').toLowerCase().includes(search)
    );
  }

  if (!visible.length) {
    list.innerHTML = `<div class="quest-empty-state"><div class="empty-icon">${typeof hosIcon==='function'?hosIcon('tasklist',48):''}</div>
      <p>${search ? i18n.t('tasks.quest_none_match') : quest_currentFilter === 'done' ? i18n.t('tasks.quest_none_done') : i18n.t('tasks.quest_none')}</p>
      ${!search && quest_currentFilter !== 'done' ? `<button class="hos-button success" ${hosOn.attr('click', `quest_openModal()`)} data-i18n-tip="tasks.quest_add_hint">${i18n.t('tasks.quest_add_first')}</button>` : ''}</div>`;
    i18n.apply(list);
    return;
  }

  const today = new Date().toISOString().slice(0, 10);
  list.innerHTML = visible.map(q => {
    const overdue = q.due && q.due < today && !q.done;
    const type = ['daily', 'story', 'side', 'personal'].includes(q.type) ? q.type : 'personal'; // i18n-exempt: quest type ids, not words
    // The shared card, its tick the shared check box, its type and XP small badges, Delete a ghost button.
    return `<div role="button" tabindex="0" class="quest-card hos-card${q.done ? ' done' : ''}" ${hosOn.attr('click', `quest_openModal(${hosArg(q.id)})`)} data-i18n-tip="tasks.quest_card_hint">
      <input type="checkbox" class="hos-check"${q.done ? ' checked' : '' /* i18n-exempt: an attribute */} aria-label="${quest_esc(q.title)}" ${hosOn.attr('click', `event.stopPropagation();quest_toggleDone(${hosArg(q.id)})`)} data-i18n-tip="tasks.quest_check_hint">
      <div class="quest-body">
        <div class="quest-title">${quest_esc(q.title)}</div>
        ${q.desc ? `<div class="quest-desc">${quest_esc(q.desc)}</div>` : ''}
        <div class="quest-meta">
          <span class="hos-badge sm">${esc(i18n.t('tasks.quest_xp_amount', { n: q.xp || 0 }))}</span>
          <span class="hos-badge sm quest-type" data-type="${type}">${esc(quest_typeName(q.type))}</span>
          ${q.due ? `<span class="quest-due${overdue ? ' overdue' : '' /* i18n-exempt: a class name */}">${esc(q.due)}</span>` : ''}
        </div>
      </div>
      <button class="hos-button ghost" ${hosOn.attr('click', `event.stopPropagation();quest_deleteQuest(${hosArg(q.id)})`)} data-i18n-tip="tasks.quest_delete_hint">${esc(i18n.t('common.delete'))}</button>
    </div>`;
  }).join('');
  i18n.apply(list);
}

function quest_toggleDone(id) {
  const q = quest_list.find(x => x.id === id);
  if (!q) return;
  const wasNotDone = !q.done;
  q.done = !q.done;
  q.updatedAt = Date.now();
  quest_save();
  quest_renderList();
  // Award XP to linked skill when a quest is completed (not un-completed)
  if (wasNotDone && q.skill_id && q.xp > 0) {
    awardSkillXp(q.skill_id, q.xp);
  }
}

/**
 * Award XP to a skill in hos_skills_v1 when a linked quest is completed.
 * Applies level-ups automatically using the same XP table as skills.html.
 */
function awardSkillXp(skillId, amount) {
  try {
    const data = JSON.parse(localStorage.getItem('hos_skills_v1') || '{}');
    if (!data[skillId]) data[skillId] = { level: 0, xp: 0 };
    const s = data[skillId];
    s.xp = (s.xp || 0) + amount;
    let leveled = false;
    while (s.xp >= xpToNext(s.level)) {
      s.xp -= xpToNext(s.level);
      s.level++;
      leveled = true;
    }
    localStorage.setItem('hos_skills_v1', JSON.stringify(data));
    const msg = leveled
      ? '🎉 ' + i18n.t('tasks.quest_xp_level', { xp: amount, skill: skillId, level: s.level })
      : '✅ ' + i18n.t('tasks.quest_xp_awarded', { xp: amount, skill: skillId });
    quest_showToast(msg, 4000);
  } catch(e) { console.warn('awardSkillXp error:', e); }
}

function quest_deleteQuest(id) {
  quest_list = quest_list.filter(x => x.id !== id);
  quest_save(); quest_renderList();
}

function quest_openModal(id) {
  quest_editingId = id || null;
  const q = id ? quest_list.find(x => x.id === id) : null;
  const modalTitle = document.getElementById('quest-modal-title');
  if (q) setWords(modalTitle, 'tasks.quest_edit', i18n.t('tasks.quest_edit'));
  else setWords(modalTitle, 'tasks.quest_new', i18n.t('tasks.quest_new'));
  document.getElementById('q-title').value = q ? q.title : '';
  document.getElementById('q-desc').value  = q ? (q.desc || '') : '';
  document.getElementById('q-type').value  = q ? q.type : 'personal';
  document.getElementById('q-xp').value    = q ? (q.xp || 25) : 25;
  document.getElementById('q-due').value   = q ? (q.due || '') : '';
  document.getElementById('q-skill').value = q ? (q.skill_id || '') : '';
  document.getElementById('quest-modal').classList.add('open');
  setTimeout(() => document.getElementById('q-title').focus(), 50);
}

function quest_closeModal() {
  document.getElementById('quest-modal').classList.remove('open');
  quest_editingId = null;
}

function quest_saveQuest() {
  const title = document.getElementById('q-title').value.trim();
  if (!title) { document.getElementById('q-title').focus(); return; }
  if (quest_editingId) {
    const q = quest_list.find(x => x.id === quest_editingId);
    if (q) {
      q.title = title;
      q.desc  = document.getElementById('q-desc').value.trim();
      q.type  = document.getElementById('q-type').value;
      q.xp       = parseInt(document.getElementById('q-xp').value) || 0;
      q.due      = document.getElementById('q-due').value || null;
      q.skill_id = document.getElementById('q-skill').value.trim().toLowerCase() || null;
    }
  } else {
    quest_list.unshift({
      id:       quest_uid(),
      title:    title,
      desc:     document.getElementById('q-desc').value.trim(),
      type:     document.getElementById('q-type').value,
      xp:       parseInt(document.getElementById('q-xp').value) || 0,
      due:      document.getElementById('q-due').value || null,
      skill_id: document.getElementById('q-skill').value.trim().toLowerCase() || null,
      done:     false,
      created:  new Date().toISOString(),
      updatedAt: Date.now(),
    });
  }
  quest_save(); quest_closeModal(); quest_renderList();
}

// Close quest modal on backdrop click
document.getElementById('quest-modal').addEventListener('click', function(e) {
  if (e.target === this) quest_closeModal();
});

function quest_showToast(msg, duration) {
  let el = document.getElementById('quest-toast');
  if (!el) {
    el = document.createElement('div');
    el.id = 'quest-toast';
    el.className = 'hos-card quest-toast';
    document.body.appendChild(el);
  }
  el.textContent = msg;
  el.style.opacity = '1';
  clearTimeout(el._timer);
  el._timer = setTimeout(() => { el.style.opacity = '0'; }, duration || 3000);
}

// Initialize quests
quest_load();
quest_renderList();

// A change of language (Settings) re-fills the static words itself; the words
// this script built are drawn again here, in the new language.
if (typeof window.addEventListener === 'function') {
  window.addEventListener('languagechange', () => {
    renderBoard();
    renderControls();
    renderProjectSelectorBtn();
    renderProjectDropdown();
    quest_setFilter(quest_currentFilter);
    if (openDetailId !== null && !document.getElementById('detail-panel').hidden) openDetail(openDetailId);
  });
}
document.querySelectorAll('.pg-ico[data-icon]').forEach(function(el) {
  if (window.hosIcon) el.innerHTML = hosIcon(el.dataset.icon, parseInt(el.dataset.size) || 20);
});
