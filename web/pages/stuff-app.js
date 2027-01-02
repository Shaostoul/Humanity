// Stuff, the website's page (docs/design/stuff.md rung 1, 2026-12-10): the mirror of the desktop's
// src/gui/pages/stuff.rs. What you own, how many, and where each thing is kept, grouped by place;
// a search; the filters All, Lasts, Runs out and Lent out; a tap on a thing opens it to change.
// The list is kept encrypted in this browser only (web/shared/stuff-store.js), never sent.
// The number on a thing's label is looked up here in the US agency's list of recalls (web/shared/recalls.js).
// Built with DOM calls and textContent, so no words a person typed are ever read as markup. It looks like
// the app's (2026-12-22) on the shared widgets of web/shared/theme.css.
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
  let R = null; // /shared/recalls.js
  let dayWords = String; // /shared/money-view.js
  let recalls = null; // not asked for yet, 'looking', 'unread', or the list
  const paints = []; // what to paint again when the list comes, or a number changes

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
    // A list kept aside is a warning, one that cannot be read or saved an error, as in the app.
    box.classList.toggle('warning', !!p && p.kind === 'kept');
    box.classList.toggle('danger', !(p && p.kind === 'kept'));
    box.hidden = !words;
  }

  function shown() {
    const needle = $('sf-search').value.trim().toLowerCase();
    return store.items.filter((it) => it.id === openId || (S.keeps(filter, it) && S.matches(it, needle)));
  }

  /** Draw the list again. `held` names the control the keyboard goes on to (each has its id): the one
   *  pressed is drawn anew, or gone, and the keyboard fell out of the page with it. */
  function render(held) {
    draw();
    lookUp();
    const next = held && $(held);
    if (next) next.focus();
  }

  // ── Recalls, as in src/gui/pages/stuff_recalls.rs ──

  /** The recalls that name the thing's number. */
  const naming = (item) => (recalls && recalls.naming ? recalls.naming(item.model) : []);

  /** Ask for the list once a thing has a number that can be compared, and paint what it says. */
  function lookUp() {
    if (!recalls && store.items.some((it) => R.key(it.model))) {
      recalls = 'looking';
      R.read().then((list) => { recalls = list; }, (e) => {
        console.info('[stuff] the recalls could not be read:', e && e.message);
        recalls = 'unread';
      }).then(paintRecalls);
    }
    paintRecalls();
  }

  function paintRecalls() {
    const named = store.items.filter((it) => naming(it).length).length;
    $('sf-recalls').textContent = named ? tn('stuff.recall.notice', named) : '';
    $('sf-recalls').hidden = !named;
    for (const paint of paints) paint();
  }

  /** Under the number of the open thing: what the list says of it. */
  function recallsOf(item) {
    const box = el('div', 'recall');
    const say = (words, cls) => box.appendChild(el('p', cls, words));
    paints.push(() => {
      box.textContent = '';
      if (!item.model.trim()) return;
      if (!R.key(item.model)) return say(t('stuff.recall.short'), 'quiet');
      if (!recalls || !recalls.naming) return say(t(recalls === 'looking' ? 'stuff.recall.looking' : 'stuff.recall.unread'), 'quiet');
      const named = naming(item);
      if (!named.length) return say(t('stuff.recall.none', { day: dayWords(recalls.read) }), 'quiet');
      say(t('stuff.recall.compare'), 'compare');
      for (const r of named) {
        say(t('stuff.recall.title', { day: dayWords(r.day), title: r.title }));
        const a = box.appendChild(el('a', 'hos-button secondary', t('stuff.recall.open'), 'stuff.recall.open_hint'));
        a.href = r.link;
        a.target = '_blank';
        a.rel = 'noopener';
      }
      say(t('stuff.recall.credit'), 'quiet');
    });
    return box;
  }

  function draw() {
    paints.length = 0;
    for (const b of document.querySelectorAll('#sf-filters [data-filter]')) {
      const on = b.getAttribute('data-filter') === filter;
      b.classList.toggle('active', on);
      b.setAttribute('aria-pressed', on ? 'true' : 'false');
    }
    const list = $('sf-list');
    list.textContent = '';
    const items = shown();
    $('sf-count').textContent = tn('stuff.count', items.length);
    if (store.items.length === 0) {
      list.appendChild(el('p', null, t('stuff.empty')));
      return;
    }
    if (items.length === 0) {
      list.appendChild(el('p', null, t('stuff.none_match')));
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
    const box = el('div', isOpen ? 'hos-card thing open' : 'hos-card thing');
    const line = el('div', 'row');
    const name = el('button', 'hos-button ghost name', null, 'stuff.open_hint');
    name.id = `sf-open-${item.id}`;
    name.setAttribute('aria-expanded', isOpen ? 'true' : 'false');
    name.addEventListener('click', () => {
      openId = isOpen ? null : item.id;
      openPlace = item.place.trim();
      confirmId = null;
      render(name.id);
    });
    line.appendChild(name);
    // The line's words, painted again in place as fields change (no rebuild under the pointer).
    const paint = () => {
      name.textContent = item.name.trim() || t('stuff.unnamed');
      for (const tag of line.querySelectorAll('.tag')) tag.remove();
      if (naming(item).length) line.appendChild(el('span', 'tag recalled', t('stuff.recall.tag')));
      if (item.count !== 1) line.appendChild(el('span', 'tag', t('stuff.count_tag', { n: item.count })));
      if (item.runs_out) line.appendChild(el('span', 'tag runs-out', t('stuff.runs_out_tag')));
      if (item.lent_to.trim()) line.appendChild(el('span', 'tag lent', t('stuff.lent_to_tag', { who: item.lent_to.trim() })));
    };
    paint();
    paints.push(paint);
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
    const input = el('input', 'hos-text', null, hintKey);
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

    textField(wrap, item, 'model', 'stuff.model', 'stuff.model_hint', S.MODEL_MAX, 'stuff.model_placeholder', lookUp);
    wrap.appendChild(recallsOf(item));

    // How many: fewer, the number, more.
    wrap.appendChild(el('span', 'label', t('stuff.how_many')));
    const counter = el('div', 'row');
    const fewer = el('button', 'hos-button secondary', '-', 'stuff.fewer_hint');
    fewer.setAttribute('aria-label', t('stuff.fewer'));
    const num = el('input', 'hos-text', null, 'stuff.how_many_hint');
    num.type = 'number';
    num.min = '0';
    num.max = String(S.COUNT_MAX);
    num.value = String(item.count);
    num.setAttribute('aria-label', t('stuff.how_many'));
    const more = el('button', 'hos-button secondary', '+', 'stuff.more_hint');
    more.setAttribute('aria-label', t('stuff.more'));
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
        const b = el('button', 'hos-button ghost', p, 'stuff.place_pick_hint');
        b.addEventListener('click', () => { item.place = p; changed(item); render(`sf-place-${item.id}`); });
        picks.appendChild(b);
      }
      wrap.appendChild(picks);
    }

    // Does it last?
    wrap.appendChild(el('span', 'label', t('stuff.kind')));
    const kind = el('div', 'row');
    const lasts = el('button', `hos-button secondary${item.runs_out ? '' : ' active'}`, t('stuff.lasts'), 'stuff.lasts_hint');
    const runs = el('button', `hos-button secondary${item.runs_out ? ' active' : ''}`, t('stuff.runs_out'), 'stuff.runs_out_hint');
    lasts.id = 'sf-lasts';
    runs.id = 'sf-runs-out';
    lasts.setAttribute('aria-pressed', item.runs_out ? 'false' : 'true');
    runs.setAttribute('aria-pressed', item.runs_out ? 'true' : 'false');
    lasts.addEventListener('click', () => { if (item.runs_out) { item.runs_out = false; changed(item); } render(lasts.id); });
    runs.addEventListener('click', () => { if (!item.runs_out) { item.runs_out = true; changed(item); } render(runs.id); });
    kind.append(lasts, runs);
    wrap.appendChild(kind);

    textField(wrap, item, 'lent_to', 'stuff.lent_to', 'stuff.lent_to_hint', S.LENT_MAX, 'stuff.lent_to_placeholder', paint);

    // Notes keep their lines.
    const notesId = `sf-notes-${item.id}`;
    const notesLabel = el('label', null, t('stuff.notes'));
    notesLabel.htmlFor = notesId;
    const notes = el('textarea', 'hos-text', null, 'stuff.notes_hint');
    notes.rows = 3;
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
      const yes = el('button', 'hos-button danger', t('stuff.delete_yes'), 'stuff.delete_yes_hint');
      yes.addEventListener('click', () => {
        store.items = store.items.filter((it) => it.id !== item.id);
        openId = null;
        confirmId = null;
        changed(null);
        render('sf-new');
      });
      const keep = el('button', 'hos-button secondary', t('stuff.keep'), 'stuff.keep_hint');
      keep.id = 'sf-keep';
      keep.addEventListener('click', () => { confirmId = null; render('sf-delete'); });
      actions.append(yes, keep);
    } else {
      const done = el('button', 'hos-button primary', t('stuff.done'), 'stuff.done_hint');
      done.addEventListener('click', () => { openId = null; render(`sf-open-${item.id}`); });
      const del = el('button', 'hos-button danger', t('stuff.delete'), 'stuff.delete_hint');
      del.id = 'sf-delete';
      del.addEventListener('click', () => { confirmId = item.id; render('sf-keep'); });
      actions.append(done, del);
    }
    wrap.appendChild(actions);
    return wrap;
  }

  function add() {
    const input = $('sf-new');
    const name = input.value.trim();
    if (!name) return;
    input.value = '';
    $('sf-add').disabled = true;
    put(S.newItem(name));
  }

  /** Put a thing on the list and open it. */
  function put(item) {
    store.items.push(item);
    openId = item.id;
    openPlace = '';
    confirmId = null;
    filter = 'all';
    $('sf-search').value = '';
    changed(null);
    render();
  }

  /** What the Market's shelf brings ("I own one", real-products.js). It waited in this tab while the list was locked. */
  async function takeBrought() {
    const name = sessionStorage.getItem('hos_own');
    if (!name) return;
    const p = await (await import('/pages/real-products.js')).product(name);
    sessionStorage.removeItem('hos_own');
    if (p) put({ ...S.newItem(p.name), model: S.clean((p.models || [])[0], S.MODEL_MAX, false) });
  }

  /** Open your list: the identity this browser keeps, and the key the list is kept under. */
  async function open() {
    $('sf-opening').hidden = false;
    try {
      if (!S || typeof window.getPqIdentity !== 'function' || typeof window.getPqStuffKey !== 'function' || !window.indexedDB) throw new Error('not on this page');
      const id = await window.getPqIdentity();
      const key = id && await window.getPqStuffKey();
      if (!id || !key) throw new Error('no identity this page can open');
      store = await S.openStore(id.dilithiumPublicHex, key, window.indexedDB);
      await store.load();
      R = await import('/shared/recalls.js');
      ({ dayWords } = await import('/shared/money-view.js'));
    } catch (e) {
      console.info('[stuff] your stuff is not open here:', e && e.message);
      $('sf-opening').hidden = true;
      window.HosSignIn.show($('sf-locked'), { words: i18n.t('stuff.signed_out'), picture: 'choice_stuff', page: 'nav.stuff', open });
      return;
    }
    $('sf-opening').hidden = true;
    $('sf-open').hidden = false;
    showProblem();
    const input = $('sf-new');
    input.addEventListener('input', () => { $('sf-add').disabled = !input.value.trim(); });
    input.addEventListener('keydown', (e) => { if (e.key === 'Enter') add(); });
    $('sf-add').addEventListener('click', add);
    $('sf-search').addEventListener('input', () => render());
    for (const b of document.querySelectorAll('#sf-filters [data-filter]')) {
      b.addEventListener('click', () => { filter = b.getAttribute('data-filter'); render(); });
    }
    render();
    takeBrought().catch((e) => console.warn('[stuff] what the shelf brought', e));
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
