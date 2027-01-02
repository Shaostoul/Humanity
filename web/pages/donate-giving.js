// donate-giving.js: what giving goes to, on the Donate page (2027-01-01, docs/design/funding.md): what
// HumanityOS costs a month in steps, the wishlist, and what a server costs in each part of the world. The
// twin of src/gui/pages/giving.rs: the same words by key, in the same order, from the same files:
//   /data/donate/steps.json, /data/donate/wishlist.json, /data/donate/servers.json, and the parts of a wish that
//   opens, /data/donate/parts/<its parts>.json (donate-parts.js)
// and the connected server's own lists, where its owner changed them (/api/giving: null is the shipped one).
// The owner changes them in the app (Server settings, Goal and wishlist) or here under Every admin action.
//
// Everything an owner typed goes in as text, never as markup; a link is opened only when it is https.
// What comes in is said only where the server's books say it (/shared/books-desk.js): no empty bar.

import { about, amounts, months } from '/shared/giving.js';
import { cents, dateString, dollars, grouped, isLink, ordinaryMonth, parseDate } from '/shared/server-books.js';
import { dayWords, monthWords } from '/shared/money-view.js';
import { drawParts, sums } from '/pages/donate-parts.js';
import { product } from '/pages/real-products.js';

const t = (key, vars) => window.i18n.t(key, vars);

/** The people of "For N people it takes N servers". */
const MANY = 10000;

/** Whole dollars, as people read them: "$5,010". */
const whole = (amount) => '$' + grouped(String(amount));

/** A day something changes: "April 2027" for the first of a month, else the day. */
function whenWords(day) {
  const date = dateString(day);
  return date.endsWith('-01') ? monthWords(date.slice(0, 7)) : dayWords(date);
}

/** The card's big line, and what it will be when that is known to change (else null). */
export function amountWords(a) {
  const now = t('donate_goal.about_month', { amount: whole(about(a.total)) });
  const later = a.next && about(a.next[1]) !== about(a.total)
    ? t('donate_goal.about_from', { amount: whole(about(a.next[1])), when: whenWords(a.next[0]) })
    : null;
  return [now, later];
}

/** Which months a step's figures are from, or null. */
export function figuresWords(lines) {
  const both = months(lines);
  if (!both) return null;
  const [first, last] = both;
  return first === last
    ? t('donate_goal.figures_one', { month: monthWords(first) })
    : t('donate_goal.figures_range', { first: monthWords(first), last: monthWords(last) });
}

/** What one line costs each time, and under it the month that is from and what it changes to. The month is not
 *  said again on each line when they are all from the one the step names (`oneMonth`). */
export function lineWords(l, oneMonth, today) {
  const from = parseDate(l.later_from);
  const later = from !== null && today >= from;
  const amount = (text) => dollars(cents(text) || 0);
  const now = t(l.every === 'year' ? 'donate_goal.a_year' : 'donate_goal.a_month', { amount: amount(later ? l.later_usd : l.usd) });
  const under = oneMonth ? [] : [t('donate_goal.line_from', { month: monthWords(l.as_of) })];
  if (from !== null && !later) under.push(t('donate_goal.line_later', { amount: amount(l.later_usd), when: whenWords(from) }));
  return [now, under.join(' ')];
}

/** What one person's share of a full server comes to: cents under a dollar, dollars from there on. */
export function eachWords(usd, people) {
  const c = Math.round(usd * 100 / Math.max(1, people));
  return c < 100 ? t('donate_goal.servers_cents', { cents: c }) : t('donate_goal.servers_each', { amount: dollars(c) });
}

/** What a strong server could hold later, with its price: an estimate, and said to be one. */
export function plannedWords(s) {
  if (!s.people_planned || !s.full_planned_usd) return null;
  const key = s.planned_price_sure === true ? 'donate_goal.servers_planned' : 'donate_goal.servers_planned_from';
  return t(key, { people: grouped(String(s.people_planned)), amount: whole(Math.round(s.full_planned_usd)) });
}

// ── Reading the lists ──

/** Every text of `english` beside its translation, by the English (a server's list comes in English). */
function pairs(english, translated, into) {
  if (typeof english === 'string') {
    if (typeof translated === 'string' && translated !== english) into.set(english, translated);
  } else if (english && translated && typeof english === 'object') {
    for (const k of Object.keys(english)) pairs(english[k], translated[k], into);
  }
}

/** One shipped file, in English, its translated texts put into `words`; null when it cannot be read. */
async function shipped(name, words) {
  try {
    const resp = await fetch('/data/donate/' + name, { cache: 'no-cache' });
    if (!resp.ok) return null;
    const english = await resp.json();
    pairs(english, await window.i18n.texts('donate/' + name, structuredClone(english)), words);
    return english;
  } catch (e) {
    return null;
  }
}

async function changedHere() {
  try {
    const resp = await fetch('/api/giving', { cache: 'no-cache' });
    return resp.ok ? await resp.json() : {};
  } catch (e) {
    return {}; // no server in reach: the shipped lists stand
  }
}

/** Everything the three parts show. */
export async function load() {
  const words = new Map();
  const [steps, wishes, servers, changed] = await Promise.all([
    shipped('steps.json', words), shipped('wishlist.json', words), shipped('servers.json', words), changedHere(),
  ]);
  const ids = ((wishes && wishes.wishes) || []).map((w) => w.parts).filter(Boolean);
  const parts = Object.fromEntries(await Promise.all(ids.map(async (id) => [id, await shipped(`parts/${id}.json`, words)])));
  // A case is a product of the Market's shelf: one that is not there is not shown.
  for (const list of Object.values(parts)) {
    if (!list || !list.cases) continue;
    const of = await Promise.all(list.cases.map((c) => product(c.product)));
    list.cases = list.cases.map((c, i) => ({ ...c, of: of[i] })).filter((c) => c.of);
  }
  const list = (own, file, key) => (Array.isArray(own) ? own : (file && Array.isArray(file[key]) ? file[key] : []));
  return {
    steps: list(changed.steps, steps, 'steps'),
    wishes: list(changed.wishes, wishes, 'wishes'),
    servers: list(null, servers, 'servers'),
    parts,
    words,
  };
}

// ── Drawing ──

function el(tag, cls, words) {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (words !== undefined && words !== null) e.textContent = words;
  return e;
}

const icon = (to, name, size) => to.insertAdjacentHTML('afterbegin', hosIcon(name, size));

function link(url, words, hint, cls) {
  const a = el('a', cls, words);
  a.href = url;
  a.target = '_blank';
  a.rel = 'noopener';
  window.i18n.hint(a, hint);
  return a;
}

function heading(section, title, under) {
  section.append(el('h2', '', title), el('p', 'donate-note', under));
}

/** The rows of an opened step, its sum, and whose figures they are. */
function linesOf(step, sum, laterStep, today, said) {
  const box = el('div', 'hos-card giving-lines');
  box.append(el('h3', 'giving-wish-name', said(step.name)));
  const row = (what, amount, under, cls) => {
    const r = el('div', 'giving-line' + (cls || ''));
    const left = el('div', '', what);
    if (under) left.append(el('div', 'donate-small', under));
    r.append(left, el('div', 'amount', amount));
    box.append(r);
  };
  const both = months(step.lines), oneMonth = !!both && both[0] === both[1];
  for (const l of step.lines) {
    const [amount, under] = lineWords(l, oneMonth, today);
    row(said(l.what), amount, under);
  }
  row(t('donate_goal.sum_own'), t('donate_goal.a_month', { amount: dollars(sum.own) }), '', ' sum first');
  if (laterStep) row(t('donate_goal.sum_total'), t('donate_goal.a_month', { amount: dollars(sum.total) }), '', ' sum');
  for (const text of [step.note, step.cite]) if (text) box.append(el('p', 'donate-about', said(text)));
  if (isLink(step.link)) box.append(link(step.link, t('donate_goal.source'), 'donate_goal.source_hint', 'hos-button secondary'));
  return box;
}

/** What it costs each month. `comesIn`: cents in an ordinary month by the server's books, or 0. */
export function drawSteps(section, g, comesIn, today) {
  section.replaceChildren();
  section.hidden = !g.steps.length;
  if (section.hidden) return;
  const said = (text) => g.words.get(text) || text;
  heading(section, t('donate_goal.steps_title'), t('donate_goal.steps_line'));
  const grid = el('div', 'giving-steps');
  grid.style.setProperty('--across', Math.min(3, g.steps.length));
  const sums = amounts(g.steps, today);
  g.steps.forEach((step, i) => {
    const sum = sums[i];
    const card = el('div', 'hos-card giving-step');
    const name = el('h3', 'giving-name');
    name.append(el('span', '', said(step.name)));
    if (step.icon) icon(name, step.icon, 24);
    card.append(name);
    if (sum.total > 0) {
      const [now, later] = amountWords(sum);
      card.append(el('div', 'giving-amount', now));
      if (later) card.append(el('p', 'donate-about', later));
      if (comesIn > 0) {
        const words = t('donate_goal.comes_in', { amount: whole(about(comesIn)) });
        const bar = el('div', 'gauge tone-success');
        const done = el('span');
        const part = Math.min(100, Math.round(comesIn * 100 / sum.total));
        done.style.width = part + '%';
        bar.setAttribute('role', 'progressbar');
        bar.setAttribute('aria-valuenow', String(part));
        bar.setAttribute('aria-label', words);
        bar.append(done);
        card.append(bar, el('p', 'donate-about', words));
      }
    }
    if (step.brings) card.append(el('p', '', said(step.brings)));
    if (step.lines && step.lines.length) {
      const figures = figuresWords(step.lines);
      if (figures) card.append(el('p', 'donate-small', figures));
      const open = el('button', 'giving-open', t('donate_goal.step_open'));
      open.type = 'button';
      open.setAttribute('aria-expanded', 'false');
      window.i18n.hint(open, 'donate_goal.step_open_hint');
      // Opened under the whole row of cards (donate.html), so its rows have room and no card moves.
      const box = linesOf(step, sum, i > 0, today, said);
      box.id = 'giving-step-' + i;
      box.hidden = true;
      open.setAttribute('aria-controls', box.id);
      open.addEventListener('click', () => {
        box.hidden = !box.hidden;
        open.setAttribute('aria-expanded', String(!box.hidden));
      });
      card.append(open);
      grid.append(card, box);
      return;
    }
    grid.append(card);
  });
  section.append(grid);
}

/** The wishlist: what has come stands last, because what would help now is what the list is for. A wish of several
 *  things says what they add up to, and opens into them under all the cards (#giving-parts, /donate#<its parts>). */
export function drawWishes(section, g) {
  section.replaceChildren();
  section.hidden = !g.wishes.length;
  if (section.hidden) return;
  const said = (text) => g.words.get(text) || text;
  heading(section, t('donate_goal.wishes_title'), t('donate_goal.wishes_line'));
  const grid = el('div', 'giving-wishes');
  const under = document.getElementById('giving-parts');
  const openers = new Map();
  for (const w of [...g.wishes].sort((a, b) => Number(!!a.got) - Number(!!b.got))) {
    const card = el('div', 'hos-card giving-wish' + (w.got ? ' got' : ''));
    const head = el('div', 'giving-head');
    if (!w.got) head.append(el('span', 'status-badge' + (w.kind === 'want' ? ' tone-neutral' : ''), t(w.kind === 'want' ? 'donate_goal.want' : 'donate_goal.need')));
    icon(head, w.got ? 'check' : (w.icon || 'star'), 28);
    card.append(head, el('h3', 'giving-wish-name', said(w.name)));
    if (w.got) {
      card.append(el('p', 'giving-came', t('donate_goal.got', { day: dayWords(w.got) })));
      if (w.thanks) card.append(el('p', 'donate-about', said(w.thanks)));
    } else {
      if (w.why) card.append(el('p', 'donate-about', said(w.why)));
      const made = w.parts && Object.hasOwn(g.parts, w.parts) ? g.parts[w.parts] : null;
      const c = cents(w.usd) || (made && sums(made)[0]);
      card.append(el('p', 'donate-small', c ? t('donate_goal.price', { amount: dollars(c), day: dayWords(w.usd ? w.usd_read : made.read) }) : t('donate_goal.price_unknown')));
      if (isLink(w.link)) card.append(link(w.link, t('donate_goal.wish_link'), 'donate_goal.wish_link_hint', 'hos-button secondary'));
      if (made) card.append(opener(under, openers, w.parts, (close) => drawParts(under, said(w.name), made, said, close)));
    }
    grid.append(card);
  }
  section.append(grid, el('p', 'donate-note', t('donate_goal.wishes_plain')));
  const asked = () => openers.get(location.hash.slice(1));
  if (asked()) asked()(true, 'instant');
  addEventListener('hashchange', () => asked() && asked()(true));
}

/** The button that opens and shuts a wish's parts in `under`. `openers` gets, by `id`, what an address ending in #id does. */
function opener(under, openers, id, draw) {
  const b = el('button', 'hos-button primary', t('wish_parts.open'));
  b.type = 'button';
  b.setAttribute('aria-expanded', 'false');
  b.setAttribute('aria-controls', under.id);
  window.i18n.hint(b, 'wish_parts.open_hint');
  const show = (open, behavior = 'auto') => {
    b.setAttribute('aria-expanded', String(open));
    b.textContent = t(open ? 'wish_parts.close' : 'wish_parts.open');
    window.i18n.hint(b, open ? 'wish_parts.close_hint' : 'wish_parts.open_hint');
    under.hidden = !open;
    if (open) {
      const title = draw(() => { show(false); b.focus(); });
      title.focus({ preventScroll: true });
      title.scrollIntoView({ block: 'start', behavior });
    } else {
      under.replaceChildren();
    }
    history.replaceState(null, '', open ? '#' + id : location.pathname + location.search);
  };
  b.addEventListener('click', () => show(b.getAttribute('aria-expanded') !== 'true'));
  openers.set(id, show);
  return b;
}

/** A server near you: a card for each part of the world, the computers for today or the strongest. */
export function drawServers(section, g) {
  section.replaceChildren();
  section.hidden = !g.servers.length;
  if (section.hidden) return;
  const read = g.servers.map((s) => s.read).sort().pop();
  heading(section, t('donate_goal.servers_title'), t('donate_goal.servers_line', { day: dayWords(read) }));
  const grid = el('div', 'giving-servers');
  const show = (strong) => grid.replaceChildren(...g.servers.filter((s) => s.full_today_usd && (s.size === 'strong') === strong).map((s) => {
    const card = el('div', 'hos-card giving-server');
    card.append(
      el('h3', 'giving-wish-name', t('donate_goal.region_' + s.region.replace(/-/g, '_'))),
      el('div', 'giving-price', t('donate_goal.a_month', { amount: whole(Math.round(s.full_today_usd)) })),
      el('p', 'giving-people', t('donate_goal.servers_at_once', { people: grouped(String(s.people_today)) })),
      el('p', 'donate-about', eachWords(s.full_today_usd, s.people_today)),
    );
    const planned = strong && plannedWords(s);
    if (planned) card.append(el('p', 'donate-about', planned));
    if (isLink(s.source)) card.append(link(s.source, `${s.host}, ${s.city}`, 'donate_goal.servers_source_hint', 'hos-button ghost'));
    return card;
  }));
  const pick = el('div', 'view-toggle giving-pick');
  pick.setAttribute('role', 'group');
  pick.setAttribute('aria-label', t('donate_goal.servers_title'));
  const sizes = ['donate_goal.servers_today', 'donate_goal.servers_strong'].map((key, i) => {
    const b = el('button', 'view-toggle-seg', t(key));
    b.type = 'button';
    b.setAttribute('aria-pressed', String(i === 0));
    window.i18n.hint(b, key + '_hint');
    b.addEventListener('click', () => {
      sizes.forEach((x) => x.setAttribute('aria-pressed', String(x === b)));
      show(i === 1);
    });
    return b;
  });
  pick.append(...sizes);
  show(false);
  section.append(pick, grid);
  const people = Math.min(...g.servers.map((s) => s.people_today));
  if (people > 0) {
    section.append(el('p', '', t('donate_goal.servers_people', { people: grouped(String(people)), many: grouped(String(MANY)), servers: Math.ceil(MANY / people) })));
  }
  const guide = el('a', 'hos-button secondary', t('donate_goal.servers_own_button'));
  guide.href = '/library#self-hosting';
  window.i18n.hint(guide, 'donate_goal.servers_own_hint');
  section.append(el('p', '', t('donate_goal.servers_own')), guide);
}

/** All three, each only when it has something to show. `asking`: the published books to come, or null. */
export async function draw(asking, today) {
  const [g, books] = await Promise.all([load(), asking]);
  drawSteps(document.getElementById('giving-steps'), g, books ? ordinaryMonth(books).in : 0, today);
  drawWishes(document.getElementById('giving-wishes'), g);
  drawServers(document.getElementById('giving-servers'), g);
}
