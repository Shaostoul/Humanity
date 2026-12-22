// ── files-admin.js ────────────────────────────────────────────────────────
// The admins' Media section on the website (2026-10-11; docs/design/
// files-showcase.md, "Increment 2, exact", "Admins"). Since Media round 5
// (2026-10-12, docs/design/media-round-5-plan.md 3.10) it lives in one place:
// the Files page's Admin tab (/files#admin), mounted there by files-app.js
// through `mountFilesAdmin`, as the desktop app's lives on its Files page's
// Admin tab. The Server settings page (/server-settings) keeps one line pointing there, so it
// no longer starts a copy of its own (its `startFilesAdmin` is gone).
//
// It holds:
// - Who sees the Files page (Public / Members only), with the relay's own
//   sentence about what a member is under it (the settings' `media_members_note`);
//   the Media budget and each person's share in MB ("Public visitors get
//   previews only" was taken out on 2026-12-15, BUG-525: it was on by default
//   while nothing enforced it). These three are server settings: they are read from
//   `server_settings_state` and saved with `server_settings_update` over the
//   page's signed-in socket (/shared/relay-session.js), the frame the relay's
//   handlers/server_settings_update.rs takes from admins. A save ends at the
//   relay's answer: the settings it broadcasts after an admin's save (no
//   `target`) carrying what was sent, or any refusal it sends as a notice
//   ("Only admins can update server settings.", "Update failed: ...", "Server
//   settings row missing ..."), a dropped connection, or no answer in 15
//   seconds. The answer to this page's own settings request (`target` set) is
//   never taken as the answer to a save.
// - The categories: add, rename, reorder, remove (General stays). Saved whole
//   with POST /api/files/categories, signed over
//   media_categories:<BLAKE3 hex of the category list's JSON text as sent>, so
//   the request carries exactly that text (`categoriesBody`).
// - Suggestions waiting: Accept or Decline, the suggester named.
// - The meter ("12.4 GB of 50 GB used") with a bar and, on its own line, what
//   the server keeps (`kept_bytes`), and the prune lists (largest, oldest,
//   least viewed, waiting to be published), each with Remove, the items also
//   with Keep on the server (kept items are in no prune list). A removal or a
//   keep names the item's file as well as its number (the relay's W5); a list
//   out of date is answered 409 and loaded again.
//
// Built with createElement and textContent only. A classic script in the
// browser (after /pages/files-app.js, whose helpers it uses), a CommonJS module
// under Node (scripts/tests/files-web.test.js).
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  const M = typeof module === 'object' && module && module.exports ? require('./files-app.js') : root.FilesPage;

  // Words by key (data/i18n/en.json): files-edit.js's helper.
  const wordsOf = (typeof module === 'object' && module && module.exports ? require('./files-edit.js') : root.FilesEdit).words;

  // General: the relay refuses a category list without it ("General (category 1)
  // cannot be removed", storage/files.rs GENERAL_CATEGORY_ID); it can be renamed.
  const GENERAL_ID = 1;

  // How long a settings save waits for the relay's answer before saying none came.
  const SAVE_WAIT_MS = 15000;

  const ADMIN_WORDS = Object.freeze({
    get noSession() { return wordsOf('files.web.admin.no_session'); },
    get waitingSettings() { return wordsOf('files.web.admin.waiting_settings'); },
    get saved() { return wordsOf('files.item_view.saved'); },
    get notSaved() { return wordsOf('files.web.admin.not_saved'); },
    get noAnswer() { return wordsOf('files.web.admin.no_answer'); },
    get lostConnection() { return wordsOf('files.web.admin.lost_connection'); },
    get outOfDate() { return wordsOf('files.web.admin.out_of_date'); },
    get generalStays() { return wordsOf('files.web.admin.general_stays'); },
    get noSuggestions() { return wordsOf('files.web.admin.no_suggestions'); },
    get removeWaiting() { return wordsOf('files.web.admin.remove_waiting'); },
  });

  function hex(bytes) {
    let s = '';
    for (let i = 0; i < bytes.length; i++) s += bytes[i].toString(16).padStart(2, '0');
    return s;
  }

  /** The category list's JSON text, as it is sent and hashed: existing ones by id, new ones without. */
  function categoriesListText(draft) {
    return JSON.stringify(draft.map((c) => {
      const name = String(c.name || '').trim();
      const description = String(c.description || '').trim();
      return c.id != null ? { id: c.id, name, description } : { name, description };
    }));
  }

  /** The request body with the list's text in it unchanged (the relay hashes that member as sent). */
  function categoriesBody(auth, listText) {
    return '{"key":' + JSON.stringify(auth.key) + ',"timestamp":' + Number(auth.timestamp) +
      ',"sig":' + JSON.stringify(auth.sig) + ',"categories":' + listText + '}';
  }

  /** media_categories:<BLAKE3 hex of the list text>, or null when it cannot be hashed. */
  async function categoriesPurpose(listText, blake3) {
    if (typeof blake3 !== 'function') return null;
    const digest = await blake3(new TextEncoder().encode(listText));
    if (!digest || digest.length !== 32) return null;
    return M.purposes.categories(hex(digest));
  }

  /** "by Ann", or "by someone". */
  function byWords(x) {
    return wordsOf('files.tiles.by', { name: x.uploader_name || wordsOf('files.api.someone') });
  }

  /** "Deleted at <time> unless it is published." for an upload waiting to be published. */
  function expiresWords(ms) {
    const n = Number(ms);
    if (!Number.isFinite(n) || n <= 0) return '';
    let when = '';
    try { when = new Date(n).toLocaleString(); } catch (e) { when = ''; }
    return when ? wordsOf('files.web.admin.deleted_at', { when }) : '';
  }

  /**
   * The settings a save sent as the relay stores them (handlers/server_settings_update.rs:
   * the sizes held to 1 MB .. a million MB), to recognise its answer.
   */
  function storedAs(frame) {
    const mb = (v) => Math.min(1000000, Math.max(1, Math.round(Number(v) || 1)));
    return {
      media_visibility: frame.media_visibility,
      media_budget_mb: mb(frame.media_budget_mb),
      media_per_person_mb: mb(frame.media_per_person_mb),
    };
  }

  /** Whether a server_settings_state is the answer to this save: an admin's save (no target) holding what was sent. */
  function answersSave(msg, sent) {
    if (!msg || msg.type !== 'server_settings_state' || !msg.settings || !sent) return false;
    if (msg.target) return false;
    const want = storedAs(sent);
    return Object.keys(want).every((k) => msg.settings[k] === want[k]);
  }

  /** Notices that are not an answer to a settings save (another admin's, a game clock, a suggestion's answer). */
  function otherNotice(text) {
    return /updated by admin/i.test(text) || text.startsWith('__game__:') || text.startsWith('Your category suggestion');
  }

  /**
   * Mount the section in `container`. `env`: document, fetch, sign(purpose),
   * blake3(bytes), session (a relay-session), confirm(words), onChange() (the
   * Files page reloads its list after a change here; optional), setTimeout and
   * clearTimeout (optional).
   */
  function mountFilesAdmin(container, env) {
    const h = M.makeH(env.document);
    const session = env.session || null;
    const later = env.setTimeout || ((fn, ms) => setTimeout(fn, ms));
    const cancelLater = env.clearTimeout || ((t) => clearTimeout(t));
    const st = {
      settingsDraft: null,
      settingsDirty: false,
      saving: null,             // the frame being saved, until the relay answers it
      saveTimer: null,
      settingsMsg: '',
      settingsWarn: false,
      categories: null,
      draft: null,
      catMsg: '',
      catWarn: false,
      catBusy: false,
      suggestions: null,
      sugMsg: '',
      usage: null,
      usageMsg: '',
    };
    const els = {
      settings: h('div', { id: 'files-admin-settings', className: 'files-admin-block' }),
      categories: h('div', { id: 'files-admin-categories', className: 'files-admin-block' }),
      suggestions: h('div', { id: 'files-admin-suggestions', className: 'files-admin-block' }),
      usage: h('div', { id: 'files-admin-usage', className: 'files-admin-block' }),
    };
    container.replaceChildren(els.settings, els.categories, els.suggestions, els.usage);

    function changed() {
      if (typeof env.onChange === 'function') env.onChange();
    }

    async function signedPost(url, purpose, body) {
      const auth = await env.sign(purpose);
      if (!auth) throw new Error(M.FILES_WORDS.cannotSign);
      return M.answerOf(await env.fetch(url, M.jsonPost(Object.assign({}, body || {}, auth))));
    }

    function msg(id, text, warn) {
      return text ? h('p', { id, className: 'files-hint' + (warn ? ' files-warn' : ''), text }) : null;
    }

    // ── The four settings ──
    function settingsNow() {
      return session && session.state ? session.state.settings : null;
    }
    function draftFrom(s) {
      return {
        media_visibility: s.media_visibility === 'members' ? 'members' : 'public',
        media_budget_mb: Number(s.media_budget_mb) || 1,
        media_per_person_mb: Number(s.media_per_person_mb) || 1,
      };
    }
    function renderSettings() {
      els.settings.replaceChildren(h('h3', { text: wordsOf('files.admin.who_sees') }));
      const s = settingsNow();
      if (!session || !session.state || session.state.status !== 'bound') {
        els.settings.appendChild(h('p', { className: 'files-hint', text: ADMIN_WORDS.noSession }));
        if (!s) return;
      }
      if (!s) {
        els.settings.appendChild(h('p', { className: 'files-hint', text: ADMIN_WORDS.waitingSettings }));
        return;
      }
      if (!st.settingsDirty || !st.settingsDraft) st.settingsDraft = draftFrom(s);
      const d = st.settingsDraft;
      const dirty = () => { st.settingsDirty = true; st.settingsMsg = ''; };
      const pub = h('input', { type: 'radio', name: 'files-admin-visibility', value: 'public', id: 'files-admin-vis-public', checked: d.media_visibility === 'public' });
      const mem = h('input', { type: 'radio', name: 'files-admin-visibility', value: 'members', id: 'files-admin-vis-members', checked: d.media_visibility === 'members' });
      pub.addEventListener('change', () => { if (pub.checked) { d.media_visibility = 'public'; dirty(); } });
      mem.addEventListener('change', () => { if (mem.checked) { d.media_visibility = 'members'; dirty(); } });
      const budget = h('input', { type: 'number', id: 'files-admin-budget', className: 'files-input files-input-number', min: 1, value: String(d.media_budget_mb) });
      budget.addEventListener('input', () => { d.media_budget_mb = Math.round(Number(budget.value)); dirty(); });
      const share = h('input', { type: 'number', id: 'files-admin-share', className: 'files-input files-input-number', min: 1, value: String(d.media_per_person_mb) });
      share.addEventListener('input', () => { d.media_per_person_mb = Math.round(Number(share.value)); dirty(); });
      const save = h('button', { type: 'button', id: 'files-admin-save', className: 'files-btn files-btn-primary', text: st.saving ? wordsOf('files.edit.saving') : wordsOf('common.save'), disabled: !!st.saving });
      save.addEventListener('click', saveSettings);
      // (A missing line is left out: append() would write a null as the word "null".)
      els.settings.append(...[
        h('div', { className: 'files-field' }, [
          h('label', { className: 'files-check' }, [pub, ' ' + wordsOf('files.admin.public')]),
          h('label', { className: 'files-check' }, [mem, ' ' + wordsOf('files.admin.members_only')]),
        ]),
        typeof s.media_members_note === 'string' && s.media_members_note
          ? h('p', { id: 'files-admin-members-note', className: 'files-hint', text: s.media_members_note })
          : null,
        h('label', { className: 'files-field' }, [wordsOf('files.admin.file_space_mb'), budget]),
        h('label', { className: 'files-field' }, [wordsOf('files.admin.share_mb'), share]),
        h('div', { className: 'files-form-buttons' }, [save]),
      ].filter(Boolean));
      const m = msg('files-admin-settings-msg', st.settingsMsg, st.settingsWarn);
      if (m) els.settings.appendChild(m);
    }
    function saveSettings() {
      const d = st.settingsDraft;
      if (!d || st.saving) return;
      const frame = {
        type: 'server_settings_update',
        media_visibility: d.media_visibility,
        media_budget_mb: Math.max(1, Number(d.media_budget_mb) || 1),
        media_per_person_mb: Math.max(1, Number(d.media_per_person_mb) || 1),
      };
      if (!session || !session.send(frame)) {
        st.settingsMsg = ADMIN_WORDS.notSaved;
        st.settingsWarn = true;
      } else {
        st.saving = frame;
        st.settingsMsg = '';
        st.settingsWarn = false;
        st.saveTimer = later(() => { if (st.saving === frame) endSave(ADMIN_WORDS.noAnswer, true); }, SAVE_WAIT_MS);
      }
      renderSettings();
    }
    /** The save is over: saved (`words` Saved.) or not (the relay's words, or why no answer came). */
    function endSave(words, warn) {
      if (st.saveTimer) cancelLater(st.saveTimer);
      st.saveTimer = null;
      st.saving = null;
      st.settingsMsg = words;
      st.settingsWarn = !!warn;
      if (!warn) st.settingsDirty = false;
      renderSettings();
    }
    function onSession(ev) {
      const m = ev.type === 'frame' ? ev.msg : null;
      if (m && m.type === 'server_settings_state') {
        if (st.saving && answersSave(m, st.saving)) {
          endSave(ADMIN_WORDS.saved, false);
          changed();
          return;
        }
        renderSettings();
      } else if (m && m.type === 'system' && st.saving) {
        // Any refusal ends the save: the relay answers a save it does not make with a notice
        // to this socket alone ("Only admins can update server settings.", "Update failed: ...",
        // "Server settings row missing ..."), and the other notices are not about it.
        const text = String(m.message || '');
        if (text && !otherNotice(text)) endSave(text, true);
      } else if (ev.type === 'state') {
        if (st.saving && session && session.state && session.state.status !== 'bound') endSave(ADMIN_WORDS.lostConnection, true);
        else renderSettings();
      }
    }

    // ── Categories ──
    async function loadCategories() {
      try {
        const a = await signedPost('/api/files/list', M.purposes.list(), { limit: 1 });
        st.categories = Array.isArray(a.categories) ? a.categories : [];
        st.draft = st.categories.map((c) => ({ id: c.id, name: c.name, description: c.description || '' }));
      } catch (e) {
        st.catMsg = wordsOf('files.web.admin.categories_failed', { why: e.message });
        st.catWarn = true;
      }
      renderCategories();
    }
    function move(i, by) {
      const j = i + by;
      if (!st.draft || j < 0 || j >= st.draft.length) return;
      const t = st.draft[i];
      st.draft[i] = st.draft[j];
      st.draft[j] = t;
      st.catMsg = '';
      renderCategories();
    }
    function renderCategories() {
      els.categories.replaceChildren(h('h3', { text: wordsOf('files.admin.categories') }));
      if (!st.draft) {
        els.categories.appendChild(msg('files-admin-cat-msg', st.catMsg || M.FILES_WORDS.loading, st.catWarn));
        return;
      }
      const list = h('div', { className: 'files-admin-rows', id: 'files-admin-cat-rows' });
      st.draft.forEach((c, i) => {
        const name = h('input', { type: 'text', className: 'files-input', maxLength: 60, value: c.name, dataset: { catName: i }, attrs: { 'aria-label': wordsOf('files.web.admin.category_name') } });
        name.addEventListener('input', () => { c.name = name.value; });
        const desc = h('input', { type: 'text', className: 'files-input', maxLength: 300, value: c.description || '', placeholder: wordsOf('files.admin.cat_description'), attrs: { 'aria-label': wordsOf('files.web.admin.category_description') } });
        desc.addEventListener('input', () => { c.description = desc.value; });
        const general = c.id === GENERAL_ID;
        list.appendChild(h('div', { className: 'files-admin-row', dataset: { catRow: i } }, [
          name, desc,
          h('button', { type: 'button', className: 'files-btn files-btn-small', text: wordsOf('files.admin.up'), disabled: i === 0, dataset: { catUp: i }, on: { click: () => move(i, -1) } }),
          h('button', { type: 'button', className: 'files-btn files-btn-small', text: wordsOf('files.admin.down'), disabled: i === st.draft.length - 1, dataset: { catDown: i }, on: { click: () => move(i, 1) } }),
          general
            ? h('span', { className: 'files-hint', text: ADMIN_WORDS.generalStays })
            : h('button', {
              type: 'button', className: 'files-btn files-btn-small files-btn-danger', text: wordsOf('files.admin.remove'), dataset: { catRemove: i },
              on: { click: () => { st.draft.splice(i, 1); st.catMsg = wordsOf('files.web.admin.items_move'); st.catWarn = false; renderCategories(); } },
            }),
        ]));
      });
      const newName = h('input', { type: 'text', id: 'files-admin-cat-new-name', className: 'files-input', maxLength: 60, placeholder: wordsOf('files.admin.new_category') });
      const newDesc = h('input', { type: 'text', id: 'files-admin-cat-new-desc', className: 'files-input', maxLength: 300, placeholder: wordsOf('files.admin.cat_description') });
      const add = h('button', { type: 'button', id: 'files-admin-cat-add', className: 'files-btn', text: wordsOf('files.admin.add') });
      add.addEventListener('click', () => {
        const n = newName.value.trim();
        if (!n) return;
        st.draft.push({ name: n, description: newDesc.value.trim() });
        st.catMsg = '';
        renderCategories();
      });
      const save = h('button', { type: 'button', id: 'files-admin-cat-save', className: 'files-btn files-btn-primary', text: st.catBusy ? wordsOf('files.edit.saving') : wordsOf('files.admin.save_categories'), disabled: st.catBusy });
      save.addEventListener('click', saveCategories);
      els.categories.append(list, h('div', { className: 'files-admin-row' }, [newName, newDesc, add]), h('div', { className: 'files-form-buttons' }, [save]));
      const m = msg('files-admin-cat-msg', st.catMsg, st.catWarn);
      if (m) els.categories.appendChild(m);
    }
    async function saveCategories() {
      if (!st.draft || st.catBusy) return;
      st.catBusy = true;
      renderCategories();
      try {
        const listText = categoriesListText(st.draft);
        const purpose = await categoriesPurpose(listText, env.blake3);
        if (!purpose) throw new Error(wordsOf('files.web.admin.not_hashed'));
        const auth = await env.sign(purpose);
        if (!auth) throw new Error(M.FILES_WORDS.cannotSign);
        const a = await M.answerOf(await env.fetch('/api/files/categories', M.jsonPost(categoriesBody(auth, listText))));
        st.categories = a.categories || [];
        st.draft = st.categories.map((c) => ({ id: c.id, name: c.name, description: c.description || '' }));
        st.catMsg = ADMIN_WORDS.saved;
        st.catWarn = false;
        changed();
      } catch (e) {
        st.catMsg = e.message;
        st.catWarn = true;
      }
      st.catBusy = false;
      renderCategories();
    }

    // ── Suggestions ──
    async function loadSuggestions() {
      try {
        const a = await signedPost('/api/files/suggestions', M.purposes.suggestions());
        st.suggestions = (a.suggestions || []).filter((s) => s.state === 'open');
        st.sugMsg = '';
      } catch (e) {
        st.suggestions = st.suggestions || [];
        st.sugMsg = wordsOf('files.web.admin.suggestions_failed', { why: e.message });
      }
      renderSuggestions();
    }
    async function decide(s, accept) {
      try {
        await signedPost('/api/files/suggestions/decide', M.purposes.decide(s.id, accept), { id: s.id, accept });
        st.sugMsg = wordsOf((accept ? 'files.web.admin.accepted' : 'files.web.admin.declined') + (s.suggester_name ? '' : '_no_name'), { name: s.name, who: s.suggester_name });
        if (accept) { loadCategories(); changed(); }
      } catch (e) {
        st.sugMsg = e.message;
      }
      loadSuggestions();
    }
    function renderSuggestions() {
      els.suggestions.replaceChildren(h('h3', { text: wordsOf('files.web.admin.suggestions_waiting') }));
      if (!st.suggestions) {
        els.suggestions.appendChild(h('p', { className: 'files-hint', text: M.FILES_WORDS.loading }));
        return;
      }
      if (!st.suggestions.length) els.suggestions.appendChild(h('p', { className: 'files-hint', id: 'files-admin-no-suggestions', text: ADMIN_WORDS.noSuggestions }));
      for (const s of st.suggestions) {
        els.suggestions.appendChild(h('div', { className: 'files-admin-row', dataset: { suggestion: s.id } }, [
          h('div', { className: 'files-admin-row-text' }, [
            h('strong', { text: s.name }),
            h('div', { className: 'files-hint', text: wordsOf('files.web.admin.suggested_by', { who: s.suggester_name || wordsOf('files.web.no_name') }) }),
            s.note ? h('div', { className: 'files-hint', text: s.note }) : null,
          ]),
          h('button', { type: 'button', className: 'files-btn files-btn-small', text: wordsOf('files.admin.accept'), dataset: { decide: 'accept' }, on: { click: () => decide(s, true) } }),
          h('button', { type: 'button', className: 'files-btn files-btn-small', text: wordsOf('files.admin.decline'), dataset: { decide: 'decline' }, on: { click: () => decide(s, false) } }),
        ]));
      }
      const m = msg('files-admin-sug-msg', st.sugMsg, false);
      if (m) els.suggestions.appendChild(m);
    }

    // ── The meter and the prune lists ──
    async function loadUsage() {
      try {
        st.usage = await signedPost('/api/files/usage', M.purposes.usage());
        st.usageMsg = st.usageMsg || '';
      } catch (e) {
        st.usageMsg = wordsOf('files.web.admin.usage_failed', { why: e.message });
      }
      renderUsage();
    }
    /** A write on an item named by its number and its file (W5); a list out of date is loaded again. */
    async function itemWrite(url, purpose, item, body) {
      const filename = M.itemFileName(item);
      if (!filename) throw new Error(M.FILES_WORDS.noFileName);
      try {
        return await signedPost(url, purpose, Object.assign({ id: item.id, filename }, body || {}));
      } catch (e) {
        if (e && e.status === 409 && /not the item you were looking at/i.test(e.message)) throw new Error(ADMIN_WORDS.outOfDate);
        throw e;
      }
    }
    async function removeFromPrune(target) {
      const words = target.item ? M.removeWords(target.item) : ADMIN_WORDS.removeWaiting;
      const name = target.item ? M.itemName(target.item) : target.waiting.filename;
      if (!await env.confirm(wordsOf('files.web.admin.remove_question', { name, words }))) return;
      try {
        const a = target.item
          ? await itemWrite('/api/files/remove', M.purposes.remove(target.item.id), target.item)
          : await signedPost('/api/files/remove', M.purposes.remove(target.waiting.filename), { filename: target.waiting.filename });
        st.usageMsg = target.item ? M.removedWords(a) : wordsOf('files.web.removed_and_deleted');
        changed();
      } catch (e) {
        st.usageMsg = e.message;
      }
      loadUsage();
    }
    /** Keep an item on the server (admins and moderators, the relay's A7): out of its uploader's share and the prune lists. */
    async function keepFromPrune(item) {
      try {
        await itemWrite('/api/files/keep', M.purposes.keep(item.id, true), item, { kept: true });
        st.usageMsg = M.FILES_WORDS.keptNow;
        changed();
      } catch (e) {
        st.usageMsg = e.message;
      }
      loadUsage();
    }
    function pruneList(title, id, rows) {
      return h('div', { className: 'files-admin-prune', id }, [
        h('h4', { text: title }),
        rows.length ? h('div', { className: 'files-admin-rows' }, rows) : h('p', { className: 'files-hint', text: wordsOf('files.web.admin.nothing_here') }),
      ]);
    }
    function renderUsage() {
      els.usage.replaceChildren(h('h3', { text: wordsOf('files.web.admin.space') }));
      const u = st.usage;
      if (!u) {
        els.usage.appendChild(msg('files-admin-usage-msg', st.usageMsg || M.FILES_WORDS.loading, !!st.usageMsg));
        return;
      }
      const used = Math.max(0, Number(u.used_bytes) || 0);
      const budget = Math.max(1, Number(u.budget_bytes) || 1);
      const pct = Math.min(100, Math.round((used / budget) * 1000) / 10);
      const fill = h('div', { className: 'files-meter-fill' });
      fill.style.width = pct + '%';
      const kept = Math.max(0, Number(u.kept_bytes) || 0);
      els.usage.append(...[
        h('p', { id: 'files-admin-meter', className: 'files-meter-words', text: M.meterWords(used, budget) }),
        h('div', { className: 'files-meter', id: 'files-admin-meter-bar', attrs: { role: 'progressbar', 'aria-valuemin': 0, 'aria-valuemax': 100, 'aria-valuenow': pct } }, [fill]),
        // What the server keeps (A7): inside "used", in nobody's share, its own line.
        kept ? h('p', { id: 'files-admin-kept', className: 'files-hint', text: M.keptMeterWords(kept) }) : null,
      ].filter(Boolean));
      const itemRow = (it) => h('div', { className: 'files-admin-row', dataset: { pruneItem: it.id } }, [
        h('div', { className: 'files-admin-row-text', text: [M.itemName(it), M.sizeWords(it.size_bytes), byWords(it)].join(' · ') }),
        h('button', { type: 'button', className: 'files-btn files-btn-small', dataset: { pruneKeep: it.id }, text: M.FILES_WORDS.keep, on: { click: () => keepFromPrune(it) } }),
        h('button', { type: 'button', className: 'files-btn files-btn-small files-btn-danger', dataset: { pruneRemove: it.id }, text: wordsOf('files.admin.remove'), on: { click: () => removeFromPrune({ item: it }) } }),
      ]);
      const waitingRow = (w) => h('div', { className: 'files-admin-row', dataset: { pruneWaiting: w.filename } }, [
        h('div', { className: 'files-admin-row-text', text: [w.filename, M.sizeWords(w.size_bytes), byWords(w), expiresWords(w.expires_at)].filter(Boolean).join(' · ') }),
        h('button', { type: 'button', className: 'files-btn files-btn-small files-btn-danger', text: wordsOf('files.admin.remove'), on: { click: () => removeFromPrune({ waiting: w }) } }),
      ]);
      els.usage.append(
        pruneList(wordsOf('files.admin.prune_largest'), 'files-admin-largest', (u.largest || []).map(itemRow)),
        pruneList(wordsOf('files.admin.prune_oldest'), 'files-admin-oldest', (u.oldest || []).map(itemRow)),
        pruneList(wordsOf('files.admin.prune_least_viewed'), 'files-admin-least-viewed', (u.least_viewed || []).map(itemRow)),
        pruneList(wordsOf('files.admin.prune_waiting'), 'files-admin-waiting', (u.waiting || []).map(waitingRow)),
        h('div', { className: 'files-form-buttons' }, [
          h('button', { type: 'button', className: 'files-btn', id: 'files-admin-refresh', text: wordsOf('common.refresh'), on: { click: () => { st.usageMsg = ''; loadUsage(); loadSuggestions(); } } }),
        ]),
      );
      const m = msg('files-admin-usage-msg', st.usageMsg, false);
      if (m) els.usage.appendChild(m);
    }

    if (session) session.subscribe(onSession);
    renderSettings();
    renderCategories();
    renderSuggestions();
    renderUsage();
    const ready = Promise.all([loadCategories(), loadSuggestions(), loadUsage()]);
    return { state: st, ready, reload: () => Promise.all([loadCategories(), loadSuggestions(), loadUsage()]) };
  }

  const api = { GENERAL_ID, ADMIN_WORDS, SAVE_WAIT_MS, categoriesListText, categoriesBody, categoriesPurpose, expiresWords, storedAs, answersSave, mountFilesAdmin };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else Object.assign(root, { mountFilesAdmin, FilesAdmin: api });
})(typeof globalThis !== 'undefined' ? globalThis : this);
