// Stuff, the website's page (docs/design/stuff.md rung 1, 2026-12-10): the mirror of the desktop's
// src/gui/pages/stuff.rs. What you own, how many, and where each thing is kept, grouped by place;
// a search; the filters All, Lasts, Runs out and Lent out; a tap on a thing opens it to change.
// The list is kept encrypted in this browser only (web/shared/stuff-store.js), never sent.
// Built with DOM calls and textContent, so no words a person typed are ever read as markup.
'use strict';

(function () {
  const S = window.HosStuff;
  let store = null;
  let filter = 'all';
  let openId = null;
  // Where the open thing was kept when it was opened: it stays in that group, and shown whatever
  // the filter or search, until it closes, as on the desktop (typing a place never moves it).
  let openPlace = '';
  let confirmId = null;

  const $ = (id) => document.getElementById(id);
  const t = (key, vars) => (window.i18n ? window.i18n.t(key, vars) : key);
  const tn = (key, n, vars) => (window.i18n ? window.i18n.tn(key, n, vars) : String(n));

  /** An element with a class, its words, and a hint by key (every control says what it does). */
  function el(tag, cls, text, hintKey) {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.textContent = text;
    if (hintKey) {
      e.setAttribute('data-i18n-tip', hintKey);
      e.setAttribute('data-tip-desc', t(hintKey));
    }
    if (tag === 'button') e.type = 'button';
    return e;
  }

  function now() {
    return Math.floor(Date.now() / 1000);
  }

  /** Keep a change: stamp the thing, seal the list, and say so if it could not be kept. */
  function changed(item) {
    if (item) item.updated_at = Math.max(now(), (item.updated_at || 0) + 1);
    store.save().then(showProblem);
  }

  function showProblem() {
    const box = $('sf-problem');
    const p = store && store.problem();
    const failed = store && store.failed();
    let words = '';
    if (p && p.kind === 'kept') words = t('stuff.kept_aside', { path: p.key });
    else if (p && p.kind === 'unreadable') words = t('stuff.unreadable', { why: 'IndexedDB' });
    else if (failed) words = t('stuff.not_saved', { why: failed });
    box.textContent = words;
    box.hidden = !words;
  }

  function shown() {
    const needle = $('sf-search').value.trim().toLowerCase();
    return store.items.filter((it) => it.id === openId || (S.keeps(filter, it) && S.matches(it, needle)));
  }

  function render() {
    for (const b of document.querySelectorAll('#sf-filters [data-filter]')) {
      b.classList.toggle('active', b.getAttribute('data-filter') === filter);
    }
    const list = $('sf-list');
    list.textContent = '';
    const items = shown();
    $('sf-count').textContent = tn('stuff.count', items.length);
    if (store.items.length === 0) {
      list.appendChild(el('p', 'muted', t('stuff.empty')));
      return;
    }
    if (items.length === 0) {
      list.appendChild(el('p', 'muted', t('stuff.none_match')));
      return;
    }
    const places = S.places(store.items);
    for (const [place, group] of S.groups(items, (it) => (it.id === openId ? openPlace : it.place))) {
      list.appendChild(el('h2', null, place || t('stuff.no_place')));
      for (const item of group) list.appendChild(thing(item, places));
    }
  }

  /** One thing: its line, and when it is open, its fields. */
  function thing(item, places) {
    const isOpen = openId === item.id;
    const box = el('div', isOpen ? 'thing open' : 'thing');
    const line = el('div', 'row');
    const name = el('button', 'name', null, 'stuff.open_hint');
    name.setAttribute('aria-expanded', isOpen ? 'true' : 'false');
    name.addEventListener('click', () => {
      openId = isOpen ? null : item.id;
      openPlace = item.place.trim();
      confirmId = null;
      render();
    });
    line.appendChild(name);
    // The line's words, painted again in place as fields change (no rebuild under the pointer).
    const paint = () => {
      name.textContent = item.name.trim() || t('stuff.unnamed');
      for (const tag of line.querySelectorAll('.tag')) tag.remove();
      if (item.count !== 1) line.appendChild(el('span', 'tag', t('stuff.count_tag', { n: item.count })));
      if (item.runs_out) line.appendChild(el('span', 'tag runs-out', t('stuff.runs_out_tag')));
      if (item.lent_to.trim()) line.appendChild(el('span', 'tag lent', t('stuff.lent_to_tag', { who: item.lent_to.trim() })));
    };
    paint();
    box.appendChild(line);
    if (isOpen) box.appendChild(fields(item, places, paint));
    return box;
  }

  /**
   * A labelled text field bound to `item[field]`: kept as it is typed. Leaving it rebuilds
   * nothing: a rebuild on leaving swallowed the click that left it (the button under the pointer
   * was replaced between press and release, the review of rung 1); the list regroups on Done.
   */
  function textField(wrap, item, field, labelKey, hintKey, max, placeholderKey, onInput) {
    const id = `sf-${field}-${item.id}`;
    const label = el('label', null, t(labelKey));
    label.htmlFor = id;
    const input = el('input', null, null, hintKey);
    input.type = 'text';
    input.id = id;
    input.maxLength = max;
    input.value = item[field];
    if (placeholderKey) input.placeholder = t(placeholderKey);
    input.addEventListener('input', () => {
      item[field] = S.clean(input.value, max, false);
      if (onInput) onInput();
      changed(item);
    });
    wrap.appendChild(label);
    wrap.appendChild(input);
    return input;
  }

  function fields(item, places, paint) {
    const wrap = el('div', 'fields');
    textField(wrap, item, 'name', 'stuff.name', 'stuff.name_hint', S.NAME_MAX, null, paint);

    // How many: fewer, the number, more.
    wrap.appendChild(el('label', null, t('stuff.how_many')));
    const counter = el('div', 'row');
    const fewer = el('button', null, '-', 'stuff.fewer_hint');
    const num = el('input', null, null, 'stuff.how_many_hint');
    num.type = 'number';
    num.min = '0';
    num.max = String(S.COUNT_MAX);
    num.value = String(item.count);
    num.setAttribute('aria-label', t('stuff.how_many'));
    const more = el('button', null, '+', 'stuff.more_hint');
    const setCount = (n) => {
      item.count = Math.max(0, Math.min(S.COUNT_MAX, Math.floor(Number(n) || 0)));
      num.value = String(item.count);
      fewer.disabled = item.count === 0;
      more.disabled = item.count >= S.COUNT_MAX;
      changed(item);
      paint();
    };
    fewer.disabled = item.count === 0;
    more.disabled = item.count >= S.COUNT_MAX;
    fewer.addEventListener('click', () => setCount(item.count - 1));
    more.addEventListener('click', () => setCount(item.count + 1));
    num.addEventListener('change', () => setCount(num.value));
    counter.append(fewer, num, more);
    wrap.appendChild(counter);

    // Where it is kept, with the places already used as picks.
    textField(wrap, item, 'place', 'stuff.place', 'stuff.place_hint', S.PLACE_MAX, 'stuff.place_placeholder');
    const others = places.filter((p) => p.toLowerCase() !== item.place.trim().toLowerCase());
    if (others.length) {
      const picks = el('div', 'row');
      for (const p of others) {
        const b = el('button', null, p, 'stuff.place_pick_hint');
        b.addEventListener('click', () => { item.place = p; changed(item); render(); });
        picks.appendChild(b);
      }
      wrap.appendChild(picks);
    }

    // Does it last?
    wrap.appendChild(el('label', null, t('stuff.kind')));
    const kind = el('div', 'row');
    const lasts = el('button', item.runs_out ? null : 'active', t('stuff.lasts'), 'stuff.lasts_hint');
    const runs = el('button', item.runs_out ? 'active' : null, t('stuff.runs_out'), 'stuff.runs_out_hint');
    lasts.setAttribute('aria-pressed', item.runs_out ? 'false' : 'true');
    runs.setAttribute('aria-pressed', item.runs_out ? 'true' : 'false');
    lasts.addEventListener('click', () => { if (item.runs_out) { item.runs_out = false; changed(item); } render(); });
    runs.addEventListener('click', () => { if (!item.runs_out) { item.runs_out = true; changed(item); } render(); });
    kind.append(lasts, runs);
    wrap.appendChild(kind);

    textField(wrap, item, 'lent_to', 'stuff.lent_to', 'stuff.lent_to_hint', S.LENT_MAX, 'stuff.lent_to_placeholder', paint);

    // Notes keep their lines.
    const notesId = `sf-notes-${item.id}`;
    const notesLabel = el('label', null, t('stuff.notes'));
    notesLabel.htmlFor = notesId;
    const notes = el('textarea', null, null, 'stuff.notes_hint');
    notes.id = notesId;
    notes.maxLength = S.NOTES_MAX;
    notes.value = item.notes;
    notes.addEventListener('input', () => { item.notes = S.clean(notes.value, S.NOTES_MAX, true); changed(item); });
    wrap.append(notesLabel, notes);

    // Done and Delete, or the question before a delete.
    const actions = el('div', 'row');
    if (confirmId === item.id) {
      const name = item.name.trim() || t('stuff.unnamed');
      wrap.appendChild(el('p', null, t('stuff.confirm_delete', { name })));
      const yes = el('button', 'danger', t('stuff.delete_yes'), 'stuff.delete_yes_hint');
      yes.addEventListener('click', () => {
        store.items = store.items.filter((it) => it.id !== item.id);
        openId = null;
        confirmId = null;
        changed(null);
        render();
      });
      const keep = el('button', null, t('stuff.keep'), 'stuff.keep_hint');
      keep.addEventListener('click', () => { confirmId = null; render(); });
      actions.append(yes, keep);
    } else {
      const done = el('button', 'primary', t('stuff.done'), 'stuff.done_hint');
      done.addEventListener('click', () => { openId = null; render(); });
      const del = el('button', 'danger', t('stuff.delete'), 'stuff.delete_hint');
      del.addEventListener('click', () => { confirmId = item.id; render(); });
      actions.append(done, del);
    }
    wrap.appendChild(actions);
    return wrap;
  }

  function add() {
    const input = $('sf-new');
    const name = input.value.trim();
    if (!name) return;
    const item = S.newItem(name);
    store.items.push(item);
    openId = item.id;
    openPlace = '';
    confirmId = null;
    filter = 'all';
    $('sf-search').value = '';
    input.value = '';
    $('sf-add').disabled = true;
    changed(null);
    render();
  }

  /** Open your list: the identity this browser keeps, and the key the list is kept under. */
  async function open() {
    try {
      if (!S || typeof window.getPqIdentity !== 'function' || typeof window.getPqStuffKey !== 'function' || !window.indexedDB) throw new Error('not on this page');
      const id = await window.getPqIdentity();
      const key = id && await window.getPqStuffKey();
      if (!id || !key) throw new Error('no identity this page can open');
      store = await S.openStore(id.dilithiumPublicHex, key, window.indexedDB);
      await store.load();
    } catch (e) {
      console.info('[stuff] your stuff is not open here:', e && e.message);
      $('sf-locked').hidden = false;
      return;
    }
    $('sf-open').hidden = false;
    showProblem();
    const input = $('sf-new');
    input.addEventListener('input', () => { $('sf-add').disabled = !input.value.trim(); });
    input.addEventListener('keydown', (e) => { if (e.key === 'Enter') add(); });
    $('sf-add').addEventListener('click', add);
    $('sf-search').addEventListener('input', render);
    for (const b of document.querySelectorAll('#sf-filters [data-filter]')) {
      b.addEventListener('click', () => { filter = b.getAttribute('data-filter'); render(); });
    }
    render();
    // Back to this tab: take in what another tab wrote meanwhile (each save merges too, so nothing
    // is lost either way; this keeps what is shown current). Not while a field is being typed in.
    document.addEventListener('visibilitychange', () => {
      if (document.visibilityState !== 'visible') return;
      const typing = document.activeElement && $('sf-list').contains(document.activeElement);
      if (typing) return;
      store.refresh().then(() => { showProblem(); render(); });
    });
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', open);
  else open();
})();
