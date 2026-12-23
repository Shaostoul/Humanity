// server-settings-books.js: Server settings > The server's books (docs/design/money-page.md, 2026-12-22):
// where a server's owner writes down what the server costs, what comes in and what was paid, and publishes
// it as the Money part of the Donate page.
//
// The twin of src/gui/pages/server_settings/books.rs, whose comments hold the why: the same words by key,
// the same forms, the same order. For the OWNER only: the server takes books from nobody else, and an admin
// is told so in one line. Everything typed stays in this browser, sealed (/shared/books-desk.js), until the
// owner looks at the page as others will see it and presses Publish: there is no way to publish without
// that look. The rules of each press are /shared/server-books-edit.js's. No receipt can be attached.
//
// server-settings-app.js imports it once the page has said who asked (start, below). Every word an owner
// typed goes in as text, never as markup.

import { Desk, openRecord } from '/shared/books-desk.js';
import {
  BOOK_NOTE_MAX, COVERS_MAX, ENTRY_NOTE_MAX, LINK_MAX, NAME_MAX, TITLE_MAX, WHO_MAX,
  amountWords, dateString, filled, grouped, holdingsOf, isTrade, paidEntry, parseDate,
} from '/shared/server-books.js';
import { andList, dayWords, draw as drawMoney, entryAmount, entryMark, heldAfterWords, itemAmount, itemWhen, kindKey, kindWords, newView, postWords, today, tradeWords } from '/shared/money-view.js';

const t = (key, vars) => window.i18n.t(key, vars);
const LINES_AT_A_TIME = 20;
const LIST = { book: 'books', item: 'items', entry: 'entries', holding: 'holdings' };

function el(tag, cls, words, ...kids) {
  const n = document.createElement(tag);
  if (cls) n.className = cls;
  if (words) n.textContent = words;
  n.append(...kids.filter(Boolean));
  return n;
}
const small = (words) => el('p', 'srv-small', words);
const row = (...kids) => el('div', 'srv-row', '', ...kids);
/** A row with a thin line under it: on a phone its buttons fall below its words, close to the next row's. */
const ruled = (...kids) => el('div', 'srv-row books-ruled', '', ...kids);

/** The words of `list` (with commas between them) that `text` holds: whole words where a language writes
 * spaces between them, anywhere in the text where it does not (books.rs `watched`). */
export function watched(text, list) {
  const low = String(text).toLowerCase();
  const spaced = (c) => !!c && c < '\u2e80' && /[\p{L}\p{N}]/u.test(c);
  return list.split(',').map((w) => w.trim()).filter((w) => {
    if (!w) return false;
    const want = w.toLowerCase();
    for (let at = low.indexOf(want); at >= 0; at = low.indexOf(want, at + 1)) {
      const before = at > 0 ? low[at - 1] : '';
      const after = low[at + want.length] || '';
      if (!(spaced(before) && spaced(want[0])) && !(spaced(after) && spaced(want[want.length - 1]))) return true;
    }
    return false;
  });
}

/** The names already written down in `book`, for the line being written: never the other books' (what is
 * paid around a coin does not offer its names to the server's costs). books.rs `who_field`. */
export function names(b, book, typed) {
  const all = b.items.filter((i) => i.book === book).map((i) => i.paid_to_or_by)
    .concat(b.entries.filter((e) => e.book === book && !e.promotion && !isTrade(e)).map((e) => e.paid_to_or_by));
  const start = typed.trim().toLowerCase();
  const low = (n) => n.toLowerCase();
  return [...new Set(all)].sort((x, y) => (low(x) < low(y) ? -1 : low(x) > low(y) ? 1 : 0)).filter((n) => low(n).startsWith(start) && n !== typed).slice(0, 8);
}

export class Editor {
  constructor(box, desk, identity, kinds) {
    this.box = box;
    this.desk = desk;
    this.identity = identity;
    /** The kinds of income to choose from (incomeKinds, below). */
    this.kinds = kinds;
    this.picked = '';
    /** The line being written: {kind: 'book'|'item'|'entry'|'trade'|'holding', line, pays}. */
    this.form = null;
    /** Why the last press did nothing, in words. */
    this.problem = '';
    this.preview = false;
    this.view = newView();
    this.forget = false;
    this.lines = 0;
    this.busy = false;
    /** How the last Publish went: {words, tone}. */
    this.said = null;
    /** What to hold the keyboard after the next draw. */
    this.focus = '';
  }

  // ── Presses ──

  button(kind, key, hintKey, onPress, label, id) {
    const n = el('button', 'hos-button ' + kind, label || t(key));
    n.type = 'button';
    n.dataset.booksKey = id || key;
    n.disabled = this.busy;
    window.i18n.hint(n, hintKey);
    n.addEventListener('click', () => { this.focus = n.dataset.booksKey; onPress(); });
    return n;
  }

  open(kind, line, pays) {
    this.form = { kind, line, pays: !!pays };
    this.problem = '';
    this.focus = 'form';
    this.draw();
  }

  /** Make one change to the owner's copy. The form closes when it was made; the reason shows when not. */
  async edit(change) {
    const done = await this.desk.edit(change, today());
    if (done.problem) this.problem = t('books.problem_' + done.problem.code);
    else {
      this.problem = '';
      this.said = null;
      if (change.do === 'save_book' && !change.line.id) this.picked = done.id;
      if (change.do.startsWith('save_')) this.form = null;
    }
    this.draw();
  }

  async publish() {
    this.preview = false;
    this.busy = true;
    this.said = { words: t('books_admin.publishing'), tone: '' };
    this.draw();
    let end;
    try { end = await this.desk.publish(this.identity); } catch (e) { end = { failed: 'refused', why: String((e && e.message) || e) }; }
    this.busy = false;
    if (end.ok) this.said = { words: t('books_admin.published', { address: address() }), tone: 'ok' };
    else if (end.problem) { this.said = null; this.problem = t('books.problem_' + end.problem.code); }
    else this.said = { words: t('books.' + end.failed, { why: end.why }), tone: 'warn' };
    this.draw();
  }

  // ── Drawing ──

  draw() {
    this.live = [];
    const state = this.desk.shown.state;
    const out = [];
    if (state === 'waiting') out.push(small(t('books_admin.asking')));
    // The owner's own page does not write over what it could not read.
    else if (state === 'refused') out.push(small(t('books.page_refused')));
    else {
      out.push(el('div', 'hos-alert warning', '', el('span', '', t('books_admin.warning'))));
      const kept = this.keptWhere();
      if (kept) out.push(el('div', 'hos-alert danger', '', el('span', '', kept)));
      const working = this.desk.working();
      out.push(...(this.preview ? this.drawPreview(working) : this.drawEditor(working)));
    }
    if (this.said) out.push(el('p', 'books-said ' + this.said.tone, this.said.words));
    this.box.replaceChildren(...out);
    this.live.forEach((f) => f());
    if (this.focus) {
      const back = this.focus === 'form' ? this.box.querySelector('.books-form input, .books-form textarea')
        : [...this.box.querySelectorAll('[data-books-key]')].find((n) => n.dataset.booksKey === this.focus);
      if (back) back.focus({ preventScroll: this.focus !== 'form' });
      this.focus = '';
    }
  }

  /** Whether this browser could read and keep the owner's copy, when it could not. */
  keptWhere() {
    const p = this.desk.record.problem;
    if (this.desk.notSaved) return t('books_admin.not_saved', { why: this.desk.notSaved });
    if (p && p.kind === 'kept') return t('books_admin.kept_aside', { path: p.key });
    return p ? t('books_admin.unreadable', { why: p.why }) : '';
  }

  /** The page as others will see it, and Publish under it. */
  drawPreview(working) {
    const part = el('div', 'money-part');
    drawMoney(part, { books: working, at: Date.now(), author: this.identity.dilithiumPublicHex }, today(), this.view);
    return [
      el('h3', '', t('books_admin.preview_title')),
      small(t('books_admin.preview_note', { address: address() })),
      part,
      small(t('books_admin.stays')),
      row(this.button('primary', 'books_admin.publish', 'books_admin.publish_hint', () => this.publish()),
        this.button('secondary', 'books_admin.back_to_edit', 'books_admin.back_to_edit_hint', () => { this.preview = false; this.focus = 'books_admin.preview'; this.draw(); })),
    ];
  }

  drawEditor(b) {
    const published = this.desk.published().books;
    const out = [];
    if (!b.books.length && !this.form) out.push(small(t('books_admin.start')));
    out.push(...this.dueNow(b), ...this.pickBook(b));
    const book = b.books.find((k) => k.id === this.picked);
    if (book) out.push(...this.oneBook(b, published, book));
    else if (this.form) out.push(this.drawForm(b, published));
    if (!this.form && this.problem) out.push(el('p', 'warn', this.problem));
    out.push(el('hr', 'books-line'));
    if (this.desk.unpublished()) {
      out.push(small(t('books_admin.unpublished')));
      const presses = [this.button('primary', 'books_admin.preview', 'books_admin.preview_hint', () => {
        Object.assign(this, { preview: true, form: null, problem: '', view: newView(), focus: 'books_admin.publish' });
        this.draw();
      })];
      if (this.forget) {
        presses.push(this.button('danger', 'books_admin.forget_yes', 'books_admin.forget_yes_hint', async () => {
          await this.desk.discard();
          Object.assign(this, { forget: false, form: null, problem: '', said: null, lines: 0 });
          this.draw();
        }), this.button('secondary', 'common.cancel', 'books_admin.forget_no_hint', () => { this.forget = false; this.focus = 'books_admin.forget'; this.draw(); }));
      } else {
        presses.push(this.button('ghost', 'books_admin.forget', 'books_admin.forget_hint', () => { this.forget = true; this.focus = 'common.cancel'; this.draw(); }));
      }
      out.push(row(...presses));
    } else if (published.books.length) out.push(small(t('books_admin.all_published')));
    return out;
  }

  /** The regular items that have come due, each with its usual amount: Paid, or not this time. */
  dueNow(b) {
    const day = today();
    const due = b.items.filter((i) => !i.ended && parseDate(i.next_due) !== null && parseDate(i.next_due) <= day);
    if (!due.length) return [];
    return [el('h3', '', t('books_admin.due_title')), small(t('books_admin.due_note')), ...due.map((i) => {
      const [when, word, hint] = i.in_or_out === 'out' ? ['books.next_due', 'books_admin.paid', 'books_admin.paid_hint'] : ['books.next_in', 'books_admin.received', 'books_admin.received_hint'];
      return ruled(
        el('span', 'srv-name money-strong', i.paid_to_or_by), el('span', 'srv-name', i.name), el('span', 'money-strong', amountWords(i.amount, i.currency)),
        el('span', 'srv-small', t(when, { day: dayWords(i.next_due) })),
        this.button('primary', word, hint, () => { this.picked = i.book; this.open('entry', paidEntry(i, '', day), true); }, '', word + i.id),
        this.button('secondary', 'books_admin.not_this_time', 'books_admin.not_this_time_hint', () => this.edit({ do: 'pass_over', id: i.id }), '', 'not_this_time' + i.id));
    })];
  }

  /** Every book as a button, and a way to add one. */
  pickBook(b) {
    if (!b.books.some((k) => k.id === this.picked)) this.picked = this.form && this.form.kind === 'book' && !this.form.line.id ? '' : (b.books[0] || { id: '' }).id;
    const picks = b.books.map((k) => {
      const n = this.button('secondary' + (k.id === this.picked ? ' active' : ''), '', 'books_admin.pick_hint', () => {
        Object.assign(this, { picked: k.id, form: null, problem: '', lines: 0 });
        this.draw();
      }, k.title, 'pick' + k.id);
      n.setAttribute('aria-pressed', String(k.id === this.picked));
      return n;
    });
    picks.push(this.button('ghost', 'books_admin.add_book', 'books_admin.add_book_hint', () => {
      // The first book is nearly always what running the server costs.
      const first = !b.books.length;
      this.picked = '';
      this.open('book', filled('books', { id: '', title: first ? t('books_admin.first_title') : '', counts_for_server: first }));
    }));
    return [b.books.length ? el('h3', '', t('books_admin.books_title')) : null, row(...picks)].filter(Boolean);
  }

  /** The lines of the picked book, and the buttons that write new ones. */
  oneBook(b, published, book) {
    const day = today();
    const out = [small(t(book.counts_for_server ? 'books_admin.counts' : 'books_admin.does_not_count'))];
    if (book.coin) out.push(small(t('books_admin.coin_rules')));
    if (book.note) out.push(el('p', 'srv-small books-note', book.note));
    const of = (list) => b[list].filter((l) => l.book === book.id);
    const acts = [this.button('ghost', 'books_admin.change_book', 'books_admin.change_book_hint', () => this.open('book', { ...book, note_in: { ...book.note_in } }))];
    if (b.books.length > 1) {
      acts.push(this.button('ghost', 'books_admin.move_up', 'books_admin.move_up_hint', () => this.edit({ do: 'move_book', id: book.id, up: true })),
        this.button('ghost', 'books_admin.move_down', 'books_admin.move_down_hint', () => this.edit({ do: 'move_book', id: book.id, up: false })));
    }
    if (!['items', 'entries', 'holdings'].some((list) => of(list).length)) {
      acts.push(this.button('ghost', 'books_admin.remove', 'books_admin.remove_book_hint', () => this.edit({ do: 'take_out', list: 'book', id: book.id })));
    }
    out.push(row(...acts), this.addLines(book, day));
    if (this.form) out.push(this.drawForm(b, published));

    const items = of('items');
    if (items.length) {
      out.push(el('h3', '', t('books_admin.regular_title')));
      for (const i of items) {
        out.push(this.written(published, 'item', i, 'ended', ['item', i], [
          el('span', 'srv-name', `${i.paid_to_or_by}: ${i.name}. ${sideWords(i)}`), el('span', 'money-strong', itemAmount(i)), el('span', 'srv-small', itemWhen(i, day))]));
      }
    }
    const entries = b.entries.map((e, n) => [e, n]).filter(([e]) => e.book === book.id).sort((x, y) => (x[0].date < y[0].date ? 1 : x[0].date > y[0].date ? -1 : y[1] - x[1])).map(([e]) => e);
    if (entries.length) {
      out.push(el('h3', '', t('books_admin.history_title')));
      const shown = LINES_AT_A_TIME + this.lines;
      for (const e of entries.slice(0, shown)) out.push(this.entryLine(published, book, e));
      if (entries.length > shown) {
        out.push(this.button('secondary', 'books.more', 'books.more_hint', () => { this.lines += LINES_AT_A_TIME; this.draw(); }, t('books.more', { count: entries.length - shown })));
      }
    }
    const held = holdingsOf(b, book.id).map((n) => b.holdings[n]);
    if (held.length) {
      out.push(el('h3', '', t('books.held')));
      for (const h of held) {
        out.push(this.written(published, 'holding', h, 'corrected', ['holding', h], [
          el('span', 'srv-name', t('books.held_line', { amount: grouped(h.amount), what: h.what, day: dayWords(h.as_of) }))]));
      }
    }
    return out;
  }

  /** The buttons that write a new line in `book`. */
  addLines(book, day) {
    const presses = [];
    const add = (what, kind, line) => presses.push(this.button('secondary', 'books_admin.' + what, 'books_admin.' + what + '_hint', () => this.open(kind, line)));
    const item = (way) => filled('items', { id: '', book: book.id, in_or_out: way, currency: 'USD', every: 'month' });
    // What is paid around a coin is nearly always paid in another one, so no unit is filled in.
    const entry = (way, more) => filled('entries', { id: '', book: book.id, date: dateString(day), in_or_out: way, currency: book.coin ? '' : 'USD', ...more });
    if (!book.coin) {
      add('add_cost', 'item', item('out'));
      add('add_income', 'item', item('in'));
    }
    add('add_paid', 'entry', entry('out'));
    add('add_received', 'entry', entry('in'));
    if (book.coin) {
      add('add_promotion', 'entry', entry('out', { promotion: true }));
      add('add_bought', 'trade', entry('out'));
      add('add_sold', 'trade', entry('in'));
    }
    add('add_held', 'holding', filled('holdings', { id: '', book: book.id, what: book.coin, as_of: dateString(day) }));
    return row(...presses);
  }

  entryLine(published, book, e) {
    let words = `${e.paid_to_or_by}: ${e.name}. ${sideWords(e)}`;
    let amount = entryAmount(e);
    if (isTrade(e)) {
      words = t(tradeWord(e.in_or_out));
      amount = `${tradeWords(e, book.coin)}. ${heldAfterWords(e, book.coin)}`;
    } else if (e.promotion) {
      words = `${e.paid_to_or_by}: ${e.name}. ${t('books_admin.form_promotion')}`;
      amount = `${entryAmount(e)}. ${postWords(e)}`;
    }
    const mark = entryMark(e);
    return this.written(published, 'entry', e, 'corrected', [isTrade(e) ? 'trade' : 'entry', e], [
      el('span', 'srv-small', dayWords(e.date)), el('span', 'srv-name', words), el('span', 'money-strong', amount), mark ? el('span', 'srv-small', mark) : null]);
  }

  /** One written line, and what can still be done with it: change it, take it out, or take back a mark. */
  written(published, list, line, markField, [kind, change], words) {
    const seen = published[LIST[list]].find((p) => p.id === line.id);
    const out = ruled(...words);
    if (!seen) out.appendChild(el('span', 'srv-small warn', t('books_admin.not_published')));
    if (line[markField]) {
      if (!(seen && seen[markField])) out.appendChild(this.button('ghost', 'books_admin.put_back', 'books_admin.put_back_hint', () => this.edit({ do: 'put_back', list, id: line.id }), '', 'put_back' + line.id));
      return out;
    }
    out.appendChild(this.button('ghost', 'books_admin.change', seen ? 'books_admin.change_published_hint' : 'books_admin.change_hint', () => this.open(kind, { ...change }), '', 'change' + line.id));
    const word = !seen ? 'books_admin.remove' : list === 'item' ? 'books_admin.end_it' : 'books_admin.take_back';
    out.appendChild(this.button('ghost', word, word + '_hint', () => this.edit({ do: 'take_out', list, id: line.id }), '', 'take_out' + line.id));
    return out;
  }

  // ── The form ──

  /** Words over a box, each the whole width, so a phone never squeezes either. `show`: only while it says so. */
  field(line, name, label, max, example, hint, show) {
    const box = el('input', 'hos-text');
    box.type = 'text';
    box.value = line[name];
    box.maxLength = max;
    box.placeholder = t(example);
    box.autocomplete = 'off';
    return this.boxed(box, t(label), hint, (v) => { line[name] = v; }, show);
  }
  boxed(box, label, hint, keep, show) {
    window.i18n.hint(box, hint);
    box.addEventListener('input', () => { keep(box.value); this.live.forEach((f) => f()); });
    // Enter in a box writes the line down, as in any form.
    const n = el('label', 'books-field', '', el('span', 'srv-small', label), box);
    if (show) this.live.push(() => { n.hidden = !show(); });
    return n;
  }
  note(label, value, hint, keep) {
    const box = el('textarea', 'hos-text');
    box.rows = 3;
    box.maxLength = BOOK_NOTE_MAX;
    box.value = value;
    return this.boxed(box, label, hint, keep);
  }
  /** A line that shows only while `words()` gives some. */
  liveLine(cls, words) {
    const n = el('p', cls);
    this.live.push(() => { const w = words(); n.textContent = w; n.hidden = !w; });
    return n;
  }
  tick(line, name, label, hint) {
    const box = el('input', 'hos-check');
    box.type = 'checkbox';
    box.checked = line[name];
    window.i18n.hint(box, hint);
    box.addEventListener('change', () => { line[name] = box.checked; this.live.forEach((f) => f()); });
    return el('label', 'hos-check-row books-tick', '', box, el('span', '', t(label)));
  }

  /** The amount, its currency, and what it is in US dollars when it is in another. */
  money(line, usd, usdLabel) {
    return [
      this.field(line, 'amount', 'books_admin.amount', 24, 'books_admin.amount_example', 'books_admin.amount_hint'),
      this.field(line, 'currency', 'books_admin.currency', 10, 'books_admin.currency_example', 'books_admin.currency_hint'),
      this.field(line, usd, usdLabel, 24, 'books_admin.amount_example', 'books_admin.usd_hint', () => !['USD', ''].includes(line.currency.trim().toUpperCase())),
    ];
  }

  /** Who is paid, or how the money comes in, with the names already written down one press away. */
  who(b, line) {
    const label = line.in_or_out === 'out' ? 'books_admin.who_out' : 'books_admin.who_in';
    const box = this.field(line, 'paid_to_or_by', label, WHO_MAX, 'books_admin.who_example', 'books_admin.who_hint');
    const picks = row();
    this.live.push(() => picks.replaceChildren(...names(b, line.book, line.paid_to_or_by).map((n) => this.button('ghost', '', 'books_admin.who_pick_hint', () => {
      line.paid_to_or_by = n;
      box.querySelector('input').value = n;
      this.live.forEach((f) => f());
      box.querySelector('input').focus();
    }, n, 'who' + n))));
    return [box, picks];
  }

  /** What kind of income a line is: a button for each kind, whose hint is the sentence that says what it
   * means, and that sentence again under them for the one chosen. Nothing is chosen beforehand, and a kind
   * this site's list lacks is shown as chosen, so changing the line's amount does not lose it. Nothing for a
   * line that is not income. */
  kind(line) {
    if (line.in_or_out !== 'in') return [];
    const picks = [...new Set([...this.kinds, line.kind])].filter(Boolean).map((k) => {
      const n = this.button('secondary' + (line.kind === k ? ' active' : ''), '', kindKey(k) + '_what', () => { line.kind = k; this.draw(); }, kindWords(k)[0], 'kind' + k);
      n.setAttribute('aria-pressed', String(line.kind === k));
      return n;
    });
    const group = row(...picks);
    group.setAttribute('role', 'group');
    group.setAttribute('aria-label', t('books_admin.kind'));
    return [small(t('books_admin.kind')), group, line.kind ? small(kindWords(line.kind)[1]) : null].filter(Boolean);
  }

  /** Says which words about a coin a reader may take for a promise, while they are being written. It is
   * said, never enforced: the words are the owner's. */
  watch(texts) {
    return this.liveLine('warn', () => {
      const found = [...new Set(texts().flatMap((text) => watched(text, t('books_admin.watch_words'))))];
      if (!found.length) return '';
      return t('books_admin.watch_found', { words: andList(found) });
    });
  }

  /** The note again in each language it is written in, and a button for each of the site's it is not. */
  noteLanguages(k) {
    const languages = window.i18n.languages();
    const nameOf = (code) => (languages.find((l) => l.code === code) || { name: code }).name;
    const out = Object.keys(k.note_in).map((code) => this.note(t('books_admin.note_in', { language: nameOf(code) }), k.note_in[code], 'books_admin.note_in_hint', (v) => { k.note_in[code] = v; }));
    const left = languages.filter((l) => !Object.hasOwn(k.note_in, l.code));
    out.push(small(t('books_admin.note_languages')), row(...left.map((l) => this.button('ghost', '', 'books_admin.note_add_hint', () => { k.note_in[l.code] = ''; this.draw(); }, l.name, 'note' + l.code))));
    return out;
  }

  bookFields(k) {
    // The server's own book is never a coin's, so there is nothing to ask.
    const coinAsked = () => !k.counts_for_server || !!k.coin;
    const isCoin = () => !!k.coin.trim();
    return [
      this.field(k, 'title', 'books_admin.book_title', TITLE_MAX, 'books_admin.first_title', 'books_admin.book_title_hint'),
      this.note(t('books_admin.book_note'), k.note, 'books_admin.book_note_hint', (v) => { k.note = v; }),
      ...this.noteLanguages(k),
      this.tick(k, 'counts_for_server', 'books_admin.counts_label', 'books_admin.counts_hint'),
      this.field(k, 'coin', 'books_admin.coin', 10, 'books_admin.coin_example', 'books_admin.coin_hint', coinAsked),
      this.liveLine('srv-small', () => (isCoin() ? t('books_admin.coin_rules') : '')),
      this.liveLine('srv-small', () => (isCoin() ? t('books_admin.coin_words') : '')),
      this.watch(() => (isCoin() ? [k.title, k.note, k.covers, ...Object.values(k.note_in)] : [])),
      this.field(k, 'covers', 'books_admin.covers', COVERS_MAX, 'books_admin.covers_example', 'books_admin.covers_hint', isCoin),
      this.field(k, 'complete_since', 'books_admin.complete_since', 10, 'books_admin.day_example', 'books_admin.complete_since_hint', isCoin),
    ];
  }

  itemFields(b, i) {
    const every = ['month', 'year'].map((e) => {
      const n = this.button('secondary' + (i.every === e ? ' active' : ''), 'books_admin.every_' + e, 'books_admin.every_' + e + '_hint', () => { i.every = e; this.draw(); });
      n.setAttribute('aria-pressed', String(i.every === e));
      return n;
    });
    return [
      ...this.who(b, i),
      this.field(i, 'name', 'books_admin.what_for', NAME_MAX, 'books_admin.what_for_example', 'books_admin.what_for_hint'),
      ...this.kind(i),
      ...this.money(i, 'usd_about', 'books_admin.usd_about'),
      row(...every),
      this.field(i, 'next_due', 'books_admin.next_day', 10, 'books_admin.day_example', 'books_admin.next_day_hint'),
      this.field(i, 'link', 'books_admin.link', LINK_MAX, 'books_admin.link_example', 'books_admin.link_hint'),
    ];
  }

  entryFields(b, e, trade) {
    const coin = b.books.some((k) => k.id === e.book && k.coin);
    const out = [this.field(e, 'date', 'books_admin.day', 10, 'books_admin.day_example', 'books_admin.day_hint')];
    if (trade) {
      out.push(this.field(e, 'coin_amount', 'books_admin.coin_amount', 28, 'books_admin.held_amount_example', 'books_admin.coin_amount_hint'),
        ...this.money(e, 'usd_then', 'books_admin.usd_maybe'),
        this.field(e, 'held_after', 'books_admin.held_after', 28, 'books_admin.held_amount_example', 'books_admin.held_after_hint'));
    } else if (e.promotion) {
      out.push(this.field(e, 'paid_to_or_by', 'books_admin.promoted_in', WHO_MAX, 'books_admin.promoted_in_example', 'books_admin.promoted_in_hint'),
        // Said beside the box, not only when pointed at: once published, a name stays.
        small(t('books_admin.promoted_in_hint')),
        this.field(e, 'name', 'books_admin.promotion_what', NAME_MAX, 'books_admin.promotion_what_example', 'books_admin.promotion_what_hint'),
        ...this.money(e, 'usd_then', 'books_admin.usd_maybe'),
        this.field(e, 'link', 'books_admin.post_link', LINK_MAX, 'books_admin.link_example', 'books_admin.post_link_hint'),
        this.tick(e, 'post_says_paid', 'books_admin.post_says', 'books_admin.post_says_hint'),
        small(t('books_admin.post_must_say')));
    } else {
      out.push(...this.who(b, e),
        this.field(e, 'name', 'books_admin.what_for', NAME_MAX, 'books_admin.what_for_example', 'books_admin.what_for_hint'),
        ...this.kind(e),
        ...this.money(e, 'usd_then', coin ? 'books_admin.usd_maybe' : 'books_admin.usd_then'));
    }
    out.push(this.field(e, 'note', 'books_admin.entry_note', ENTRY_NOTE_MAX, 'books_admin.entry_note_example', 'books_admin.entry_note_hint'));
    if (coin) out.push(this.watch(() => [e.name, e.note]));
    return out;
  }

  holdingFields(h) {
    return [
      this.field(h, 'what', 'books_admin.held_what', NAME_MAX, 'books_admin.held_what_example', 'books_admin.held_what_hint'),
      this.field(h, 'amount', 'books_admin.held_amount', 28, 'books_admin.held_amount_example', 'books_admin.held_amount_hint'),
      this.field(h, 'as_of', 'books_admin.day', 10, 'books_admin.day_example', 'books_admin.held_day_hint'),
    ];
  }

  /** The line being written, and Save. It stays open, with the reason, when the line is not right. */
  drawForm(b, published) {
    const { kind, line, pays } = this.form;
    const list = kind === 'trade' ? 'entry' : kind;
    const seen = list !== 'book' && published[LIST[list]].some((p) => p.id === line.id);
    const title = {
      book: () => (line.id ? 'books_admin.form_book' : 'books_admin.form_new_book'),
      item: () => (line.in_or_out === 'out' ? 'books_admin.form_cost' : 'books_admin.form_income'),
      entry: () => (line.promotion ? 'books_admin.form_promotion' : line.in_or_out === 'out' ? 'books_admin.form_paid' : 'books_admin.form_received'),
      trade: () => tradeWord(line.in_or_out),
      holding: () => 'books_admin.form_held',
    }[kind]();
    const fields = {
      book: () => this.bookFields(line),
      item: () => this.itemFields(b, line),
      entry: () => this.entryFields(b, line, false),
      trade: () => this.entryFields(b, line, true),
      holding: () => this.holdingFields(line),
    }[kind]();
    const form = el('form', 'hos-card books-form', '', el('h3', '', t(title)));
    form.noValidate = true;
    form.addEventListener('submit', (e) => { e.preventDefault(); this.focus = this.problem ? 'form' : ''; this.edit({ do: 'save_' + list, line, pays }); });
    // What Save does to a line people have already seen, said before it is pressed.
    if (seen) form.append(small(t(kind === 'item' ? 'books_admin.seen_item' : 'books_admin.seen_line')));
    form.append(...fields);
    if (this.problem) {
      const why = el('p', 'warn', this.problem);
      why.setAttribute('role', 'alert');
      form.append(why);
    }
    const save = el('button', 'hos-button primary', t(line.id ? 'books_admin.save' : 'books_admin.add'));
    save.type = 'submit';
    save.disabled = this.busy;
    save.dataset.booksKey = 'save';
    window.i18n.hint(save, 'books_admin.save_hint');
    form.append(row(save, this.button('secondary', 'common.cancel', 'books_admin.cancel_hint', () => { this.form = null; this.problem = ''; this.draw(); }, '', 'form_cancel')));
    return form;
  }
}

/** "Money out", or "Money in. Tips": the kind of income it is said after it. */
const sideWords = (l) => (l.in_or_out === 'out' ? t('books_admin.out') : `${t('books_admin.in')}. ${kindWords(l.kind)[0]}`);
/** The trade form's own title. */
const tradeWord = (way) => (way === 'out' ? 'books_admin.form_bought' : 'books_admin.form_sold');
/** The kinds of income an owner chooses from (data/donate/income_kinds.json, the desktop app's too): another
 * kind is another id there and its two lines of words, and no code. */
async function incomeKinds() {
  try { return (await (await fetch('/data/donate/income_kinds.json', { cache: 'no-cache' })).json()).kinds; } catch { return []; }
}
/** The page's address on this server, for people to share. */
const address = () => location.origin + '/money';

/** Draw the panel in `box` for a person whose role on this server is `role`. */
export async function start(box, role) {
  const say = (key) => box.replaceChildren(small(t(key)));
  if (role !== 'owner') return say('books_admin.owner_only');
  say('books_admin.asking');
  const identity = await window.getPqIdentity();
  const key = identity && await window.getPqBooksKey();
  if (!key) return say('books.unlock_first');
  let record;
  try { record = await openRecord(identity.dilithiumPublicHex, key, indexedDB); } catch (e) {
    // No store in this browser (a private window): the editor works, and says it cannot keep anything.
    const why = String((e && e.message) || e);
    record = { problem: { kind: 'unreadable', why }, read: async () => null, write: async () => { throw new Error(why); } };
  }
  const editor = new Editor(box, new Desk(record), identity, await incomeKinds());
  await editor.desk.refresh();
  editor.draw();
  // No answer yet: ask again until there is one.
  const again = setInterval(async () => {
    if (editor.desk.shown.state !== 'waiting') { clearInterval(again); return; }
    await editor.desk.refresh();
    editor.draw();
  }, 30000);
  return editor;
}
