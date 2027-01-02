// Earnings: what you earned, paid and sold, kept encrypted in this browser (docs/design/earnings.md, rung 1). The twin of
// src/gui/pages/earnings.rs: the same words by key, in the same order. The entries and the sums are /shared/earnings.js,
// the encrypted list is /shared/sealed-list.js, and nothing here is ever sent.
//
// The entry being written stands above the list and not in it, so that changing its day never moves it from under the cursor.

import * as E from '/shared/earnings.js';
import { amountWords, dateString, dollars } from '/shared/server-books.js';
import { dayWords, kindKey, today } from '/shared/money-view.js';

const $ = (id) => document.getElementById(id);
const t = (key, vars) => window.i18n.t(key, vars);
const WAYS = ['in', 'cost', 'sold'];

let store = null;
let kinds = []; // data/donate/income_kinds.json, as in a server's books
let year = null; // the one shown; this year until another is pressed
let openId = null;
let asking = false; // Delete was pressed

/** An element with a class, its words, and a hint by key (every control says what it does). */
function el(tag, cls, words, hint) {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (words != null) e.textContent = words;
  if (hint) {
    e.setAttribute('data-i18n-tip', hint);
    e.setAttribute('data-tip-desc', t(hint));
  }
  if (tag === 'button') e.type = 'button';
  return e;
}

function button(words, cls, hint, press) {
  const b = el('button', `hos-button ${cls}`, words, hint);
  b.addEventListener('click', press);
  return b;
}

const now = () => Math.floor(Date.now() / 1000);
const opened = () => store.items.find((e) => e.id === openId);

/** How many minutes this computer's clock stood ahead of UTC on `day` at `time` (noon while no time is written). */
function zoneOn(day, time) {
  const at = new Date(`${day}T${time || '12:00'}`);
  return Number.isNaN(at.getTime()) ? 0 : 0 - at.getTimezoneOffset();
}

function save() {
  store.save().then(showProblem);
}

function showProblem() {
  const box = $('ea-problem');
  const p = store.problem();
  let words = store.failed() ? t('earnings.not_saved', { why: store.failed() }) : '';
  if (p) words = p.kind === 'kept' ? t('earnings.kept_aside', { path: p.key }) : t('earnings.unreadable', { why: 'IndexedDB' });
  box.textContent = words;
  // A list kept aside is a warning, one that cannot be read or saved an error, as in the app.
  box.classList.toggle('warning', !!p && p.kind === 'kept');
  box.classList.toggle('danger', !p || p.kind !== 'kept');
  box.hidden = !words;
}

/** What an entry still lacks, in words; '' once it counts. */
function lacks(e) {
  const v = E.value(e, E.MONEY);
  return v.lacks ? t(`earnings.lacks_${v.lacks}`) : '';
}

// ── A year and its entries ──

function paintSums() {
  const thisYear = dateString(today()).slice(0, 4);
  const all = [...new Set([...E.years(store.items), thisYear])].sort().reverse();
  const shown = all.includes(year) ? year : thisYear;
  $('ea-years').replaceChildren(...all.map((y) => {
    const b = button(y, y === shown ? 'secondary active' : 'secondary', 'earnings.year_hint', () => { year = y; paint(); });
    b.setAttribute('aria-pressed', String(y === shown));
    return b;
  }));
  const s = E.sums(store.items, shown, E.MONEY);
  $('ea-sums').replaceChildren(...['came_in', 'gifts', 'paid', 'sold'].map((name) => {
    const card = el('div', 'hos-card');
    card.append(el('span', 'small', t(`earnings.${name}`)), el('span', 'n', dollars(s[name])));
    return card;
  }));
  $('ea-unfinished').textContent = window.i18n.tn('earnings.unfinished', s.unfinished);
  $('ea-unfinished').hidden = !s.unfinished;
  return shown;
}

function row(e) {
  const box = el('div', 'hos-card entry');
  const line = el('div', 'row');
  line.append(button(e.who.trim() || t('earnings.unnamed'), 'ghost name', 'earnings.open_hint', () => open(e.id)));
  const v = E.value(e, E.MONEY);
  if (!v.lacks) line.append(el('span', '', e.unit === E.MONEY ? dollars(v.cents) : `${dollars(v.cents)} (${amountWords(e.amount, e.unit)})`));
  const gift = e.kind === 'in' && e.gift;
  line.append(el('span', { in: 'came', cost: 'small', sold: 'sold' }[e.kind], t(`earnings.tag_${gift ? 'gift' : e.kind}`)));
  if (e.kind === 'in' && e.what) line.append(el('span', 'small', t(kindKey(e.what))));
  if (E.yearOf(e)) line.append(el('span', 'small', dayWords(e.day)));
  box.append(line);
  if (v.lacks) box.append(el('p', 'small wants', lacks(e)));
  return box;
}

/** The sums and the list, without the open entry, which stands above. */
function paint() {
  const shown = E.ofYear(store.items, paintSums()).filter((e) => e.id !== openId);
  $('ea-list').replaceChildren(...shown.map(row));
  if (!shown.length && !openId) $('ea-list').append(el('p', '', t('earnings.empty')));
}

// ── The entry being written ──

function open(id) {
  openId = id;
  asking = false;
  drawForm();
  paint();
  if (id) $('ea-form').scrollIntoView({ block: 'start' });
}

/** Keep a change of the open entry as it is typed; only what shows it is painted again, never the field typed in. */
function changed(e) {
  e.updated_at = Math.max(now(), e.updated_at + 1);
  save();
  paint();
  const words = lacks(e);
  $('ea-lacks').textContent = words;
  $('ea-lacks').hidden = !words;
  // Only what came in something else than the country's own money needs a value of that day.
  for (const box of $('ea-form').querySelectorAll('[data-other]')) box.hidden = e.unit === '' || e.unit === E.MONEY;
}

/** A label over a field bound to `e[name]`. */
function field(e, name, label, hint, type = 'text', max = E.SHORT_MAX) {
  const box = el('div');
  const input = el(type === 'lines' ? 'textarea' : 'input', 'hos-text', null, hint);
  input.id = `ea-${name}`;
  if (type !== 'lines') input.type = type;
  if (type === 'text' || type === 'lines') input.maxLength = max;
  input.value = e[name];
  const words = el('label', '', t(label));
  words.htmlFor = input.id;
  input.addEventListener('input', () => {
    let typed = E.clean(input.value, max, type === 'lines');
    // A space typed into a number or the letters of a coin is never meant.
    if (['amount', 'unit', 'worth', 'cut'].includes(name)) typed = typed.replace(/\s/g, '');
    if (name === 'unit') typed = typed.toUpperCase();
    e[name] = typed;
    if (name === 'day' || name === 'time') e.zone = zoneOn(e.day, e.time);
    changed(e);
  });
  box.append(words, input);
  return box;
}

const two = (...boxes) => { const box = el('div', 'two'); box.append(...boxes); return box; };
const other = (box) => { box.setAttribute('data-other', ''); return box; };

/** What kind of income it is: a button for each, and the sentence of the one chosen. None is chosen beforehand. */
function kindField(e) {
  const box = el('div');
  const draw = () => {
    const known = kinds.includes(e.what) || !e.what ? kinds : [...kinds, e.what];
    const line = el('div', 'row');
    line.append(...known.map((k) => {
      const b = button(t(kindKey(k)), k === e.what ? 'secondary active' : 'secondary', `${kindKey(k)}_what`, () => { e.what = k; draw(); changed(e); });
      b.setAttribute('aria-pressed', String(k === e.what));
      return b;
    }));
    box.replaceChildren(el('span', 'label', t('books_admin.kind')), line);
    if (e.what) box.append(el('p', 'small', t(`${kindKey(e.what)}_what`)));
  };
  draw();
  return box;
}

function giftField(e) {
  const words = el('label', 'tick', null, 'earnings.gift_hint');
  const tick = el('input', 'hos-check');
  tick.type = 'checkbox';
  tick.id = 'ea-gift';
  tick.checked = e.gift;
  tick.addEventListener('change', () => { e.gift = tick.checked; changed(e); });
  words.append(tick, el('span', '', t('earnings.gift')));
  return words;
}

function drawEnd() {
  const line = $('ea-end');
  if (!asking) {
    line.replaceChildren(
      button(t('earnings.done'), 'primary', 'earnings.done_hint', () => open(null)),
      button(t('earnings.delete'), 'danger', 'earnings.delete_hint', () => { asking = true; drawEnd(); }),
    );
    return;
  }
  const gone = button(t('earnings.delete_yes'), 'danger', 'earnings.delete_yes_hint', () => {
    store.items = store.items.filter((e) => e.id !== openId);
    save();
    open(null);
  });
  line.replaceChildren(el('p', '', t('earnings.confirm_delete')), gone, button(t('earnings.keep'), 'secondary', 'earnings.keep_hint', () => { asking = false; drawEnd(); }));
}

function drawForm() {
  const form = $('ea-form');
  const e = opened();
  form.hidden = !e;
  form.replaceChildren();
  if (!e) return;
  const missing = el('p', 'wants');
  missing.id = 'ea-lacks';
  const end = el('div', 'row');
  end.id = 'ea-end';
  const sold = e.kind === 'sold';
  form.append(
    el('p', '', t(`earnings.add_${e.kind}`)),
    missing,
    two(field(e, 'day', 'earnings.day', 'earnings.day_hint', 'date'), field(e, 'time', 'earnings.time', 'earnings.time_hint', 'time')),
    field(e, 'who', `earnings.who_${e.kind}`, `earnings.who_${e.kind}_hint`, 'text', E.WHO_MAX),
    two(field(e, 'amount', 'earnings.amount', 'earnings.amount_hint'), field(e, 'unit', 'earnings.unit', 'earnings.unit_hint', 'text', 10)),
    other(field(e, 'worth', sold ? 'earnings.worth_sold' : 'earnings.worth', 'earnings.worth_hint')),
  );
  if (!sold) form.append(other(field(e, 'read_at', 'earnings.read_at', 'earnings.read_at_hint', 'text', E.WHO_MAX)));
  if (e.kind !== 'cost') form.append(field(e, 'cut', 'earnings.cut', 'earnings.cut_hint'));
  if (e.kind === 'in') form.append(kindField(e), giftField(e));
  form.append(
    field(e, 'proof', 'earnings.proof', 'earnings.proof_hint', 'text', E.WHO_MAX),
    field(e, 'why', `earnings.why_${e.kind}`, 'earnings.why_hint', 'lines', E.LONG_MAX),
    end,
  );
  drawEnd();
  const words = lacks(e);
  missing.textContent = words;
  missing.hidden = !words;
  for (const box of form.querySelectorAll('[data-other]')) box.hidden = e.unit === '' || e.unit === E.MONEY;
}

/** Start an entry of today and open it. What is sold is coins, so its unit is theirs to write. */
function add(kind) {
  const day = dateString(today());
  const e = E.clamped({ id: window.HosSealedList.newId(), kind, day, zone: zoneOn(day, ''), unit: kind === 'sold' ? '' : E.MONEY, created_at: now(), updated_at: now() });
  store.items.push(e);
  year = null;
  save();
  open(e.id);
}

async function start() {
  try {
    if (!window.HosSealedList || !window.indexedDB) throw new Error('not on this page');
    const id = await window.getPqIdentity();
    const key = id && await window.getPqEarningsKey();
    if (!id || !key) throw new Error('no identity this page can open');
    store = await window.HosSealedList.openList({ db: 'humanity_earnings', name: 'earnings', me: id.dilithiumPublicHex, key, idb: window.indexedDB, body: E.body, itemsOf: E.itemsOf });
    await store.load();
  } catch (e) {
    console.info('[earnings] not open here:', e && e.message);
    $('ea-locked').hidden = false;
    return;
  }
  try {
    kinds = (await (await fetch('/data/donate/income_kinds.json', { cache: 'no-cache' })).json()).kinds;
  } catch (e) {
    console.warn('[earnings] the kinds of income did not load', e);
  }
  $('ea-open').hidden = false;
  showProblem();
  for (const kind of WAYS) $(`ea-add-${kind}`).addEventListener('click', () => add(kind));
  paint();
  // Back to this tab: take in what another tab wrote meanwhile, but never while an entry is being written.
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible' && !openId) store.refresh().then(() => { showProblem(); paint(); });
  });
}

start();
