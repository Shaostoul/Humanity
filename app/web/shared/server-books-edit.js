// server-books-edit.js: what an owner's editor does to their copy of the server's books, one press at a
// time (docs/design/money-page.md, 2026-12-22). The twin of
// crates/humanity-protocol/src/server_books_edit.rs, whose comments hold the why; the two are walked
// through the same edits by scripts/tests/fixtures/server-books-edit-v1.json
// (scripts/tests/server-books-web.test.js here): change them together.
//
// THE ONE RULE BEHIND ALL OF IT. A line nobody has seen yet is changed and removed freely. A published
// line stays as it was: a change marks it with today's date and writes a new line beside it, taking it
// out marks it. Only when a regular item is next due, and its link, change where they stand.

import { PAYLOAD_MAX, dateString, dueAfterPaid, encode, holdsLines, parseDate, problem, problemOf, whole, written } from './server-books.js';

const LIST = { book: 'books', item: 'items', entry: 'entries', holding: 'holdings' };
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

/** Why an edit cannot be: the problem's code, list and line (server-books.js `problemOf`). */
export class Refused extends Error {
  constructor(problem) {
    super(problem.code);
    this.problem = problem;
  }
}

/** An amount as people type it: "$1,234.50 " is 1234.50. */
const plainAmount = (text) => String(text).replace(/[$,\s\u0085]/g, '');
const trim = (line, ...fields) => { for (const f of fields) line[f] = String(line[f]).trim(); };

const capitals = (text) => text.replace(/[a-z]/g, (c) => c.toUpperCase());

function money(line, usd) {
  line.amount = plainAmount(line.amount);
  line.currency = capitals(String(line.currency).trim()); // Left empty it is refused, never taken for dollars.
  line[usd] = line.currency === 'USD' ? '' : plainAmount(line[usd]);
}

/**
 * The books after `edit`, or a thrown Refused. `draft` and `published` are whole books (every field
 * there), `edit` is { do, line | list, id, up, pays }, `newId` the id a new line takes, `today` a day
 * number.
 */
export function apply(draft, published, edit, newId, today) {
  const b = JSON.parse(JSON.stringify(draft));
  const day = dateString(today);
  const seen = (list, id) => published[list].some((l) => l.id === id);
  const find = (list, id, code, kind) => {
    const line = b[list].find((l) => l.id === id);
    if (!line) throw new Refused(problemOf(code, kind, id));
    return line;
  };
  const line = edit.line ? whole({ [LINE_LIST[edit.do]]: [edit.line] })[LINE_LIST[edit.do]][0] : null;
  switch (edit.do) {
    case 'save_book': {
      trim(line, 'title', 'note', 'coin', 'covers', 'complete_since');
      line.coin = capitals(line.coin);
      line.note_in = Object.fromEntries(Object.entries(line.note_in).map(([code, note]) => [code, note.trim()]).filter(([, note]) => note));
      if (!line.id) {
        b.books.push({ ...line, id: newId });
        break;
      }
      const was = find('books', line.id, 'no_book', 'book');
      if (published.books.some((k) => k.id === line.id && k.coin !== line.coin) && holdsLines(published, line.id)) throw new Refused(problemOf('changed', 'book', line.id));
      Object.assign(was, line);
      break;
    }
    case 'move_book': {
      find('books', edit.id, 'no_book', 'book');
      const at = b.books.findIndex((k) => k.id === edit.id);
      const to = edit.up ? at - 1 : at + 1;
      if (to >= 0 && to < b.books.length) [b.books[at], b.books[to]] = [b.books[to], b.books[at]];
      break;
    }
    case 'save_item': {
      money(line, 'usd_about');
      trim(line, 'name', 'paid_to_or_by', 'next_due', 'link');
      if (!line.id) {
        b.items.push({ ...line, id: newId });
        break;
      }
      const was = find('items', line.id, 'no_item', 'item');
      if (!seen('items', line.id) || same({ ...was, next_due: line.next_due, link: line.link }, line)) Object.assign(was, line);
      else {
        Object.assign(was, { ended: day, replaced_by: newId });
        b.items.push({ ...line, id: newId, ended: '', replaced_by: '' });
      }
      break;
    }
    case 'save_entry': {
      money(line, 'usd_then');
      trim(line, 'name', 'paid_to_or_by', 'date', 'note', 'link');
      line.coin_amount = plainAmount(line.coin_amount);
      line.held_after = plainAmount(line.held_after);
      if (edit.pays) {
        const item = b.items.find((i) => i.id === line.regular_item);
        if (!item) throw new Refused(problemOf('no_item', 'entry', line.id));
        item.next_due = dueAfterPaid(item);
      }
      if (!line.id) {
        b.entries.push({ ...line, id: newId });
        break;
      }
      const was = find('entries', line.id, 'missing', 'entry');
      if (!seen('entries', line.id) || same(was, line)) Object.assign(was, line);
      else {
        Object.assign(was, { corrected: day, replaced_by: newId });
        b.entries.push({ ...line, id: newId, corrected: '', replaced_by: '' });
      }
      break;
    }
    case 'save_holding': {
      line.amount = plainAmount(line.amount);
      trim(line, 'what', 'as_of');
      if (!line.id) {
        b.holdings.push({ ...line, id: newId });
        break;
      }
      const was = find('holdings', line.id, 'missing', 'holding');
      if (!seen('holdings', line.id) || same(was, line)) Object.assign(was, line);
      else {
        was.corrected = day;
        b.holdings.push({ ...line, id: newId, corrected: '' });
      }
      break;
    }
    case 'take_out': takeOut(b, seen, edit.list, edit.id, day); break;
    case 'put_back': {
      const mark = edit.list === 'item' ? 'ended' : 'corrected';
      const list = LIST[edit.list];
      if (edit.list === 'book' || !list) break;
      const l = b[list].find((x) => x.id === edit.id);
      if (l && !published[list].some((p) => p.id === edit.id && p[mark])) {
        l[mark] = '';
        if ('replaced_by' in l) l.replaced_by = '';
      }
      break;
    }
    case 'pass_over': {
      const item = find('items', edit.id, 'no_item', 'item');
      if (parseDate(item.next_due) !== null) item.next_due = dueAfterPaid(item);
      break;
    }
    default: throw new Error('no such edit: ' + edit.do);
  }
  const bad = problem(b, today);
  if (bad) throw new Refused(bad);
  if (encode(b).length > PAYLOAD_MAX) throw new Refused(problemOf('too_big', 'books', ''));
  return b;
}

const LINE_LIST = { save_book: 'books', save_item: 'items', save_entry: 'entries', save_holding: 'holdings' };

function takeOut(b, seen, kind, id, day) {
  if (kind === 'book') {
    if (holdsLines(b, id)) throw new Refused(problemOf('not_empty', 'book', id));
    b.books = b.books.filter((k) => k.id !== id);
    return;
  }
  const list = LIST[kind];
  const mark = kind === 'item' ? 'ended' : 'corrected';
  if (seen(list, id)) {
    const l = b[list].find((x) => x.id === id && !x[mark]);
    if (l) l[mark] = day;
    return;
  }
  b[list] = b[list].filter((l) => l.id !== id);
  // A line that was to take a published one's place is gone, so the published one stands again.
  for (const l of b[list]) if (l.replaced_by === id) Object.assign(l, { [mark]: '', replaced_by: '' });
  if (kind === 'item') for (const e of b.entries) if (e.regular_item === id) e.regular_item = '';
}

/** Is there anything in `b` that `published` does not already say? */
export const differs = (b, published) => !same(written(b), written(published));
