// Earnings: what you earned, paid and sold, kept encrypted in this browser (docs/design/earnings.md, rungs 1 to 4). The twin of
// src/gui/pages/earnings.rs: the same words by key, in the same order. The entries and the sums are /shared/earnings.js,
// the encrypted list is /shared/sealed-list.js, and nothing here is ever sent.
//
// The entry being written stands above the list and not in it, so that changing its day never moves it from under the cursor.

import * as E from '/shared/earnings.js';
import { files, proofs } from '/shared/earnings-tables.js';
import { zipStored } from '/shared/held-seal.js';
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
let savedYear = null; // the year last saved for a tax adviser
let removing = null; // the kept file whose Remove was pressed
let told = null; // what the last press on a kept file came to, { kind, words }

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

/** Write the list, and once it is written delete the kept files that left it. */
function save(gone = []) {
  store.save().then((done) => {
    showProblem();
    if (done) return store.dropFiles(gone.map((f) => f.id));
    return undefined;
  }).catch((e) => console.warn('[earnings] a kept file stayed behind, sealed', e));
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
  const lack = E.lacking(e, E.MONEY);
  return lack ? t(`earnings.lacks_${lack}`) : '';
}

/** "gain $25" or "loss $25". */
const gainWords = (cents) => t(cents < 0 ? 'earnings.loss' : 'earnings.gain', { amount: dollars(Math.abs(cents)) });

/** The name an entry goes by in the list: who it was with, or for coins moved from which wallet into which. */
function nameOf(e) {
  const wallet = (name) => name.trim() || t('earnings.unnamed_wallet');
  return e.kind === 'moved' ? t('earnings.moved_row', { from: wallet(e.wallet), into: wallet(e.into) }) : e.who.trim() || t('earnings.unnamed');
}

/** Why the gain of coins that left is not known, as a line; null when it is, or when they were only moved. */
function openPoint(e, o) {
  if (o && o.missing) return el('p', 'small wants', t('earnings.missing', { coins: amountWords(o.missing, e.unit) }));
  return o && o.gift && e.kind !== 'moved' ? el('p', 'small', t('earnings.gift_gain')) : null;
}

/** Where the coins of the open entry came from, a line for each part. */
function paintFrom(e) {
  const o = E.origins(store.items, E.MONEY).get(store.items.indexOf(e));
  const lines = !o ? [] : o.pieces.map((p) => {
    const source = store.items[p.from];
    return el('p', 'small', t('earnings.came_from', { coins: amountWords(p.amount, e.unit), who: nameOf(source), day: dayWords(source.day), worth: dollars(p.cost) }));
  });
  if (o && o.gain !== null) lines.push(el('p', o.gain < 0 ? '' : 'came', gainWords(o.gain)));
  if (o && o.pieces.length) lines.push(el('p', 'small', t('earnings.first_out')));
  $('ea-from').replaceChildren(...lines, ...[openPoint(e, o)].filter(Boolean));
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
  $('ea-gain').textContent = t('earnings.gain_year', { sum: gainWords(s.gain), long: gainWords(s.gain_long) });
  $('ea-gain').hidden = !s.gain && !s.gain_long;
  $('ea-gain-unknown').textContent = window.i18n.tn('earnings.gain_unknown', s.gain_unknown);
  $('ea-gain-unknown').hidden = !s.gain_unknown;
  $('ea-unfinished').textContent = window.i18n.tn('earnings.unfinished', s.unfinished);
  $('ea-unfinished').hidden = !s.unfinished;
  $('ea-save-row').hidden = !store.items.some((e) => E.yearOf(e) === shown);
  $('ea-save').onclick = () => saveYear(shown);
  for (const id of ['ea-saved', 'ea-without']) $(id).hidden = savedYear !== shown || !$(id).textContent;
  paintYearEnd();
  return shown;
}

/** The year as one file for a tax adviser, by the browser's own download. It is not locked, and the line under it says so. */
async function saveYear(shown) {
  // Only a kind of income can be one that nobody here knows.
  const say = (key, vars) => t(window.i18n.has(key) ? key : 'books.kind_unknown', vars);
  const parts = files(store.items, shown, E.MONEY, say).map(([name, text]) => ({ name, data: new TextEncoder().encode(text) }));
  const without = [];
  for (const { file, name } of proofs(store.items, shown)) {
    const data = await store.openFile(file.id);
    if (data) parts.push({ name: `${t('earnings.save_proofs')}/${name}`, data });
    else without.push(name);
  }
  const name = `earnings-${shown}.zip`;
  download(name, zipStored(parts));
  savedYear = shown;
  $('ea-saved').textContent = t('earnings.saved', { path: name });
  $('ea-without').textContent = without.length ? t('earnings.save_without', { names: without.join('; ') }) : '';
  $('ea-saved').hidden = false;
  $('ea-without').hidden = !without.length;
}

/** Hand `data` to the browser's own download. */
function download(name, data) {
  const a = document.createElement('a'); // hint-exempt: never shown, it only starts the browser's own download
  a.href = URL.createObjectURL(new Blob([data]));
  a.download = name;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(a.href), 60000);
}

/** After a year that brought fees in coins: what was left unclaimed on its last day? Asked until an entry says so. */
function paintYearEnd() {
  const end = E.yearEndOpen(store.items, today(), E.MONEY);
  $('ea-year-end').hidden = !end;
  if (!end) return;
  const write = (amount) => {
    const e = fresh('waiting', end.day, { unit: end.unit, amount });
    year = end.day.slice(0, 4);
    open(amount ? null : e.id);
  };
  const line = el('div', 'row');
  line.append(
    button(t('earnings.year_end_add'), 'secondary', 'earnings.year_end_add_hint', () => write('')),
    button(t('earnings.year_end_none'), 'secondary', 'earnings.year_end_none_hint', () => write('0')),
  );
  $('ea-year-end').replaceChildren(el('p', 'hos-alert', t('earnings.year_end', { day: dayWords(end.day) })), line);
}

function row(e, o) {
  const box = el('div', 'hos-card entry');
  const line = el('div', 'row');
  line.append(button(nameOf(e), 'ghost name', 'earnings.open_hint', () => open(e.id)));
  const v = E.value(e, E.MONEY);
  const coins = amountWords(e.amount, e.unit);
  if (!v.lacks) line.append(el('span', '', e.unit === E.MONEY ? dollars(v.cents) : v.cents ? `${dollars(v.cents)} (${coins})` : coins));
  const gift = e.kind === 'in' && e.gift;
  line.append(el('span', { in: 'came', sold: 'sold' }[e.kind] || 'small', t(`earnings.tag_${gift ? 'gift' : e.kind}`)));
  if (o && o.gain !== null) line.append(el('span', o.gain < 0 ? 'small' : 'came', gainWords(o.gain)));
  if (e.kind === 'in' && e.what) line.append(el('span', 'small', t(kindKey(e.what))));
  if (E.yearOf(e)) line.append(el('span', 'small', dayWords(e.day)));
  box.append(line);
  if (v.lacks) box.append(el('p', 'small wants', lacks(e)));
  const point = openPoint(e, o);
  if (point) box.append(point);
  return box;
}

/** The sums and the list, without the open entry, which stands above. */
function paint() {
  const shown = E.ofYear(store.items, paintSums()).filter((e) => e.id !== openId);
  const gone = E.origins(store.items, E.MONEY);
  $('ea-list').replaceChildren(...shown.map((e) => row(e, gone.get(store.items.indexOf(e)))));
  if (!shown.length && !openId) $('ea-list').append(el('p', '', t('earnings.empty')));
}

// ── The entry being written ──

function open(id) {
  openId = id;
  asking = false;
  removing = null;
  told = null;
  drawForm();
  paint();
  if (id) $('ea-form').scrollIntoView({ block: 'start' });
}

/** Keep a change of the open entry as it is typed; only what shows it is painted again, never the field typed in. `gone`: the kept files it lost. */
function changed(e, gone = []) {
  e.updated_at = Math.max(now(), e.updated_at + 1);
  save(gone);
  paint();
  const words = lacks(e);
  $('ea-lacks').textContent = words;
  $('ea-lacks').hidden = !words;
  paintFrom(e);
  showOther(e);
}

/** Only coins, and what came in something else than the country's own money, need a value of that day and a wallet. */
function showOther(e) {
  for (const box of $('ea-form').querySelectorAll('[data-other]')) box.hidden = !E.OF_COINS.includes(e.kind) && (e.unit === '' || e.unit === E.MONEY);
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

/** What happened to the coins: sold, bought, moved, or not claimed yet. */
function coinKinds(e) {
  const line = el('div', 'row');
  line.append(...E.OF_COINS.map((kind) => {
    const b = button(t(`earnings.kind_${kind}`), kind === e.kind ? 'secondary active' : 'secondary', `earnings.kind_${kind}_hint`, () => { e.kind = kind; drawForm(); changed(e); });
    b.setAttribute('aria-pressed', String(kind === e.kind));
    return b;
  }));
  return line;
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

/** The files kept with the entry: each with a copy to save and a way to delete it, asked about first, and one to add. */
function drawFiles(e) {
  const box = $('ea-files');
  box.replaceChildren();
  if (e.files.length) box.append(el('p', 'small', t('earnings.files')));
  for (const file of e.files) {
    const line = el('div', 'row');
    if (removing === file.id) {
      line.append(
        button(t('earnings.delete_yes'), 'danger', 'earnings.file_remove_yes_hint', () => {
          e.files = e.files.filter((f) => f.id !== file.id);
          removing = null;
          drawFiles(e);
          changed(e, [file]);
        }),
        button(t('earnings.keep'), 'secondary', 'earnings.file_keep_hint', () => { removing = null; drawFiles(e); }),
      );
      box.append(el('p', '', t('earnings.file_ask', { name: file.name })), line);
      continue;
    }
    line.append(
      button(t('earnings.file_save'), 'secondary', 'earnings.file_save_hint', async () => {
        const data = await store.openFile(file.id);
        if (data) download(file.name, data);
        told = data ? { kind: 'info', words: t('earnings.file_saved', { path: file.name }) } : { kind: 'danger', words: t('earnings.file_missing', { name: file.name }) };
        drawFiles(e);
      }),
      button(t('earnings.file_remove'), 'secondary', 'earnings.file_remove_hint', () => { removing = file.id; told = null; drawFiles(e); }),
    );
    box.append(el('p', 'file', file.name), line);
  }
  if (told) box.append(el('p', `hos-alert ${told.kind}`, told.words));
  if (e.files.length >= E.FILES_MAX) { box.append(el('p', 'small', t('earnings.files_full', { max: E.FILES_MAX }))); return; }
  const pick = el('input', '', null, 'earnings.file_add_hint');
  pick.type = 'file';
  pick.multiple = true;
  pick.hidden = true;
  pick.addEventListener('change', () => keepFiles(e, [...pick.files]));
  box.append(button(t('earnings.file_add'), 'secondary', 'earnings.file_add_hint', () => pick.click()), pick);
}

/** Keep a copy of each of `chosen` with the entry, as many as it can hold, and say which was not kept. */
async function keepFiles(e, chosen) {
  const not = [];
  for (const file of chosen) {
    if (e.files.length >= E.FILES_MAX) break;
    if (file.size > E.FILE_BYTES_MAX) { not.push(t('earnings.file_too_big', { name: file.name, max: E.FILE_BYTES_MAX / 1024 / 1024 })); continue; }
    const id = window.HosSealedList.newId();
    try {
      await store.keepFile(id, new Uint8Array(await file.arrayBuffer()));
      e.files.push({ id, name: E.clean(file.name, E.WHO_MAX) });
    } catch (err) {
      not.push(t('earnings.file_failed', { name: file.name, why: String((err && err.message) || err) }));
    }
  }
  told = not.length ? { kind: 'danger', words: not.join('\n') } : null;
  changed(e);
  if (openId === e.id) drawFiles(e);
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
    const { files: kept } = opened();
    store.items = store.items.filter((e) => e.id !== openId);
    save(kept);
    open(null);
  });
  const ask = opened().files.length ? `${t('earnings.confirm_delete')} ${t('earnings.files_go_too')}` : t('earnings.confirm_delete');
  line.replaceChildren(el('p', '', ask), gone, button(t('earnings.keep'), 'secondary', 'earnings.keep_hint', () => { asking = false; drawEnd(); }));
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
  const from = el('div');
  from.id = 'ea-from';
  const kept = el('div');
  kept.id = 'ea-files';
  const coins = E.OF_COINS.includes(e.kind);
  const moved = e.kind === 'moved';
  form.append(el('p', '', t(coins ? 'earnings.add_coins' : `earnings.add_${e.kind}`)));
  if (coins) form.append(coinKinds(e));
  form.append(
    missing,
    two(field(e, 'day', 'earnings.day', 'earnings.day_hint', 'date'), field(e, 'time', 'earnings.time', 'earnings.time_hint', 'time')),
    ...(moved ? [] : [field(e, 'who', `earnings.who_${e.kind}`, `earnings.who_${e.kind}_hint`, 'text', E.WHO_MAX)]),
    two(field(e, 'amount', 'earnings.amount', 'earnings.amount_hint'), field(e, 'unit', 'earnings.unit', 'earnings.unit_hint', 'text', 10)),
  );
  if (e.kind !== 'waiting') form.append(other(field(e, 'wallet', moved ? 'earnings.wallet_from' : 'earnings.wallet', 'earnings.wallet_hint')));
  if (moved) form.append(field(e, 'into', 'earnings.wallet_into', 'earnings.wallet_hint'));
  else form.append(other(field(e, 'worth', { sold: 'earnings.worth_sold', bought: 'earnings.worth_bought' }[e.kind] || 'earnings.worth', 'earnings.worth_hint')));
  if (['in', 'cost', 'waiting'].includes(e.kind)) form.append(other(field(e, 'read_at', 'earnings.read_at', 'earnings.read_at_hint', 'text', E.WHO_MAX)));
  if (e.kind === 'in' || e.kind === 'sold') form.append(field(e, 'cut', 'earnings.cut', 'earnings.cut_hint'));
  if (e.kind === 'in') form.append(kindField(e), giftField(e));
  form.append(
    field(e, 'proof', 'earnings.proof', 'earnings.proof_hint', 'text', E.WHO_MAX),
    kept,
    field(e, 'why', coins ? 'earnings.why_sold' : `earnings.why_${e.kind}`, 'earnings.why_hint', 'lines', E.LONG_MAX),
    from,
    end,
  );
  drawFiles(e);
  drawEnd();
  const words = lacks(e);
  missing.textContent = words;
  missing.hidden = !words;
  paintFrom(e);
  showOther(e);
}

/** A new entry of `day` on the list, with what is known of it already. */
function fresh(kind, day, known) {
  const e = E.clamped({ id: window.HosSealedList.newId(), kind, day, zone: zoneOn(day, ''), ...known, created_at: now(), updated_at: now() });
  store.items.push(e);
  save();
  return e;
}

/** Start an entry of today and open it. Which coins were sold is theirs to write. */
function add(kind) {
  year = null;
  open(fresh(kind, dateString(today()), { unit: kind === 'sold' ? '' : E.MONEY }).id);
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
    window.HosSignIn.show($('ea-locked'), { words: i18n.t('earnings.signed_out'), picture: 'choice_write', page: 'nav.earnings', open: start });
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
