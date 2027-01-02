// donate-parts.js: a wish of the Donate page that opens into its parts (2027-01-01, docs/design/funding.md): what it
// would change for HumanityOS, each part with why it is that one, its price on the day it was read and one cheaper
// choice, the cases to pick from, and why it all fits together. The twin of src/gui/pages/wish_parts.rs: the same
// words by key, in the same order, from the same file (/data/donate/parts/<id>.json, read by donate-giving.js).
//
// No sum is typed: the page adds the prices. A wish, never a request for parts, and no link pays us. Everything goes
// in as text; a link is opened only when it is https.

import { cents, dollars, isLink } from '/shared/server-books.js';
import { dayWords } from '/shared/money-view.js';

const t = (key, vars) => window.i18n.t(key, vars);

function el(tag, cls, words) {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (words !== undefined && words !== null) e.textContent = words;
  return e;
}

function picture(name, cls) {
  const img = el('img', cls);
  img.src = '/data/gui/pictures/' + name + '.svg';
  img.alt = ''; // the words beside it say what it is
  return img;
}

/** A button that opens `url`, when it is a safe one. */
function link(box, url, words, hint) {
  if (!isLink(url)) return;
  const a = el('a', 'hos-button secondary', words);
  a.href = url;
  a.target = '_blank';
  a.rel = 'noopener';
  window.i18n.hint(a, hint);
  box.append(a);
}

/** One price, for all of them, in cents; null when none was read. */
const all = (p) => (cents(p.usd) ? cents(p.usd) * (p.count || 1) : null);

/** Which of a part's choices a sum takes: as wished, the first of two cheaper ones where there are two, the cheapest. */
const TAKE = { top: (p) => p, middle: (p) => (p.less.length > 1 ? p.less[0] : p), least: (p) => p.less[p.less.length - 1] || p };

/** What the parts come to in cents, a sum for each line of the list's `sums`. The first stands in big letters and on the
 *  wish's card. Cases are apart: one is picked. */
export const sums = (list) => list.sums.map((s) => list.parts.reduce((sum, p) => sum + (all(TAKE[s.take](p)) || 0), 0));

/** The price as the button to the page it was read on, or that there is none yet; beside it the `maker`'s page. */
function price(box, p, maker) {
  const c = all(p);
  const row = el('div', 'wish-links');
  const many = (p.count || 1) > 1;
  if (c) link(row, p.shop_link, t(many ? 'wish_parts.price_many' : 'wish_parts.price', { amount: dollars(c), count: p.count, shop: p.shop }), 'wish_parts.shop_hint');
  else box.append(el('p', 'donate-small', t('donate_goal.price_unknown')));
  if (maker) link(row, maker, t('wish_parts.maker'), 'wish_parts.maker_hint');
  box.append(row);
  if (p.sold_out) box.append(el('p', 'donate-small', t('wish_parts.sold_out')));
}

/** `list`, one wish's parts, into `section`. `said` gives a text in the person's language; `close` shuts it. */
export function drawParts(section, name, list, said, close) {
  const title = el('h2', '', name);
  title.tabIndex = -1;
  const top = el('div', 'wish-top');
  const side = el('div', 'wish-side');
  side.append(el('h3', '', t('wish_parts.changes')));
  for (const c of list.changes) {
    const row = el('div', 'wish-change');
    const words = el('div');
    row.insertAdjacentHTML('afterbegin', hosIcon(c.icon, 28));
    words.append(el('strong', '', said(c.name)), el('p', 'wish-line', said(c.line)));
    link(words, c.link, t('donate_goal.source'), 'donate_goal.source_hint');
    row.append(words);
    side.append(row);
  }
  const chat = el('a', 'hos-button primary', t('wish_parts.ask_button'));
  chat.href = '/chat';
  window.i18n.hint(chat, 'wish_parts.ask_hint');
  side.append(
    ...sums(list).map((sum, i) => el(i ? 'p' : 'div', i ? '' : 'giving-price', t('wish_parts.sum', { amount: dollars(sum), line: said(list.sums[i].line) }))),
    el('p', 'donate-small', t('wish_parts.sums_line')), el('p', 'donate-small', t('wish_parts.read', { day: dayWords(list.read) })),
    el('h3', '', t('wish_parts.ask')), el('p', 'donate-about', t('wish_parts.ask_line')), chat,
  );
  top.append(picture(list.picture, 'wish-whole'), side);

  const parts = el('div', 'wish-cards');
  for (const p of list.parts) {
    const card = el('div', 'hos-card giving-wish');
    card.append(picture(p.picture, 'wish-picture'), el('p', 'donate-small', t('wish_parts.real_part', { part: said(p.part) })), el('h3', 'giving-wish-name', said(p.name)), el('p', 'donate-about', said(p.why)));
    price(card, p, p.link);
    p.less.forEach((less, n) => {
      const cheaper = el('div', 'wish-less');
      cheaper.append(el('span', 'status-badge tone-neutral', t(n + 1 < p.less.length ? 'wish_parts.middle' : 'wish_parts.less')), el('p', 'donate-about', said(less.name)), el('p', 'donate-small', said(less.loses)));
      price(cheaper, less);
      card.append(cheaper);
    });
    parts.append(card);
  }
  section.replaceChildren(title, top, el('h3', 'wish-part', t('wish_parts.parts')), el('p', 'donate-note', t('wish_parts.real')), parts);

  if (list.cases && list.cases.length) {
    const cases = el('div', 'wish-cards wish-cases');
    for (const c of list.cases) {
      const card = el('div', 'hos-card giving-wish');
      const [deep, wide, high] = c.of.mm.map((mm) => Math.round(mm / 10));
      card.append(picture(c.of.picture.file, 'wish-picture'), el('p', 'donate-small', t('wish_parts.real_case')), el('h4', 'giving-wish-name', c.of.name), el('p', 'donate-about', said(c.line)), el('p', 'donate-small', t('wish_parts.case_size', { wide, high, deep })));
      price(card, c, c.of.link);
      cases.append(card);
    }
    section.append(el('h3', 'wish-part', t('wish_parts.cases')), el('p', 'donate-note', t('wish_parts.cases_line')), cases);
  }
  if (list.checks && list.checks.length) {
    const checks = el('div', 'wish-cards');
    for (const c of list.checks) {
      const card = el('div', 'hos-card giving-wish wish-check');
      const head = el('h4', 'giving-wish-name', said(c.name));
      head.insertAdjacentHTML('afterbegin', hosIcon('check', 20));
      card.append(head, el('p', 'donate-about', said(c.line)));
      link(card, c.link, t('donate_goal.source'), 'donate_goal.source_hint');
      checks.append(card);
    }
    section.append(el('h3', 'wish-part', t('wish_parts.fits')), checks);
    if (list.open) section.append(el('p', 'donate-note', said(list.open)));
  }
  const shut = el('button', 'hos-button secondary', t('wish_parts.close'));
  shut.type = 'button';
  window.i18n.hint(shut, 'wish_parts.close_hint');
  shut.addEventListener('click', close);
  section.append(shut);
  section.hidden = false;
  return title;
}
