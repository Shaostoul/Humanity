// An organisation's chat and announcements in the website's Chat (organisations rung 3g, 2026-12-14,
// docs/design/organisations.md section 8c.1): the twin of the desktop's src/gui/pages/chat/org_chat.rs.
// No page and no tab of its own: each organisation I belong to is a row in the Groups list above the
// P2P groups (chat-social.js renderGroupList asks for the rows), with an unread dot, and its
// conversation opens in the ordinary message rows (app.js addChatMessage, a private row: no reaction,
// edit, pin or delete, each of which would tell a server about it) with the ordinary composer.
//
// - THE LINES are the organisation's `say` light items, kept by the shared organisation engine
//   (/shared/org-engine.js, its chat part; the rules are /shared/org-chat.js): never a direct
//   message, never on any server. The engine runs here as on the Organisations and Calendar pages.
// - ANNOUNCEMENTS are signed entries of the log: the newest stands in a strip under the header, and
//   every one is in the timeline as a card marked Announcement. Someone holding `announce.post` sees
//   one more tick above the composer, "Post as an announcement": what they send is then signed as an
//   `announce` entry.
// - JOINING LATER: lines from before I joined are not here, and the conversation says so at the top.
// - THE MENU (the row's right-click): mute (the conversation mute, chat-notify.js), Open the
//   organisation, and how much the chat downloads (8c.3).
// - BLOCKING: a blocked person's lines are not drawn (addChatMessage); their announcements are
//   changes to the organisation and still show.
// - NOTICES: a line or news that arrived live (never a mailbox page's) is offered to the notification
//   rule as `org_line` or `org_news` (chat-notify.js onOrgNotice), the conversation `org:<id>`.
(function () {
  'use strict';
  const T = (k, v) => (window.i18n ? window.i18n.t(k, v) : k);
  const TN = (k, n, v) => (window.i18n ? window.i18n.tn(k, n, v) : k);
  // The newest lines a conversation draws (the desktop's SHOWN), the bytes one line takes as it
  // reaches a member (section 8c.2: padded to 16,384 and arriving as about 23 KB), and the days the
  // download line looks back over.
  const SHOWN = 400;
  const LINE_BYTES = 23000;
  const DOWNLOAD_DAYS = 7;

  const eng = () => window.HosOrgEngine || null;
  // My organisations here: [{id, name, unread}], by name; redrawn when the engine's copy changes.
  let rows = [];
  // Each organisation's fold by its log: the log only grows (org.merge appends), so a fold made at one
  // length stands until the length changes; a log read afresh (another tab keeps them) is folded again.
  const folds = new WeakMap();
  async function foldOf(E, logs, orgId) {
    const log = logs[orgId];
    if (!log) return null;
    const have = folds.get(log);
    if (have && have.len === log.length) return have.st;
    const st = await E.stateOf(logs, orgId);
    folds.set(log, { len: log.length, st });
    return st;
  }

  function esc(s) { return String(s == null ? '' : s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]); }
  function shownWord(w) { return w.private ? T('orgs.private_person') : (w.name || String(w.did || '').slice(0, 16)); }

  let refreshing = false;
  let again = false;
  async function refreshRows() {
    const E = eng();
    if (!E) return;
    if (refreshing) { again = true; return; }
    refreshing = true;
    try {
      const m = await E.me();
      const out = [];
      if (m) {
        const logs = (await E.logs(m.did)) || {};
        const { org } = await E.deps();
        for (const id of Object.keys(logs)) {
          const st = await foldOf(E, logs, id);
          if (st && org.memberOf(st, m.pub)) out.push({ id, name: st.name || id.slice(0, 8), unread: E.unread(id) });
        }
      }
      out.sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()) || (a.id < b.id ? -1 : 1));
      rows = out;
    } catch (e) {
      console.warn('[org chat] the rows:', e && e.message);
    } finally {
      refreshing = false;
    }
    if (typeof renderGroupList === 'function') renderGroupList();
    if (again) { again = false; refreshRows(); }
  }

  /** The Groups list's rows for my organisations (chat-social.js renderGroupList). */
  function orgChatRowsHtml() {
    const open = window.activeOrgChat;
    let html = '';
    for (const r of rows) {
      const active = !!(open && open.id === r.id);
      const dot = r.unread ? '<span class="org-unread-dot" aria-hidden="true" style="display:inline-block;width:6px;height:6px;border-radius:50%;background:var(--danger);margin-right:4px;vertical-align:middle;"></span>' : '';
      html += '<div class="channel-item' + (active ? ' active' : '') + '" data-org-chat="' + esc(r.id) + '" style="cursor:pointer;' + (r.unread ? 'font-weight:600;' : '') + '"'
        + ' data-i18n-tip="chat.org_row_hint" data-tip-desc="' + esc(T('chat.org_row_hint')) + '">'
        + '<span style="opacity:0.6">' + (typeof hosIcon === 'function' ? hosIcon('users', 16) : '') + ' </span>' + dot + esc(r.name)
        + (window.HosChatNotify ? HosChatNotify.orgMutedMarkHtml(r.id) : '')
        + '</div>';
    }
    return html;
  }

  /** Click opens the conversation; right-click its menu. */
  function wireOrgChatRows(container) {
    container.querySelectorAll('[data-org-chat]').forEach((el) => {
      el.onclick = () => openOrgChat(el.dataset.orgChat);
      el.oncontextmenu = (e) => { e.preventDefault(); openMenu(el, { x: e.clientX, y: e.clientY }, el.dataset.orgChat); };
    });
  }

  /** The conversation's menu: mute, Open the organisation, how much the chat downloads. */
  async function openMenu(anchor, at, orgId) {
    const E = eng();
    if (!E || !window.HosChatNotify) return;
    const r = rows.find((x) => x.id === orgId);
    const m = await E.me();
    const since = Date.now() - DOWNLOAD_DAYS * 86400000;
    const lines = await E.chatLines(orgId);
    const perDay = lines.filter((k) => k.got >= since && (!m || k.from !== m.did)).length / DOWNLOAD_DAYS;
    HosChatNotify.openOrgMenu(anchor, at, orgId, r ? r.name : '', (menu, item) => {
      item('chat.org_menu_open', 'chat.org_menu_open_hint', () => { location.href = '/orgs#' + encodeURIComponent(orgId); });
      const p = document.createElement('div');
      p.className = 'srv-mute-head';
      p.textContent = T('chat.org_menu_download', { mb: (perDay * LINE_BYTES / 1e6).toFixed(1), n: Math.round(perDay) });
      menu.appendChild(p);
    });
  }

  /** Open `orgId`'s conversation in this Chat (its Groups row, a notice, the Organisations page's
   *  Open the chat, which comes as /chat#org:<id>). */
  function openOrgChat(orgId) {
    if (!eng() || !orgId) return;
    if (typeof window.closeP2pGroup === 'function') window.closeP2pGroup();
    if (typeof clearReplyTarget === 'function') clearReplyTarget();
    if (typeof activeDmPartner !== 'undefined') { activeDmPartner = null; activeDmPartnerName = ''; }
    if (typeof activeGroupId !== 'undefined') { activeGroupId = null; activeGroupName = ''; }
    const r = rows.find((x) => x.id === orgId);
    window.activeOrgChat = { id: orgId, name: r ? r.name : '', shown: '', lineIds: new Map() };
    if (typeof syncChatAddress === 'function') syncChatAddress();
    if (typeof switchSidebarTab === 'function') switchSidebarTab('groups', true);
    if (typeof renderChannelList === 'function') renderChannelList();
    if (typeof renderDmList === 'function') renderDmList();
    if (typeof leaveRoomForPrivateView === 'function') leaveRoomForPrivateView();
    const msgsEl = document.getElementById('messages');
    if (msgsEl) { msgsEl.innerHTML = ''; msgsEl.dataset.ctx = 'group'; }
    const input = document.getElementById('msg-input');
    const sendBtn = document.getElementById('send-btn');
    if (input) { input.disabled = false; try { input.focus(); } catch (_e) { /* not focusable yet */ } }
    if (sendBtn) sendBtn.disabled = false;
    if (typeof updateAttachButton === 'function') updateAttachButton();
    if (typeof closeSidebars === 'function' && typeof isMobile === 'function' && isMobile()) closeSidebars();
    refreshRows();
    draw();
  }

  /** Leave the conversation (another channel, a DM, a group opened). */
  function closeOrgChat() {
    if (!window.activeOrgChat) return;
    if (typeof clearReplyTarget === 'function') clearReplyTarget();
    window.activeOrgChat = null;
    const x = document.getElementById('org-composer-extras');
    if (x) x.remove();
  }

  /** Draw the open conversation again when what it shows changed: header and strip, the line at the
   *  top, the lines and the announcements by date, the composer's tick and waiting line. */
  async function draw() {
    const ag = window.activeOrgChat;
    const E = eng();
    if (!ag || !E) return;
    const m = await E.me();
    if (!m) return;
    const { org, ch, blake3 } = await E.deps();
    const logs = (await E.logs(m.did)) || {};
    const st = await foldOf(E, logs, ag.id);
    const lines = (await E.chatLines(ag.id)).slice(-SHOWN);
    if (window.activeOrgChat !== ag) return;
    E.markSeen(ag.id);
    drawExtras(ag, st, m, org);
    const anns = st ? [...st.announcements.values()].filter((a) => !a.withdrawn) : [];
    const key = [lines.length, lines.length ? lines[lines.length - 1].line.id : '', anns.map((a) => a.id + a.at).join(), (logs[ag.id] || []).length, E.linesWaiting(ag.id)].join('|');
    if (key === ag.shown) return;
    ag.shown = key;
    ag.name = st ? st.name : ag.name;
    drawHeader(ag, st, (key) => shownWord(ch.writer(st, m.pub, org.didFor(key, blake3))));
    const msgsEl = document.getElementById('messages');
    if (!msgsEl) return;
    msgsEl.innerHTML = '';
    if (typeof resetMsgStripe === 'function') resetMsgStripe();
    if (!st) return;
    const mine = org.memberOf(st, m.pub);
    const joinedLater = mine && mine.joinedAt > st.foundedAt;
    if (typeof addSystemMessage === 'function') addSystemMessage(T(joinedLater ? 'chat.org_joined_later' : 'chat.org_start'));
    // Each writer's key by their id (a former member's from the log), for blocking and "mine".
    const keyOf = new Map([...st.members.values()].map((x) => [x.did, org.hex(x.key)]));
    for (const l of st.log) { const d = org.didFor(l.actor, blake3); if (!keyOf.has(d)) keyOf.set(d, org.hex(l.actor)); }
    const byId = new Map(lines.map((k) => [k.line.id, k]));
    const items = lines.map((k) => ({ at: k.line.ts, k })).concat(anns.map((a) => ({ at: a.firstAt || a.at, a })));
    items.sort((x, y) => x.at - y.at);
    ag.lineIds = new Map();
    for (const it of items) {
      if (it.a) { drawCard(msgsEl, it.a, shownWord(ch.writer(st, m.pub, org.didFor(it.a.by, blake3)))); continue; }
      const k = it.k;
      const fromKey = keyOf.get(k.from) || '';
      const p = k.line.re ? byId.get(k.line.re) : null;
      const replyTo = p ? { from: keyOf.get(p.from) || '', from_name: shownWord(ch.writer(st, m.pub, p.from)), content: p.line.text, timestamp: p.line.ts } : null;
      const el = typeof addChatMessage === 'function' ? addChatMessage(shownWord(ch.writer(st, m.pub, k.from)), k.line.text, k.line.ts, fromKey, true, false, replyTo, null, false, null, { privateRow: true }) : null;
      ag.lineIds.set(fromKey + '|' + k.line.ts, k.line.id);
      if (el && el.dataset) el.dataset.orgLine = k.line.id;
    }
  }

  /** Back, the organisation's name, who reads it; under them its newest announcement (`byName`
   *  names its author by their key). */
  function drawHeader(ag, st, byName) {
    const header = document.getElementById('channel-header');
    if (!header) return;
    header.style.display = 'block';
    header.innerHTML = '<button type="button" class="hos-button ghost ch-back" data-org-back data-i18n-tip="chat.org_back_hint" data-tip-desc="' + esc(T('chat.org_back_hint')) + '">' + esc(T('chat.org_back')) + '</button>'
      + '<span class="ch-name ch-group" data-org-name>' + esc(ag.name) + '</span>'
      + '<span class="ch-desc" data-i18n-tip="chat.org_sealed_hint" data-tip-desc="' + esc(T('chat.org_sealed_hint')) + '">' + esc(T('chat.org_sealed')) + '</span>';
    const newest = st ? [...st.announcements.values()].filter((a) => !a.withdrawn).sort((a, b) => (b.firstAt || 0) - (a.firstAt || 0) || (a.id < b.id ? 1 : -1))[0] : null;
    if (newest) {
      const strip = document.createElement('div');
      strip.className = 'org-strip';
      strip.style.cssText = 'margin-top:var(--space-xs);padding:var(--space-xs) var(--space-sm);border:1px solid var(--group-accent, var(--accent));border-radius:var(--radius-sm);background:var(--bg-card);';
      strip.innerHTML = '<strong style="font-size:0.7rem;color:var(--group-accent, var(--accent));">' + esc(T('chat.org_announcement')) + '</strong> '
        + '<span style="font-size:0.7rem;color:var(--text-muted);">' + esc(T('chat.org_announcement_by', { name: byName(newest.by), when: new Date(newest.firstAt || newest.at).toLocaleString() })) + '</span>'
        + '<div style="white-space:pre-wrap;">' + esc(firstLines(newest.text)) + '</div>';
      header.appendChild(strip);
    }
    const back = header.querySelector('[data-org-back]');
    if (back) back.onclick = () => { if (typeof switchChannel === 'function') switchChannel('global'); };
    const name = header.querySelector('[data-org-name]');
    if (name) name.oncontextmenu = (e) => { e.preventDefault(); openMenu(name, { x: e.clientX, y: e.clientY }, ag.id); };
  }

  /** The first lines of an announcement (three, at most 280 characters), cut with an ellipsis. */
  function firstLines(text) {
    const all = String(text || '').split('\n');
    let out = all.slice(0, 3).join('\n');
    const cut = all.length > 3 || [...out].length > 280;
    if ([...out].length > 280) out = [...out].slice(0, 280).join('');
    return cut ? out + '…' : out;
  }

  /** An announcement in the timeline: a card marked Announcement, its author and date, its words. */
  function drawCard(msgsEl, a, by) {
    const el = document.createElement('div');
    el.className = 'message system org-announcement';
    el.style.cssText = 'margin:var(--space-xs) var(--space-md);padding:var(--space-sm) var(--space-md);border:1px solid var(--group-accent, var(--accent));border-radius:var(--radius-sm);background:var(--bg-card);';
    el.innerHTML = '<div><strong style="font-size:0.75rem;color:var(--group-accent, var(--accent));">' + esc(T('chat.org_announcement')) + '</strong> '
      + '<span style="font-size:0.75rem;color:var(--text-muted);">' + esc(T('chat.org_announcement_by', { name: by, when: new Date(a.firstAt || a.at).toLocaleString() })) + '</span></div>'
      + '<div style="white-space:pre-wrap;">' + esc(a.text) + '</div>';
    if (typeof appendMessage === 'function') appendMessage(el); else msgsEl.appendChild(el);
  }

  /** Above the composer: the announcement tick (only for someone holding announce.post) and, when
   *  lines of mine wait, why (the day's allowance used up: they go when the server's day turns). */
  function drawExtras(ag, st, m, org) {
    const E = eng();
    const may = !!(st && org.can(st, m.pub, 'announce.post'));
    const waiting = E.linesWaiting(ag.id);
    let box = document.getElementById('org-composer-extras');
    if (!may && !waiting) { if (box) box.remove(); ag.tick = false; return; }
    const composer = document.getElementById('composer-box');
    if (!composer) return;
    if (!box) {
      box = document.createElement('div');
      box.id = 'org-composer-extras';
      box.style.cssText = 'display:flex;flex-wrap:wrap;gap:var(--space-sm);align-items:center;font-size:0.75rem;padding:0 var(--space-sm) var(--space-xs);';
      composer.parentNode.insertBefore(box, composer);
    }
    const held = E.door && E.door.today != null && E.door.budgetOut === E.door.today;
    box.innerHTML = (may ? '<label data-i18n-tip="chat.org_announce_tick_hint" data-tip-desc="' + esc(T('chat.org_announce_tick_hint')) + '"><input type="checkbox" data-org-tick data-i18n-tip="chat.org_announce_tick_hint" data-tip-desc="' + esc(T('chat.org_announce_tick_hint')) + '"> ' + esc(T('chat.org_announce_tick')) + '</label>' : '')
      + (waiting ? '<span style="color:' + (held ? 'var(--warning)' : 'var(--text-muted)') + ';">' + esc(TN(held ? 'chat.org_waiting_budget' : 'chat.org_waiting', waiting)) + '</span>' : '');
    const tick = box.querySelector('[data-org-tick]');
    if (tick) { tick.checked = !!ag.tick; tick.onchange = () => { ag.tick = tick.checked; }; }
    if (!may) ag.tick = false;
  }

  /** Send what was typed, to the organisation on screen or to `ag`, the one that was as Send was pressed
   *  (BUG-749): an announcement when the tick is on (a signed `announce` entry), else a line of the chat
   *  (a reply names the line it answers). True when it went. */
  async function sendToOrgChat(text, ag = window.activeOrgChat) {
    const E = eng();
    if (!ag || !E || !text) return false;
    try {
      if (ag.tick) {
        const id = [...crypto.getRandomValues(new Uint8Array(16))].map((b) => b.toString(16).padStart(2, '0')).join('');
        const r = await E.sign(ag.id, { act: 'announce', id, text, withdrawn: false });
        if (r && r.refused) { addNotice(T('chat.org_announce_refused', { why: T('orgs.refused.' + r.refused) }), 'red', 6); return false; }
        ag.tick = false;
        addNotice(T('chat.org_announced'), 'green', 4);
      } else {
        const rt = typeof replyTarget !== 'undefined' ? replyTarget : null;
        const re = rt ? ag.lineIds.get(rt.fromKey + '|' + rt.timestamp) || null : null;
        await E.sayLine(ag.id, text, re);
        if (typeof clearReplyTarget === 'function') clearReplyTarget();
      }
    } catch (e) {
      const why = (e && e.message) || '';
      addNotice(window.i18n && window.i18n.has(why) ? T(why) : T('chat.org_announce_refused', { why }), 'red', 6);
      return false;
    }
    draw();
    return true;
  }

  // ── The engine: started here as on the Organisations page (its own relay session), heard here ──
  function onEngine(ev) {
    if (!ev) return;
    if (ev.type === 'changed' || ev.type === 'stored') { refreshRows(); if (window.activeOrgChat) draw(); return; }
    if ((ev.type === 'lines' || ev.type === 'news') && ev.live && window.HosChatNotify) notice(ev);
  }
  async function notice(ev) {
    const E = eng();
    const m = await E.me();
    if (!m) return;
    const { ch, org, blake3 } = await E.deps();
    const logs = (await E.logs(m.did)) || {};
    const st = await foldOf(E, logs, ev.orgId);
    if (!st) return;
    const text = ev.type === 'lines' ? ev.lines[ev.lines.length - 1].line.text : ev.text;
    const focused = typeof windowFocused === 'undefined' ? !document.hidden : windowFocused;
    const open = !!(window.activeOrgChat && window.activeOrgChat.id === ev.orgId);
    HosChatNotify.onOrgNotice({
      kind: ev.type === 'lines' ? 'org_line' : 'org_news', conversation: 'org:' + ev.orgId, from_key: ev.from,
      sender: shownWord(ch.writer(st, m.pub, org.didFor(E.hexToBytes(ev.from), blake3))),
      room_name: st.name, text, on_screen: open && focused,
    }, focused, ('Notification' in window) && Notification.permission === 'granted');
  }

  // Leaving the conversation: another channel, a DM, a group (each wrapped, as chat-groups-p2p.js does).
  for (const name of ['switchChannel', 'openDmConversation', 'openGroup', 'openP2pGroup']) {
    const orig = name === 'openP2pGroup' ? window.openP2pGroup : (typeof window[name] === 'function' ? window[name] : null);
    if (typeof orig !== 'function') continue;
    const wrapped = function () { closeOrgChat(); return orig.apply(this, arguments); };
    if (name === 'openP2pGroup') window.openP2pGroup = wrapped;
    else if (name === 'switchChannel') switchChannel = wrapped; // eslint-disable-line no-global-assign
    else if (name === 'openDmConversation') openDmConversation = wrapped; // eslint-disable-line no-global-assign
    else openGroup = wrapped; // eslint-disable-line no-global-assign
  }
  // The composer sends to the open organisation's chat.
  if (typeof sendMessage === 'function') {
    const origSend = sendMessage;
    sendMessage = async function () { // eslint-disable-line no-global-assign
      const ag = window.activeOrgChat;
      if (!ag) return origSend.apply(this, arguments);
      const input = document.getElementById('msg-input');
      const text = input ? (input.value || '').trim() : '';
      if (!text) return;
      if (typeof takeTypedClaim === 'function' && takeTypedClaim(text)) { input.value = ''; return; }
      if (takeWebsiteCommand(text) || stopPrivateCommand(text)) return;
      if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(text)) return;
      input.disabled = true;
      try {
        if (await sendToOrgChat(text, ag) && input.value.trim() === text) { input.value = ''; input.style.height = 'auto'; }
      } finally {
        input.disabled = false;
        try { input.focus(); } catch (_e) { /* gone */ }
      }
    };
  }

  window.orgChatRowsHtml = orgChatRowsHtml;
  window.wireOrgChatRows = wireOrgChatRows;
  window.openOrgChat = openOrgChat;
  window.closeOrgChat = closeOrgChat;
  window.sendToOrgChat = sendToOrgChat;

  // Start the engine once this page has an identity; an address /chat#org:<id> opens that chat.
  async function begin() {
    const E = eng();
    if (!E) return;
    E.subscribe(onEngine);
    await E.start();
    await refreshRows();
    const m = /^#org:([0-9a-f]{64})$/.exec(location.hash || '');
    if (m) openOrgChat(m[1]);
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', begin); else begin();
})();
