/**
 * The chat's read-only view for a visitor without a name (2026-11-02, docs/design/chat-access.md
 * section 7; web/chat/read.html). The answer to the operator's "Is there a nonaccount way to view
 * the chat?": the channels anyone may read, each one's posts since it was opened to everyone, as
 * plain words with names only, and no box to type in.
 *
 * Everything comes from this server without a key: GET /api/channels (only the channels that read
 * at Anyone) and GET /api/messages (an Anyone channel's posts since it opened, without keys; any
 * other channel answers 401 and its level, a channel that is not there 404). The server decides
 * what a visitor sees (src/relay/chat_access.rs); this page only draws it. Every word from the
 * server goes in as text, never as markup, and no address in a post becomes a link or a picture.
 *
 * A LINK TO A CHANNEL (2026-11-03, the operator: "Can we make it so I can link people to specific
 * channels like https://united-humanity.us/chat#global or
 * https://united-humanity.us/chat#fire-disciples"). /chat sends a visitor here with the link's
 * channel kept: /chat/read#fire-disciples. A channel anyone may read opens (by its id, else its
 * shown name, in any case: web/shared/chat-links.js). One that is not, the server is asked about:
 * a channel for members or for verified people says so, with Choose a name to join in; one that
 * is not there says that, and no other channel opens in its place. This page names no channel
 * except the ones /api/channels lists and the one in the visitor's own link. With no link, the
 * view opens #global (HosChatAccess.MAIN_CHANNEL), else the first channel listed. The address
 * follows the channel shown, and Choose a name to join in carries it through the welcome step to
 * the chat (sessionStorage `hos_chat_link`, read once by app.js).
 *
 * THE NEWEST ON TOP (2026-12-25, the operator: "I feel like on this chat form it'd be best if new chat
 * was top and old chat bottom."). Under the pinned text stands the newest post, older ones below it, and
 * at the very end the button for more of them, or the words that this is the channel's start. Refresh
 * puts what is new at the top, where the reader is. The chat itself, with its box to type in, keeps the
 * newest at the bottom, beside the box.
 *
 * OLDER MESSAGES (BUG-552, 2026-12-18; the operator: "In the announcements channel it appears to be
 * pruned. Can we keep the whole update list there? From the earliest we have to now?"). Nothing was
 * pruned: a read could only go forward, so this view never showed more than a channel's newest 100
 * posts. Each answer now says `older`, the `before` that reads the page before it (0 at the first
 * post a visitor may read). A button under the list, Show older messages, reads that page and puts it
 * below the posts shown; at the start the button gives way to words saying so. (The chat reads back by
 * scrolling to its top: chat-room-history.js.)
 *
 * BY TIME (BUG-580, 2026-12-20). A room's pages go by the posts' time, and `older` is a time. A
 * linked server's earlier posts are copied here when the link comes up, long after they were said,
 * so Refresh can bring a post older than ones shown: each goes in by its time ([`place`]).
 */
(function () {
  'use strict';

  // `older`: the `before` for the page before the oldest post shown (a time), 0 at the channel's start,
  // null when the server does not say; `loadingOlder` and `olderFailed` say how that read went.
  const st = { channels: [], channel: '', cursor: 0, link: '', older: null, loadingOlder: false, olderFailed: false };
  const $ = (id) => document.getElementById(id);
  const t = (key, vars) => (window.i18n ? window.i18n.t(key, vars) : key);
  /** The channel every server has, opened when no link names one. */
  const MAIN = (window.HosChatAccess && window.HosChatAccess.MAIN_CHANNEL) || 'global';
  /** Where the channel to open after the welcome step waits (web/chat/app.js reads it once). */
  const CARRY_KEY = 'hos_chat_link';

  function status(key, vars) {
    const s = $('read-status');
    if (!s) return;
    s.textContent = key ? t(key, vars) : '';
    s.hidden = !key;
  }

  /** The channel word the address names ('' when none). */
  function linked() {
    const L = window.HosChatLinks;
    return L && typeof location !== 'undefined' ? L.wordOf(location.hash) : '';
  }

  /** Show `id` in the address (replacing it: the view's tabs are not steps of their own yet,
   *  navigation rung 5, docs/design/navigation.md 10.3), or no channel with ''. */
  function showInAddress(id) {
    const L = window.HosChatLinks;
    if (!L || typeof location === 'undefined' || typeof history === 'undefined') return;
    const want = id ? L.hashOf(id) : '';
    if ((location.hash || '') === want) return;
    try { history.replaceState(history.state, '', location.pathname + location.search + want); } catch (e) { /* fine */ }
  }

  /** A file's own name, without the time and the letters its address starts with. */
  function fileName(address) {
    const last = address.split('/').pop().replace(/^\d+_(?:[0-9a-f]{32}_)?/, '');
    try { return decodeURIComponent(last); } catch (e) { return last; }
  }

  /**
   * A post's words, with each file of this server by its name instead of its address (until 2027-01-01
   * a visitor read "/uploads/1798674003859_e9d9..._pasted-image.png"). A picture is a button that puts
   * it there, as the chat loads no picture before it is pressed; any other file is a link to it.
   */
  function fillWords(box, text) {
    if (!text.includes('/uploads/')) { box.textContent = text; return; }
    for (const piece of text.split(/(\/uploads\/[\w.%()+~-]+)/)) {
      if (!piece.startsWith('/uploads/')) {
        if (piece) box.append(piece);
        continue;
      }
      const name = fileName(piece);
      if (!/\.(png|jpe?g|gif|webp)$/i.test(piece)) {
        const link = document.createElement('a');
        link.href = piece;
        link.textContent = name;
        box.append(link);
        continue;
      }
      const show = document.createElement('button');
      show.type = 'button';
      show.className = 'read-refresh';
      show.textContent = t('chat_read.picture', { name });
      if (window.i18n) window.i18n.hint(show, 'chat_read.picture_hint');
      show.addEventListener('click', () => {
        const img = document.createElement('img');
        img.className = 'read-picture';
        img.alt = name;
        img.src = piece;
        show.replaceWith(img);
      });
      box.append(show);
    }
  }

  /** One post as a list row: who, when, the words; all of it text (a named link's address beside
   *  its words, /shared/message-links.js). */
  function row(msg) {
    const li = document.createElement('li');
    li.className = 'read-line';
    const who = document.createElement('span');
    who.className = 'read-who';
    who.textContent = String(msg.from_name || msg.server_name || '');
    // Each name in one colour of its own. A visitor is given no keys (chat_access.rs `for_visitors`), so here it
    // goes by the name's letters, and in the chat itself by the person's key: the two are not the same colour.
    who.style.color = HosPersonColor.ink(HosPersonColor.hueOf(who.textContent));
    const when = document.createElement('span');
    when.className = 'read-when';
    const ts = Number(msg.timestamp) || 0;
    li.dataset.timestamp = String(ts);
    when.textContent = ts ? new Date(ts).toLocaleString() : '';
    const words = document.createElement('div');
    words.className = 'read-words';
    fillWords(words, HosMessageLinks.plainWords(msg.content));
    li.append(who, when, words);
    return li;
  }

  /** Put a post's row in the list before every row of its time or earlier (the top, for a new post). */
  function place(list, li) {
    const ts = Number(li.dataset.timestamp) || 0;
    let ref = null;
    for (let i = 0; i < list.children.length && !ref; i++) {
      const c = list.children[i];
      if ((Number(c.dataset && c.dataset.timestamp) || 0) <= ts) ref = c;
    }
    list.insertBefore(li, ref);
  }

  /** Draw a channel's posts after the cursor (all of them when `fresh`), each by its time. */
  async function load(fresh) {
    const list = $('read-list');
    if (!st.channel || !list) return;
    if (fresh) { list.textContent = ''; st.cursor = 0; st.older = null; st.loadingOlder = false; st.olderFailed = false; olderBox(); status('chat_read.loading'); }
    let data = null;
    try {
      const q = 'channel=' + encodeURIComponent(st.channel) + '&limit=100' + (st.cursor ? '&after=' + st.cursor : '');
      const res = await fetch('/api/messages?' + q);
      data = res.ok ? await res.json() : null;
    } catch (e) { data = null; }
    if (!data) { status('chat_read.failed'); return; }
    const messages = Array.isArray(data.messages) ? data.messages : [];
    for (const m of messages) place(list, row(m));
    if (Number(data.cursor) > st.cursor) st.cursor = Number(data.cursor);
    if (fresh) st.older = typeof data.older === 'number' ? data.older : null;
    olderBox();
    status(list.children.length ? '' : 'chat_read.empty');
  }

  /** Read the page before the oldest post shown and put it below (OLDER MESSAGES, the top of this file). */
  async function loadOlder() {
    const list = $('read-list');
    if (!st.channel || !list || st.loadingOlder || !(st.older > 0)) return;
    const channel = st.channel;
    st.loadingOlder = true;
    st.olderFailed = false;
    olderBox();
    let data = null;
    try {
      const res = await fetch('/api/messages?channel=' + encodeURIComponent(channel) + '&limit=100&before=' + st.older);
      data = res.ok ? await res.json() : null;
    } catch (e) { data = null; }
    if (st.channel !== channel) return; // another channel was chosen meanwhile
    st.loadingOlder = false;
    if (!data || !Array.isArray(data.messages)) { st.olderFailed = true; olderBox(); return; }
    // No `older` in an answer to `before` (a server that ignored it): read no further.
    st.older = typeof data.older === 'number' ? data.older : 0;
    for (const m of data.messages.slice().reverse()) list.insertBefore(row(m), null); // a page comes oldest first
    olderBox();
  }

  /**
   * Under the list: Show older messages while the server names a page before (busy while it is
   * read, with the words when it failed), or the words that this is the channel's start. Hidden for
   * a server that does not say.
   */
  function olderBox() {
    const box = $('read-older');
    if (!box) return;
    const btn = $('read-older-btn');
    const words = $('read-older-words');
    const more = st.older > 0;
    const start = st.older === 0 && !!st.channel;
    box.hidden = !(more || start);
    if (btn) {
      btn.hidden = !more;
      btn.disabled = st.loadingOlder;
      btn.textContent = t(st.loadingOlder ? 'chat.older_loading' : 'chat.older_show');
    }
    if (words) words.textContent = start ? t('chat.older_start', { channel: st.channel }) : (st.olderFailed ? t('chat.older_failed') : '');
  }

  /** The text pinned at the top of the channel shown (pinned-text.js), or nothing. */
  function pinned() {
    const el = $('read-pinned');
    if (!el || !window.HosPinnedText) return;
    const ch = st.channels.find((c) => c.id === st.channel);
    const text = (ch && ch.pinned_text) || '';
    el.hidden = !text;
    window.HosPinnedText.fill(el, st.channel, text);
  }

  function choose(id) {
    st.channel = id;
    st.link = '';
    pinned();
    const tabs = $('read-tabs');
    if (tabs) tabs.querySelectorAll('.read-tab').forEach((b) => b.setAttribute('aria-selected', String(b.dataset.channel === id)));
    showInAddress(id);
    load(true);
  }

  /**
   * The link's channel is not one anyone may read here: ask the server which it is (a channel for
   * members, for verified people, or none) and say so. Nothing of it is drawn, and no tab is open.
   */
  async function explain(word) {
    st.channel = '';
    st.link = word;
    pinned();
    const tabs = $('read-tabs');
    if (tabs) tabs.querySelectorAll('.read-tab').forEach((b) => b.setAttribute('aria-selected', 'false'));
    const list = $('read-list');
    if (list) list.textContent = '';
    st.older = null;
    olderBox();
    status('chat_read.loading');
    let answer = 0;
    let level = '';
    try {
      const res = await fetch('/api/messages?channel=' + encodeURIComponent(word) + '&limit=1');
      answer = res.status;
      if (answer === 401) {
        const body = await res.json().catch(() => null);
        level = body && typeof body.read_level === 'string' ? body.read_level : '';
      }
    } catch (e) { answer = 0; }
    if (st.link !== word) return; // another channel was chosen meanwhile
    if (answer === 401) status(level === 'verified' ? 'chat_read.link_verified' : 'chat_read.link_members', { name: word });
    else if (answer === 404) status('chat_read.link_missing', { name: word });
    else status('chat_read.failed');
  }

  /** Open what the link names: its tab when anyone may read it, else what the server says of it. */
  function open(word) {
    const L = window.HosChatLinks;
    const ch = L ? L.find(word, st.channels) : null;
    if (ch) choose(String(ch.id));
    else explain(word);
  }

  async function start() {
    const tabs = $('read-tabs');
    let channels = [];
    try {
      const res = await fetch('/api/channels');
      const data = res.ok ? await res.json() : null;
      channels = data && Array.isArray(data.channels) ? data.channels : [];
    } catch (e) { channels = []; }
    st.channels = channels;
    const word = linked();
    if (!channels.length && !word) { status('chat_read.no_channels'); return; }
    const refresh = $('read-refresh');
    for (const { room: c, heading } of window.HosRoomHeadings.grouped(channels)) {
      if (heading) {
        const over = document.createElement('span');
        over.className = 'read-heading';
        over.textContent = window.HosRoomHeadings.words(heading);
        tabs.insertBefore(over, refresh);
      }
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'read-tab';
      b.setAttribute('role', 'tab');
      b.dataset.channel = String(c.id);
      b.textContent = '#' + String(c.name || c.id);
      if (window.i18n) window.i18n.hint(b, 'chat_read.channel_hint');
      b.addEventListener('click', () => choose(String(c.id)));
      tabs.insertBefore(b, refresh);
    }
    if (refresh) refresh.addEventListener('click', () => (st.channel ? load(false) : st.link && explain(st.link)));
    const olderBtn = $('read-older-btn');
    if (olderBtn) olderBtn.addEventListener('click', () => loadOlder());
    // Choose a name to join in: the channel shown (or the link's) opens in the chat afterwards.
    const join = $('read-join');
    if (join) {
      join.addEventListener('click', () => {
        try { sessionStorage.setItem(CARRY_KEY, st.link || st.channel); } catch (e) { /* storage off */ }
      });
    }
    if (word) { open(word); return; }
    const main = channels.find((c) => String(c.id) === MAIN);
    choose(String((main || channels[0]).id));
  }

  // Someone edits the address, or follows a link to another channel with this view open.
  if (typeof window !== 'undefined' && window.addEventListener) {
    window.addEventListener('hashchange', () => {
      const word = linked();
      if (word && word !== st.channel && word !== st.link) open(word);
    });
  }

  if (typeof window !== 'undefined') window.hosChatRead = { start, load, loadOlder, choose, open, row, state: st };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start);
  else start();
})();
