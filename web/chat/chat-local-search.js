// ── chat-local-search.js ──────────────────────────────────────────────────
// Finding words inside private conversations, in this browser only
// (2026-12-08; gap C12 of docs/design/mobile-pilot.md). The website's twin of
// the desktop and phone app's src/gui/pages/chat/local_search.rs, which says
// the whole rule; in short:
//
// WHAT IS SEARCHED. Only what this page already holds unlocked: the direct
// messages and the scratch pad notes in the open message store (hosDmStore,
// chat-dm-store.js), the group open now as it was drawn (its lines kept by
// chat-groups-p2p.js), and in a room the messages on the screen. Nothing new is
// decrypted and nothing is fetched: a group not open is not searched (the note
// under the box says so).
//
// NOTHING LEAVES THE BROWSER. This file sends nothing, fetches nothing and
// writes nothing (scripts/tests/local-search-web.test.js runs it with every way
// out stubbed to fail, and scans it for them). The one search that asks a server,
// a ROOM's history, stays in chat-ui.js (doSearch), offered only in a room and
// only on Enter or its button, never as you type.
//
// HOW WORDS ARE MATCHED: /shared/text-find.js (HosTextFind), the same rule and
// the same cases as the app.
//
// OFF THE MAIN THREAD'S BACK: a search works SLICE_MS at a time and gives the
// page back (setTimeout), so 50,000 messages never freeze it; the newest
// MAX_HITS results are kept and the rest counted.
//
// REUSE: what a finished search found is drawn until the next, tagged with the
// words, the choices, the conversation, the store's version and the group's
// lines' version; it is searched again when any moves, every RERUN_MS over a
// room's screen (no version there), and every time when reuse is turned off
// (localStorage humanity_no_reuse = "1", the website's form of the app's Dev
// page switch). Nothing is kept on disk.
//
// A pure core (searchDue, wordsOf, start, run), testable under Node, and the
// page's wiring below it.
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  const MAX_HITS = 200;
  const SLICE_MS = 3;
  const RERUN_MS = 2000;
  const CHECK_EVERY = 32;
  const SNIPPET_BEFORE = 30;
  const SNIPPET_WIDTH = 120;
  const JUMP_WAIT_MS = 15000;
  const GLOW_MS = 2000;
  const FILE_MARKER = '[[hum:file:v1]]';
  const INVITE_MARKER = '[[hum:group-invite:v1]]';

  function TF() {
    return root.HosTextFind || (typeof require === 'function' ? require('../shared/text-find.js') : null);
  }

  // ── The pure core ─────────────────────────────────────────────────────────

  /** Is it time to search again for `want`? (local_search.rs `search_due`.) `have` is
   *  {tag, at} or null; `overList`: it reads a list with no version (a room's screen). */
  function searchDue(have, want, overList, nowMs, reuse) {
    if (!have) return true;
    if (!reuse || !sameTag(have.tag, want)) return true;
    return !!overList && nowMs - have.at >= RERUN_MS;
  }

  function sameTag(a, b) {
    return !!a && !!b && a.words === b.words && a.keepAccents === b.keepAccents && a.scope === b.scope &&
      a.channel === b.channel && a.store === b.store && a.list === b.list;
  }

  function linkHolder(t) { return t.indexOf('://') !== -1 || t.indexOf('/uploads/') !== -1; }

  /** The words a message shows, or null when it shows none to find (local_search.rs `words_of`):
   *  a file is its name (never its address or key), an invitation its group's name, a control
   *  message never words, and a sender whose pictures and files are withheld has no link searched. */
  function wordsOf(env, sender, text) {
    const s = String(text == null ? '' : text);
    if (s.indexOf(FILE_MARKER) === 0) {
      let file = null;
      try { file = JSON.parse(env.atob(s.slice(FILE_MARKER.length).trim())); } catch (_) { file = null; }
      if (!file || typeof file.name !== 'string') return null;
      return env.hidesPicturesFrom(sender) ? null : file.name;
    }
    if (s.indexOf(INVITE_MARKER) === 0) {
      const inv = env.parseInvite(s);
      return inv ? env.invitePreview(inv) : null;
    }
    if (s.indexOf('[[hum:') === 0) return null;
    if (linkHolder(s) && env.hidesPicturesFrom(sender)) {
      return s.split(/\s+/).filter((w) => w && !linkHolder(w)).join(' ');
    }
    return s;
  }

  /** Does `scope`, from conversation `channel`, read the message store? */
  function readsStore(scope, channel) {
    if (scope === 'private') return true;
    if (scope === 'here') return channel.indexOf('dm:') === 0 || channel === 'scratchpad';
    return false;
  }

  /** Does it read the open conversation's list (a group's lines, a room's screen)? */
  function readsList(scope, channel) {
    if (scope === 'private') return channel.indexOf('p2pgroup:') === 0;
    if (scope === 'here') return channel.indexOf('dm:') !== 0 && channel !== 'scratchpad';
    return false;
  }

  /** The question a search answers, from the page now. */
  function tagOf(env, words, keepAccents, scope) {
    const channel = env.channel();
    return {
      words, keepAccents: !!keepAccents, scope, channel,
      store: readsStore(scope, channel) && env.store() ? env.store().version : null,
      list: readsList(scope, channel) ? env.listVersion() : null,
    };
  }

  /** A new search for `tag`, or null when there is nothing to find. */
  function start(env, tag, again) {
    const query = TF().query(tag.words, !tag.keepAccents);
    if (!query || tag.scope === 'server') return null;
    const places = [];
    const ch = tag.channel;
    if (tag.scope === 'here') {
      if (ch.indexOf('dm:') === 0) places.push({ kind: 'dm', peer: ch.slice(3) });
      else if (ch === 'scratchpad') places.push({ kind: 'scratch' });
      else places.push({ kind: 'open', channel: ch });
    } else {
      const store = env.store();
      if (store) for (const c of store.summaries()) places.push({ kind: 'dm', peer: c.peer });
      places.push({ kind: 'scratch' });
      if (ch.indexOf('p2pgroup:') === 0) places.push({ kind: 'open', channel: ch });
    }
    const lines = places.some((p) => p.kind === 'open') ? env.openLines() : [];
    return { tag, query, places, placeAt: 0, back: 0, lines, hits: [], total: 0, again: !!again };
  }

  function lengthOf(env, job, place) {
    const store = env.store();
    if (place.kind === 'dm') return store ? store.conversation(place.peer).length : 0;
    if (place.kind === 'scratch') return store ? store.scratchNotes().length : 0;
    return job.lines.length;
  }

  function messageAt(env, job, place, i) {
    const store = env.store();
    if (place.kind === 'dm') {
      const m = store && store.conversation(place.peer)[i];
      return m ? { from: m.from, name: null, text: m.text, ts: Number(m.ts) || 0 } : null;
    }
    if (place.kind === 'scratch') {
      const n = store && store.scratchNotes()[i];
      return n ? { from: env.me(), name: env.myName(), text: n.content, ts: Number(n.timestamp) || 0 } : null;
    }
    const l = job.lines[i];
    return l ? { from: l.from, name: l.name, text: l.text, ts: Number(l.ts) || 0 } : null;
  }

  function placeChannel(p) {
    return p.kind === 'dm' ? 'dm:' + p.peer : p.kind === 'scratch' ? 'scratchpad' : p.channel;
  }

  /** One message: counted, and kept with its words around when among the newest MAX_HITS. */
  function lookAt(env, job, place, m) {
    if (env.isBlocked(m.from)) return;
    const words = wordsOf(env, m.from, m.text);
    if (words == null) return;
    const marks = TF().find(job.query, words);
    if (!marks) return;
    job.total += 1;
    let at = 0;
    while (at < job.hits.length && job.hits[at].ts >= m.ts) at += 1;
    if (at >= MAX_HITS) return;
    const name = m.name != null ? m.name : (m.from === env.me() ? env.myName() : env.nameOf(m.from));
    const snippet = TF().snippet(words, marks, SNIPPET_BEFORE, SNIPPET_WIDTH);
    job.hits.splice(at, 0, { channel: placeChannel(place), place, from: m.from, name, ts: m.ts, snippet });
    if (job.hits.length > MAX_HITS) job.hits.length = MAX_HITS;
  }

  /** Read messages, newest first in each place, until `budgetMs` is spent; true when done. */
  function run(job, env, budgetMs) {
    const began = env.nowMs();
    let seen = 0;
    while (job.placeAt < job.places.length) {
      const place = job.places[job.placeAt];
      const len = lengthOf(env, job, place);
      while (job.back < len) {
        const i = len - 1 - job.back;
        job.back += 1;
        seen += 1;
        const m = messageAt(env, job, place, i);
        if (m) lookAt(env, job, place, m);
        if (seen % CHECK_EVERY === 0 && env.nowMs() - began >= budgetMs) return false;
      }
      job.placeAt += 1;
      job.back = 0;
    }
    return true;
  }

  const core = { MAX_HITS, SLICE_MS, RERUN_MS, FILE_MARKER, searchDue, sameTag, wordsOf, readsStore, readsList, tagOf, start, run };

  if (typeof module === 'object' && module && module.exports) {
    module.exports = core;
    return;
  }

  // ── The page ──────────────────────────────────────────────────────────────

  const T = (key, vars) => (root.i18n ? root.i18n.t(key, vars) : key);
  const TN = (key, n, vars) => (root.i18n ? root.i18n.tn(key, n, vars) : String(n));
  const el = (id) => document.getElementById(id);

  /** The conversation open now, as the app names it. */
  function channelNow() {
    if (typeof activeDmPartner !== 'undefined' && activeDmPartner) return 'dm:' + activeDmPartner;
    if (typeof isScratchPad === 'function' && isScratchPad()) return 'scratchpad';
    if (root.activeP2pGroup && root.activeP2pGroup.id) return 'p2pgroup:' + root.activeP2pGroup.id;
    return typeof activeChannel !== 'undefined' ? String(activeChannel || '') : '';
  }

  /** The lines of the open conversation: a group's as drawn, or a room's on the screen. */
  function openLinesNow() {
    const ag = root.activeP2pGroup;
    if (ag && Array.isArray(ag.shown)) return ag.shown.slice();
    const out = [];
    let name = '';
    document.querySelectorAll('#messages .message').forEach((row) => {
      const author = row.querySelector('.author');
      if (author) name = author.textContent.trim();
      const body = row.querySelector('.body');
      if (!row.dataset.from || !body) return;
      out.push({ from: row.dataset.from, name, text: body.textContent, ts: Number(row.dataset.timestamp) || 0 });
    });
    return out;
  }

  const env = {
    // A file marker's JSON is UTF-8 in base64 (both apps write it so).
    atob: (s) => new TextDecoder().decode(Uint8Array.from(root.atob(s), (c) => c.charCodeAt(0))),
    me: () => (typeof myKey === 'string' ? myKey : ''),
    myName: () => (typeof scratchPadAuthor === 'function' ? scratchPadAuthor().name : (root.myName || T('chat_find.you'))),
    nameOf: (k) => (root.peerData && root.peerData[k] && root.peerData[k].display_name) || (typeof shortKey === 'function' ? shortKey(k) : String(k).slice(0, 8)),
    store: () => (root.hosDmStore && root.hosDmStore.ready ? root.hosDmStore : null),
    channel: channelNow,
    openLines: openLinesNow,
    listVersion: () => (root.activeP2pGroup ? root.activeP2pGroup.shownVersion || 0 : 0),
    isBlocked: (k) => typeof isBlockedKey === 'function' && !!k && isBlockedKey(k),
    hidesPicturesFrom: (k) => typeof privateFileHidden === 'function' && privateFileHidden(k),
    parseInvite: (s) => (root.hosPeople && typeof root.hosPeople.parseInvite === 'function' ? root.hosPeople.parseInvite(s) : null),
    invitePreview: (inv) => T('chat.invite.preview', { group: String(inv.groupName || '').trim() || T('chat.invite.unnamed') }),
    nowMs: () => (root.performance ? root.performance.now() : Date.now()),
  };

  let job = null;
  let found = null;
  let stepTimer = null;
  let rerunTimer = null;

  function reuseOn() {
    try { return root.localStorage.getItem('humanity_no_reuse') !== '1'; } catch (_) { return true; }
  }

  function scope() { return (el('search-scope') && el('search-scope').value) || 'here'; }
  function keepAccents() { return !!(el('search-accents') && el('search-accents').checked); }
  /** A room on a server (not a direct message, a group or the scratch pad)? */
  function inRoom() {
    const ch = channelNow();
    return !!ch && ch.indexOf('dm:') !== 0 && ch.indexOf('p2pgroup:') !== 0 && ch !== 'scratchpad';
  }

  /** The box's words, the note and the controls for the scope chosen. */
  function showScope() {
    const sel = el('search-scope');
    if (!sel) return;
    const serverOpt = sel.querySelector('option[value="server"]');
    if (serverOpt) { serverOpt.hidden = !inRoom(); serverOpt.disabled = !inRoom(); }
    if (sel.value === 'server' && !inRoom()) sel.value = 'here';
    const server = sel.value === 'server';
    if (el('search-from')) el('search-from').hidden = !server;
    if (el('search-ask-server')) el('search-ask-server').hidden = !server;
    if (el('search-accents-label')) el('search-accents-label').hidden = server;
    const note = el('search-note');
    if (note) {
      note.textContent = server ? T('chat_find.server_note')
        : T('chat_find.local_note') + (sel.value === 'private' ? ' ' + T('chat_find.groups_note') : '');
    }
  }

  /** The bar opened: this conversation again, never a room search left chosen. */
  function opened() {
    if (el('search-scope')) el('search-scope').value = 'here';
    showScope();
    stop();
    clearInterval(rerunTimer);
    rerunTimer = setInterval(() => { if (scope() !== 'server') search(false); }, RERUN_MS);
  }

  function stop() {
    clearTimeout(stepTimer);
    stepTimer = null;
    job = null;
  }

  function closed() {
    stop();
    found = null;
    clearInterval(rerunTimer);
    rerunTimer = null;
  }

  /** Why the private messages cannot be searched now, in words, or ''. */
  function blockedWords(tag) {
    if (!readsStore(tag.scope, tag.channel) || env.store()) return '';
    return env.me() ? T('chat_find.not_open') : T('chat_find.locked');
  }

  /** Search for the box's words (`typed`: they just changed). */
  function search(typed) {
    if (scope() === 'server') return;
    const words = String((el('search-input') && el('search-input').value) || '');
    const container = el('search-results');
    if (!words.trim()) { stop(); found = null; render(T('chat_find.type_first'), []); return; }
    const tag = tagOf(env, words, keepAccents(), scope());
    const why = blockedWords(tag);
    if (why) { stop(); found = null; render(why, []); return; }
    if (job && sameTag(job.tag, tag)) return; // under way
    const have = found ? { tag: found.tag, at: found.at } : null;
    if (!typed && !searchDue(have, tag, readsList(tag.scope, tag.channel), Date.now(), reuseOn())) return;
    const again = !!found && found.tag.words === tag.words && found.tag.keepAccents === tag.keepAccents && found.tag.scope === tag.scope && found.tag.channel === tag.channel;
    stop();
    job = start(env, tag, again);
    if (!job) { found = null; render(T('chat_find.nothing'), []); return; }
    if (container) container.classList.add('open');
    step();
  }

  function step() {
    stepTimer = null;
    if (!job) return;
    const done = run(job, env, SLICE_MS);
    if (done) {
      found = { tag: job.tag, hits: job.hits, total: job.total, at: Date.now() };
      job = null;
      renderFound();
    } else {
      if (!job.again) render(TN('chat_find.searching', job.total), job.hits);
      stepTimer = setTimeout(step, 0);
    }
  }

  function renderFound() {
    const n = found.total;
    const status = n === 0 ? T('chat_find.nothing')
      : n > found.hits.length ? T('chat_find.capped', { n, shown: found.hits.length })
        : TN('chat_find.found', n);
    render(status, found.hits);
  }

  function placeName(h) {
    if (h.place.kind === 'dm') return env.nameOf(h.place.peer);
    if (h.place.kind === 'scratch') return T('chat_find.scratch_pad');
    if (h.channel.indexOf('p2pgroup:') === 0) return (root.activeP2pGroup && root.activeP2pGroup.name) || T('chat_find.group');
    return '#' + h.channel;
  }

  /** The found words into `into`: the text as text, each found place in a <mark class="hos-mark">. */
  function snippetNodes(s, into) {
    let at = 0;
    for (const [a, b] of s.marks) {
      if (a < at) continue;
      into.appendChild(document.createTextNode(s.text.slice(at, a)));
      const mark = document.createElement('mark');
      mark.className = 'hos-mark';
      mark.textContent = s.text.slice(a, b);
      into.appendChild(mark);
      at = b;
    }
    into.appendChild(document.createTextNode(s.text.slice(at)));
  }

  function textEl(tag, cls, text) {
    const e = document.createElement(tag);
    e.className = cls;
    e.textContent = text;
    return e;
  }

  /** Draw `status` and the results into the bar's list, from nodes and text only. */
  function render(status, hits) {
    const container = el('search-results');
    const count = el('search-count');
    if (count) count.textContent = '';
    if (!container) return;
    container.textContent = '';
    const head = textEl('div', 'search-status', status);
    head.setAttribute('role', 'status');
    container.appendChild(head);
    for (const h of hits) {
      const row = document.createElement('div');
      row.className = 'search-result';
      row.setAttribute('role', 'button');
      row.tabIndex = 0;
      const meta = document.createElement('div');
      meta.className = 'sr-meta';
      meta.appendChild(textEl('span', 'sr-channel', placeName(h)));
      meta.appendChild(textEl('span', 'sr-author', T('chat_find.from', { name: h.name })));
      meta.appendChild(textEl('span', 'sr-time', new Date(h.ts).toLocaleString()));
      const body = document.createElement('div');
      body.className = 'sr-body';
      snippetNodes(h.snippet, body);
      row.appendChild(meta);
      row.appendChild(body);
      if (root.i18n && typeof root.i18n.hint === 'function') root.i18n.hint(row, 'chat_find.result_hint');
      const choose = () => openHit(h);
      row.addEventListener('click', choose);
      row.addEventListener('keydown', (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); choose(); } });
      container.appendChild(row);
    }
    container.classList.add('open');
  }

  /** Open a result's conversation at its message: shown, scrolled to the middle, outlined. */
  function openHit(h) {
    if (!h) return;
    const now = channelNow();
    if (now !== h.channel) {
      if (h.place.kind === 'dm' && typeof openDmConversation === 'function') openDmConversation(h.place.peer);
      else if (h.place.kind === 'scratch' && typeof switchChannel === 'function') switchChannel(typeof SCRATCH_PAD_ID !== 'undefined' ? SCRATCH_PAD_ID : '__scratch__');
      else if (h.place.kind === 'open' && h.channel.indexOf('p2pgroup:') !== 0 && typeof switchChannel === 'function') switchChannel(h.channel);
    }
    if (typeof closeSearch === 'function') closeSearch();
    const from = h.place.kind === 'scratch' && typeof scratchPadAuthor === 'function' ? scratchPadAuthor().key : h.from;
    const began = Date.now();
    (function look() {
      const row = Array.from(document.querySelectorAll('#messages .message')).find((m) => m.dataset.from === from && Number(m.dataset.timestamp) === h.ts);
      if (row) {
        row.scrollIntoView({ block: 'center' });
        row.classList.add('search-found');
        setTimeout(() => row.classList.remove('search-found'), GLOW_MS);
      } else if (Date.now() - began < JUMP_WAIT_MS) {
        setTimeout(look, 100);
      }
    })();
  }

  root.hosLocalSearch = { scope, inRoom, opened, closed, search, showScope };
})(typeof globalThis !== 'undefined' ? globalThis : this);
