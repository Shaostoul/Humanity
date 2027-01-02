// votes-open.js: open questions on the Votes page (2027-01-01, docs/design/votes-with-choices.md): a vote with answers
// of its own, a picture for each where it has one, and no last day; and for those who run the server, the votes that
// are ready to be opened (/data/governance/first_votes.json). The twin of src/gui/pages/votes_open.rs: the same words
// by key, in the same order. votes-app.js loads it when there is something of it to show.
//
// Every text of a question is the one that was signed. A ready-made one is shown in the person's own language where the
// translated copy of the file holds the same text; what is signed is always the English. Everything goes in as text.

const t = (key, vars) => window.i18n.t(key, vars);
const tn = (key, n) => window.i18n.tn(key, n);
const DAY_MS = 86400000;
const PICTURES = '/data/governance/pictures/';

function el(tag, cls, words) {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (words !== undefined && words !== null) e.textContent = words;
  return e;
}

function button(cls, words, hint, press) {
  const b = el('button', 'hos-button ' + cls, t(words));
  b.type = 'button';
  window.i18n.hint(b, hint);
  b.addEventListener('click', press);
  return b;
}

const isId = (s) => typeof s === 'string' && /^[a-z0-9-]{1,40}$/.test(s);

/** The question in a proposal's decoded payload; null when it is another kind, or cannot be shown. */
export function readQuestion(m) {
  if (!m || m.proposal_type !== 'open_question' || !Array.isArray(m.choices)) return null;
  const text = (v) => (typeof v === 'string' ? v : '');
  const choices = m.choices.filter((c) => c && isId(c.id) && typeof c.label === 'string')
    .map((c) => ({ id: c.id, label: c.label, about: text(c.about), picture: isId(c.picture) ? c.picture : '' }));
  if (choices.length < 2 || choices.length !== m.choices.length) return null;
  return { title: text(m.title), body: text(m.body), choices, written_by: text(m.written_by), ready_made: text(m.ready_made), opens_after: text(m.opens_after), opens_on: text(m.opens_on) };
}

/** The votes that are ready, in English, and `said`, which gives a text of theirs in the person's language. */
export async function load() {
  const words = new Map();
  const pairs = (english, translated) => {
    if (typeof english === 'string') {
      if (typeof translated === 'string' && translated !== english) words.set(english, translated);
    } else if (english && translated && typeof english === 'object') {
      for (const k of Object.keys(english)) pairs(english[k], translated[k]);
    }
  };
  let votes = [];
  try {
    const resp = await fetch('/data/governance/first_votes.json', { cache: 'no-cache' });
    const file = resp.ok ? await resp.json() : { votes: [] };
    votes = file.votes;
    pairs(file, await window.i18n.texts('governance/first_votes.json', structuredClone(file)));
  } catch (e) {
    votes = []; // the questions that are open still show, as they were signed
  }
  return { votes, said: (text) => words.get(text) || text };
}

/** The ready-made votes that are open here already: their names, with their object ids. */
export function known(proposals) {
  return new Map(proposals.filter((p) => p.question && p.question.ready_made).map((p) => [p.question.ready_made, p.row.proposal_object_id]));
}

/** What goes out when the ready-made vote `id` is opened: itself and those that wait for it, without the ones that are
 *  open already (after a press that got only half way). */
export function toSend(votes, id, there) {
  const out = votes.filter((v) => v.id === id).slice(0, 1);
  for (let at = 0; at < out.length; at++) {
    for (const v of votes) if (v.opens_after === out[at].id && !out.includes(v)) out.push(v);
  }
  return out.filter((v) => !there.has(v.id));
}

/** Sign and send `votes` one after another with `send`, which answers with the object id. */
export async function openAll(votes, there, send) {
  const ids = new Map(there);
  for (const v of votes) {
    const q = { ...v, ready_made: v.id };
    if (q.opens_after) {
      if (!ids.has(q.opens_after)) throw new Error(v.id + ': ' + q.opens_after);
      q.opens_after = ids.get(q.opens_after);
    }
    ids.set(v.id, await send(q));
  }
}

/** [open for votes, the words beside its title]. */
export function windowWords(p, now) {
  if (Number(p.row.opens_at) > now) return [false, ''];
  return [true, t('open_votes.no_end') + ' \u00b7 ' + tn('open_votes.voted', (p.tally && p.tally.vote_count) || 0)];
}

/** An answer's picture, and the button that shows it as wide as the page; neither where the file is not there. */
function picture(card, name) {
  const img = el('img', 'gov-look');
  img.width = 1200;
  img.height = 600;
  img.loading = 'lazy';
  img.alt = ''; // the words under it say what it is
  img.src = PICTURES + name + '.jpg';
  const closer = button('ghost gov-closer', 'open_votes.closer', 'open_votes.closer_hint', () => {
    closer.setAttribute('aria-pressed', String(card.classList.toggle('wide')));
  });
  closer.setAttribute('aria-pressed', 'false');
  img.addEventListener('error', () => { img.remove(); closer.remove(); });
  card.append(img);
  return closer;
}

/** The cards of a page stand three to a row, or two where three would leave one alone. */
const cards = (n) => el('div', 'gov-answers' + (n === 2 || n % 6 === 4 ? ' two' : ''));

/** One question, opened, into `box`: what it is about, its answers, and how one is decided. `all` are the proposals of
 *  the page; `can.vote` is called with the chosen answer's id, and is absent for somebody who cannot vote. */
export function drawQuestion(box, p, all, said, can, now) {
  const q = p.question, s = p.tally || {}, id = p.row.proposal_object_id;
  const waits = Number(p.row.opens_at) > now;
  box.replaceChildren(el('div', 'gov-body', said(q.body)));
  const before = q.opens_after && all.find((a) => a.row.proposal_object_id === q.opens_after && a.question);
  if (before && !(before.tally && before.tally.decided === q.opens_on)) {
    const answer = before.question.choices.find((c) => c.id === q.opens_on);
    box.append(el('p', 'gov-warn', t(waits ? 'open_votes.waits' : 'open_votes.counts_while', { answer: answer ? said(answer.label) : '', question: said(before.title) })));
  }
  const grid = cards(q.choices.length);
  for (const c of q.choices) {
    const card = el('div', 'hos-card gov-answer');
    card.dataset.choice = c.id;
    const closer = c.picture ? picture(card, c.picture) : null;
    const yours = s.yours === c.id;
    const name = el('h3', yours ? 'yours' : '', said(c.label));
    if (s.decided === c.id) name.append(' ', el('span', 'status-badge tone-success', t('open_votes.decided')));
    card.append(name);
    if (c.about) card.append(el('p', 'gov-sub', said(c.about)));
    const next = all.find((a) => a.question && a.question.opens_after === id && a.question.opens_on === c.id);
    if (next) card.append(el('p', 'gov-mine', t('open_votes.opens', { question: said(next.title) })));
    const foot = el('div', 'gov-foot');
    if (!waits) {
      const people = ((s.choices || []).find((n) => n.id === c.id) || {}).people || 0;
      const leads = s.leader === c.id;
      const bar = el('div', 'hos-progress gov-bar-thin' + (leads ? ' front' : '')), part = el('span');
      part.style.width = Math.round(people / Math.max(1, s.vote_count || 0) * 100) + '%';
      bar.append(part);
      let line = tn('open_votes.people', people);
      if (leads) {
        const days = Math.floor(Math.max(0, now - s.led_since) / DAY_MS);
        line += ' \u00b7 ' + (days ? tn('open_votes.in_front', days) : t('open_votes.in_front_today'));
      }
      foot.append(bar, el('p', 'gov-small', line));
    }
    const row = el('div', 'gov-line');
    if (!waits && yours) row.append(el('span', 'status-badge', t('open_votes.yours')));
    else if (!waits && can.vote) row.append(button('primary gov-choose', 'open_votes.choose', 'open_votes.choose_hint', () => can.vote(c.id)));
    if (closer) row.append(closer);
    foot.append(row);
    card.append(foot);
    grid.append(card);
  }
  box.append(grid);
  if (!waits) box.append(el('p', 'gov-small', t('open_votes.rule', { days: s.lead_days, people: s.min_voters })), el('p', 'gov-small', t('open_votes.change')));
  const by = [];
  if (q.written_by) by.push(t('open_votes.written_by', { writer: q.written_by }));
  if (s.opened_by) by.push(t('open_votes.opened_by', { name: s.opened_by }));
  if (by.length) box.append(el('p', 'gov-small', by.join(' ')));
}

/** The votes that are ready, into `section`, for those who run the server: each with its answers and the button that
 *  opens it, which calls `open` with the vote's name. */
export function drawReady(section, votes, proposals, said, open) {
  const there = known(proposals);
  const list = votes.filter((v) => !there.has(v.id) && (!v.opens_after || there.has(v.opens_after)));
  section.hidden = !list.length;
  if (!list.length) { section.replaceChildren(); return; }
  const grid = cards(list.length);
  for (const v of list) {
    const card = el('div', 'hos-card gov-answer');
    card.append(el('h3', '', said(v.title)), el('p', 'gov-sub', said(v.body)));
    const answers = el('ul');
    for (const c of v.choices) answers.append(el('li', '', said(c.label)));
    card.append(answers);
    for (const next of toSend(votes, v.id, there).slice(1)) card.append(el('p', 'gov-mine', t('open_votes.ready_with', { question: said(next.title) })));
    if (v.written_by) card.append(el('p', 'gov-small', t('open_votes.written_by', { writer: v.written_by })));
    const foot = el('div', 'gov-foot');
    foot.append(button('primary', 'open_votes.open_button', 'open_votes.open_hint', () => open(v.id)));
    card.append(foot);
    grid.append(card);
  }
  section.replaceChildren(el('h2', '', t('open_votes.ready')), el('p', 'gov-sub', t('open_votes.ready_line')), grid);
}
