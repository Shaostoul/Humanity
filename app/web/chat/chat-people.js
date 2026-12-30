/* chat-people.js: finding and adding people (2026-11-30; docs/design/chat-layout.md, "Finding and
 * adding people"; gap C6 of docs/design/mobile-pilot.md), the website's mirror of the desktop
 * app's chat/people.rs and its children (people/my_code.rs, card_actions.rs, group_invite.rs).
 *
 * A village may use the chat in place of services it distrusts; people who meet face to face must
 * find each other and connect in one or two taps, and an iPhone has only this website.
 *
 * - THE PEOPLE LIST (the room bar's People button at phone width, chat-phone.js): who is here
 *   first (the open group's members, the open conversation's other person, or who is online on
 *   this server now), then friends, then everyone else this server lists; each person once,
 *   yourself left out. A search by name at the top; each row a finger tall; a tap opens the
 *   person's card (chat-profile.js), where Add and Invite are.
 * - MY CODE (the list's top, and the Account menu at any width): a QR code and a link,
 *   https://<this server>/add#<code> (web/shared/add-link.js), that let someone add you; what the
 *   code reveals, said plainly; why there is no "new code"; who can reach you, one tap away.
 * - SCAN (2026-12-08, beside My code; the app's gui/scan/): the phone's camera reads someone's My
 *   code (chat-profile.js scanQrWithCamera, the browser's own BarcodeDetector) and the code goes
 *   where a pasted one goes (`pastedCode`, then `openCode`), never a second reader. A browser
 *   without a code reader, or a refused camera, says so and points at pasting the link.
 * - A LINK OPENED HERE: /chat#add=<code> (from the /add page's "Add in the website chat") opens
 *   the person's card once the server says whose code it is. Nothing is sent until Add is tapped.
 * - ADD AND INVITE ON THE CARD (chat-profile.js calls `followHtml`/`wireCard`): Add sends the
 *   contact request (chat-privacy.js sendContactRequest) to someone neither of you follows; Follow
 *   back and Unfollow are the sealed follow notices (chat-social.js setFollowLocal). The card's
 *   Follow sent `{type:"follow"}` frames the relay stopped reading when follows left it
 *   (2026-08-24), so it did nothing. Invite to a group or room, for a friend: a group's 7-day
 *   ticket sent sealed in your conversation as an invitation with Join (`parseInvite`), a room's
 *   link as words.
 *
 * Words by key (data/i18n/en.json chat.people.*, chat.my_code.*, chat.card.*, chat.invite.*),
 * every control with its hint; theme tokens only (people.css). Its rules are held by
 * scripts/tests/chat-people-web.test.js.
 */
(function (root) {
  'use strict';

  /** An invitation's marker, the same in both apps (people/group_invite.rs MARKER). */
  const INVITE_MARKER = '[[hum:group-invite:v1]]';
  /** The shortest typed text read as the start of a key (a name is matched at any length). */
  const KEY_START_LEAST = 8;

  /** Whether `row` is one the search `query` keeps: its name holds it in any case, or it is the
   *  start of its key (eight hex characters or more). An empty query keeps everyone. */
  function matches(row, query) {
    const q = String(query == null ? '' : query).trim();
    if (!q) return true;
    const lower = q.toLowerCase();
    if (String(row.name || '').toLowerCase().indexOf(lower) !== -1) return true;
    return q.length >= KEY_START_LEAST && /^[0-9a-fA-F]+$/.test(q) && String(row.key || '').toLowerCase().indexOf(lower) === 0;
  }

  /** The list as shown for `query`, in its order: here, friends, everyone else; each person once (the first part
   *  that holds them), `me` left out, online first and then by name within a part. The server has searched its
   *  own list (chat-members.js listed); the friends and the open conversation are searched here.
   *  opts: { listed: [{id, name, public_key, online}], friends: [key], me, here: {kind:'group', keys} |
   *  {kind:'dm', key} | {kind:'online'}, personOf(key) -> {name, online} | null, idOf(key) }.
   *  Each row: {section, id, name, key, online}; `key` is '' while this page does not have it. */
  function rows(opts, query) {
    const others = opts.listed.map((u) => ({ section: 'others', id: u.id, name: u.name, key: u.public_key || '', online: !!u.online }));
    const people = (section, keys) => (keys || []).filter(Boolean).map((key) => {
      const p = opts.personOf(key) || {};
      return { section, id: opts.idOf(key), name: p.name || String(key).slice(0, 8), key, online: !!p.online };
    }).filter((r) => matches(r, query));
    const here = opts.here || { kind: 'online' };
    const first = here.kind === 'group' ? people('here', here.keys)
      : here.kind === 'dm' ? people('here', [here.key])
        : others.filter((r) => r.online).map((r) => ({ ...r, section: 'here' }));
    const out = [];
    const placed = new Set(['', opts.me ? opts.idOf(opts.me) : '']);
    for (const part of [first, people('friends', opts.friends), others]) {
      const kept = part.filter((r) => !placed.has(r.id) && placed.add(r.id));
      kept.sort((a, b) => (b.online - a.online) || a.name.toLowerCase().localeCompare(b.name.toLowerCase()));
      out.push(...kept);
    }
    return out;
  }

  /** The message that carries a group's invite `ticket`. */
  function inviteText(ticket) {
    return INVITE_MARKER + String(ticket).trim();
  }

  /** The invitation `text` carries ({ticket, groupId, groupName}), or null. The ticket is
   *  base64url of {v, g, n, i, s} (net/api_v2.rs encode_invite_ticket, pq-object.js). */
  function parseInvite(text) {
    const s = String(text == null ? '' : text);
    if (s.indexOf(INVITE_MARKER) !== 0) return null;
    const ticket = s.slice(INVITE_MARKER.length).trim();
    if (!ticket || !/^[A-Za-z0-9_-]+$/.test(ticket)) return null;
    let t = null;
    try {
      const b64 = ticket.replace(/-/g, '+').replace(/_/g, '/');
      const bin = typeof atob === 'function' ? atob(b64) : Buffer.from(b64, 'base64').toString('binary');
      const bytes = Uint8Array.from(bin, (c) => c.charCodeAt(0));
      t = JSON.parse(new TextDecoder().decode(bytes));
    } catch (e) { return null; }
    if (!t || typeof t.g !== 'string' || typeof t.i !== 'string' || typeof t.s !== 'string') return null;
    return { ticket, groupId: t.g, groupName: typeof t.n === 'string' ? t.n : '' };
  }

  /** How you stand with someone, for the card's relationship button: 'me', 'following',
   *  'follows_you', 'asked' or 'stranger'. */
  function standing(s) {
    if (s.me) return 'me';
    if (s.following) return 'following';
    if (s.followsYou) return 'follows_you';
    return s.asked ? 'asked' : 'stranger';
  }

  const pure = { INVITE_MARKER, KEY_START_LEAST, matches, rows, inviteText, parseInvite, standing };
  if (typeof module === 'object' && module && module.exports) {
    module.exports = pure;
    return;
  }

  const doc = root.document;
  const T = (k, v) => (root.i18n && root.i18n.t ? root.i18n.t(k, v) : k);
  const fn = (name) => (typeof root[name] === 'function' ? root[name] : null);
  /* Other classic scripts' top-level bindings: a `let` there is not on window, but every classic
     script shares one global scope, so each is read by its own name (never eval: the site's CSP). */
  /* global myKey, myName, activeDmPartner, myFollowers, peerData, ws, channelList */
  const globals = {
    myKey: () => (typeof myKey !== 'undefined' ? myKey : undefined),
    myName: () => (typeof myName !== 'undefined' ? myName : undefined),
    activeDmPartner: () => (typeof activeDmPartner !== 'undefined' ? activeDmPartner : undefined),
    myFollowers: () => (typeof myFollowers !== 'undefined' ? myFollowers : undefined),
    peerData: () => (typeof peerData !== 'undefined' ? peerData : undefined),
    ws: () => (typeof ws !== 'undefined' ? ws : undefined),
    channelList: () => (typeof channelList !== 'undefined' ? channelList : undefined),
  };
  const read = (name, fallback) => {
    try {
      const v = globals[name]();
      return v === undefined || v === null ? fallback : v;
    } catch (e) { return fallback; }
  };

  /** Text made safe inside markup and its attributes. */
  function esc(v) {
    return String(v == null ? '' : v).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;');
  }

  /** Where the /add page leaves a code while its visitor chooses a name (web/pages/add-app.js). */
  const PENDING = 'humanity_pending_add';

  /** Requests sent from a card this visit (the server's answer settles them, chat-privacy.js). */
  const asked = new Set();
  /** Cards opened from a code: the card says what Add will do. */
  const fromCode = new Set();

  /** A button with its words and its hint, by key. */
  function button(words, hintKey, cls, act) {
    const b = doc.createElement('button');
    b.type = 'button';
    b.className = cls;
    b.textContent = words;
    const hint = T(hintKey);
    b.setAttribute('data-tip-desc', hint);
    b.title = hint;
    b.addEventListener('click', (e) => { e.stopPropagation(); act(e); });
    return b;
  }

  function el(tag, cls, text) {
    const e = doc.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.textContent = text;
    return e;
  }

  // ── The People list ─────────────────────────────────────────────────────────

  let query = '';

  function hereNow() {
    const group = root.activeP2pGroup;
    if (group && group.id) {
      const g = (root._p2pGroups || []).find((x) => x && x.group_id === group.id);
      return { kind: 'group', keys: g && Array.isArray(g.members) ? g.members : [], name: group.name || (g && g.name) || '' };
    }
    const dm = read('activeDmPartner', null);
    if (dm) return { kind: 'dm', key: dm };
    return { kind: 'online' };
  }

  function listOpts() {
    const members = root.hosMembers;
    const isFriend = fn('isFriend');
    const me = read('myKey', '');
    const known = new Map((members ? members.known() : []).map((r) => [r.public_key, r]));
    const friends = [...known.keys()].filter((k) => k !== me && isFriend && isFriend(k));
    return { listed: members ? members.listed(query) : [], friends, me, here: hereNow(), personOf: (k) => known.get(k) || null, idOf: (k) => members.idOf(k) };
  }

  function standingWords(key) {
    if (!key) return '';
    if (fn('isBlockedKey') && root.isBlockedKey(key)) return T('chat.people.blocked');
    const following = fn('isFollowing') ? root.isFollowing(key) : false;
    const followers = read('myFollowers', null);
    const followsYou = !!(followers && followers.has(key));
    if (following && followsYou) return T('chat.people.friend');
    if (following) return T('chat.people.you_follow');
    if (followsYou) return T('chat.people.follows_you');
    return '';
  }

  function renderPeople() {
    const list = doc.getElementById('people-list');
    if (!list) return;
    list.textContent = '';
    const members = root.hosMembers;
    const opts = listOpts();
    const shown = rows(opts, query);
    const more = !!members && members.more();
    if (!shown.length) {
      const ws = read('ws', null);
      const words = members && members.waiting(query) ? T('common.loading')
        : members && members.howMany().total > 1 ? T('chat.people.no_match', { query: query.trim() })
          : (ws && ws.readyState === 1 ? T('chat.people.none_listed') : T('chat.people.not_connected'));
      list.appendChild(el('p', 'people-empty', words));
      return;
    }
    const server = String(root.location ? root.location.host : '');
    const labels = {
      here: opts.here.kind === 'group' ? T('chat.people.here_group', { group: opts.here.name }) : opts.here.kind === 'dm' ? T('chat.people.here_conversation') : T('chat.people.here_online'),
      friends: T('chat.people.friends'),
      others: T('chat.people.others', { server }),
    };
    for (const section of ['here', 'friends', 'others']) {
      const part = shown.filter((r) => r.section === section);
      if (!part.length) continue;
      // While the server has more of its list than is here, a part that may go on says "100+".
      const goesOn = section === 'others' || (section === 'here' && opts.here.kind === 'online' && !shown.some((r) => r.section === 'others' && !r.online));
      list.appendChild(el('h3', 'people-section', T('chat.people.section', { name: labels[section], count: part.length + (goesOn && more ? '+' : '') })));
      for (const r of part) {
        const b = button('', 'chat.people.row_hint', 'people-row', () => {
          // The list has no whole keys: for somebody this page has not come across, the server is asked for it.
          Promise.resolve(r.key || members.keyOf(r.id)).then((key) => { if (key && fn('requestViewProfile')) root.requestViewProfile(r.name, key); });
        });
        b.setAttribute('aria-label', r.name);
        const dot = el('span', 'people-dot ' + (r.online ? 'online' : 'offline'));
        const words = el('span', 'people-words');
        words.appendChild(el('span', 'people-name', r.name));
        const under = standingWords(r.key);
        if (under) words.appendChild(el('span', 'people-standing', under));
        b.appendChild(dot);
        b.appendChild(words);
        list.appendChild(b);
      }
    }
    if (more) list.appendChild(el('div', 'members-end'));
    if (members) members.endDrawn(list, more ? list.lastChild : null);
  }

  /** The search the People list is on the screen with, or null while it is not. */
  function shownWith() {
    const sheet = doc.getElementById('people-sheet');
    return sheet && !sheet.hidden ? query : null;
  }

  /** Who is here changed: the list, while it is open, is drawn again. */
  function redraw() {
    if (shownWith() !== null) renderPeople();
  }

  function buildSheet() {
    let sheet = doc.getElementById('people-sheet');
    if (sheet) return sheet;
    sheet = el('div', 'people-sheet');
    sheet.id = 'people-sheet';
    sheet.hidden = true;
    sheet.setAttribute('role', 'dialog');
    sheet.setAttribute('aria-label', T('chat.phone.people'));
    const top = el('div', 'people-top');
    top.appendChild(button(T('chat.phone.close'), 'chat.people.close_hint', 'people-btn', closePeopleSheet));
    const search = doc.createElement('input');
    search.type = 'search';
    search.id = 'people-search';
    search.className = 'people-search';
    search.placeholder = T('chat.people.search_placeholder');
    search.setAttribute('aria-label', T('chat.people.search_placeholder'));
    search.setAttribute('data-tip-desc', T('chat.people.search_hint'));
    search.title = T('chat.people.search_hint');
    // Someone's link (or code) pasted in, received in another app: Open this code opens their card.
    const openIt = button(T('chat.people.open_code'), 'chat.people.open_code_hint', 'people-btn people-btn-primary people-open-code', () => {
      const code = pastedCode(search.value);
      if (code) openCode(code);
    });
    openIt.hidden = true;
    search.addEventListener('input', () => {
      query = search.value;
      openIt.hidden = !pastedCode(query);
      if (root.hosMembers) root.hosMembers.pump();
      renderPeople();
    });
    const list = el('div', 'people-list');
    list.id = 'people-list';
    // Close, the search and My code in one row on a wide screen (a turned phone: the keyboard leaves
    // it little height); on a narrow one the search takes its own line under the two (people.css).
    top.appendChild(search);
    top.appendChild(openIt);
    top.appendChild(button(T('chat.people.my_code'), 'chat.people.my_code_hint', 'people-btn people-btn-primary', openMyCode));
    top.appendChild(button(T('scan.button'), 'scan.button_hint', 'people-btn people-btn-primary', scanCode));
    sheet.appendChild(top);
    sheet.appendChild(list);
    const host = doc.getElementById('chat-area');
    if (!host) sheet.classList.add('people-sheet-fixed');
    (host || doc.body).appendChild(sheet);
    return sheet;
  }

  /** The code in what was typed in the search, when it is someone's add link or a bare code. */
  function pastedCode(q) {
    const links = root.HosAddLink;
    if (!links) return '';
    const parsed = links.parse(String(q || '').trim());
    return parsed ? parsed.code : links.codeOfHash(String(q || '').trim());
  }

  /** Why a scanned `text` is not someone's code (an i18n key), or null when it is. Someone's
   *  device-link code is a whole account: never opened here (the app's gui/scan/ says the same). */
  function scanCheck(text) {
    if (pastedCode(text)) return null;
    return /[#&]devicelink=/.test(String(text || '')) ? 'scan.wrong_device_link' : 'links.refused';
  }

  /** Scan someone's My code with the camera: what it reads opens as a pasted code does. */
  function scanCode() {
    const scan = fn('scanQrWithCamera');
    if (!scan || !('BarcodeDetector' in root) || !(root.navigator && root.navigator.mediaDevices)) {
      if (fn('addNotice')) root.addNotice(T('scan.web_unsupported'), 'red', 10);
      return;
    }
    scan((text) => {
      const code = pastedCode(text);
      if (code) openCode(code);
    }, { how: 'scan.how_add', unsupported: 'scan.web_unsupported', denied: 'scan.web_denied', check: scanCheck });
  }

  function openPeopleSheet() {
    const sheet = buildSheet();
    sheet.hidden = false;
    if (root.hosMembers) root.hosMembers.pump();
    renderPeople();
  }

  function closePeopleSheet() {
    const sheet = doc.getElementById('people-sheet');
    if (sheet) sheet.hidden = true;
  }

  // ── My code ─────────────────────────────────────────────────────────────────

  /** My link on this server, and whether this server can be reached from another network. */
  function myLink() {
    const links = root.HosAddLink;
    const origin = root.location ? root.location.origin : '';
    const link = links && root.HosBlake3 ? links.link(origin, read('myKey', ''), root.HosBlake3.hash) : '';
    const chatLinks = root.HosChatLinks;
    const pub = chatLinks ? chatLinks.isPublicHost(root.location ? root.location.host : '') : true;
    return { link, pub };
  }

  /** Draw `text` as a QR code on `canvas`: black on white with the standard 4-module quiet zone
   *  (a QR must be high-contrast to scan, whatever the theme), 8 pixels a module, sized by CSS. */
  function drawQr(canvas, text) {
    if (typeof root.qrcode !== 'function') return false;
    try {
      const qr = root.qrcode(0, 'M');
      qr.addData(text);
      qr.make();
      const n = qr.getModuleCount();
      const cell = 8;
      const side = (n + 8) * cell;
      canvas.width = side;
      canvas.height = side;
      const ctx = canvas.getContext('2d');
      ctx.fillStyle = '#fff'; // theme-exempt: a QR code is black on white in every theme
      ctx.fillRect(0, 0, side, side);
      ctx.fillStyle = '#000'; // theme-exempt: a QR code is black on white in every theme
      for (let r = 0; r < n; r++) {
        for (let c = 0; c < n; c++) if (qr.isDark(r, c)) ctx.fillRect((c + 4) * cell, (r + 4) * cell, cell, cell);
      }
      return true;
    } catch (e) { return false; }
  }

  function openMyCode() {
    let sheet = doc.getElementById('my-code-sheet');
    if (sheet) sheet.remove();
    sheet = el('div', 'my-code-sheet');
    sheet.id = 'my-code-sheet';
    sheet.setAttribute('role', 'dialog');
    sheet.setAttribute('aria-label', T('chat.my_code.title'));
    const box = el('div', 'my-code-box');
    const name = String(read('myName', '') || '').trim();
    box.appendChild(el('h3', 'my-code-name', name || T('chat.my_code.no_name')));
    const { link, pub } = myLink();
    if (!link) {
      box.appendChild(el('p', 'my-code-words', T('chat.my_code.no_link')));
    } else {
      box.appendChild(el('p', 'my-code-words', T('chat.my_code.how')));
      const canvas = doc.createElement('canvas');
      canvas.className = 'my-code-qr';
      canvas.setAttribute('role', 'img');
      canvas.setAttribute('aria-label', T('chat.my_code.qr_label'));
      if (drawQr(canvas, link)) box.appendChild(canvas);
      box.appendChild(el('p', 'my-code-link', link));
      box.appendChild(button(T('chat.my_code.copy'), 'chat.my_code.copy_hint', 'people-btn people-btn-primary people-btn-wide', () => {
        const done = () => { if (fn('addNotice')) root.addNotice(pub ? T('chat.my_code.copied') : T('chat.my_code.copied_private', { link }), 'green', 4); };
        if (root.navigator && root.navigator.clipboard) root.navigator.clipboard.writeText(link).then(done, () => {});
      }));
      if (!pub) box.appendChild(el('p', 'my-code-warn', T('chat.my_code.not_public')));
    }
    box.appendChild(el('p', 'my-code-note', T('chat.my_code.reveals')));
    box.appendChild(el('p', 'my-code-note', T('chat.my_code.no_new_code')));
    box.appendChild(button(T('chat.my_code.who_can_reach'), 'chat.my_code.who_can_reach_hint', 'people-btn people-btn-wide', () => {
      sheet.remove();
      if (fn('openSafetyPanel')) root.openSafetyPanel();
    }));
    box.appendChild(button(T('common.close'), 'chat.my_code.close_hint', 'people-btn people-btn-wide', () => sheet.remove()));
    sheet.appendChild(box);
    sheet.addEventListener('click', (e) => { if (e.target === sheet) sheet.remove(); });
    doc.body.appendChild(sheet);
  }

  // ── A link opened here: /chat#add=<code> ────────────────────────────────────

  async function openCode(code) {
    const links = root.HosAddLink;
    if (!links || !links.isCode(code)) return;
    const me = read('myKey', '');
    if (root.HosBlake3 && links.codeOfKey(me, root.HosBlake3.hash) === code) { openMyCode(); return; }
    // Someone this page already knows (a code is their id in the list), else the server's word for whose it is.
    const found = root.hosMembers ? root.hosMembers.known().find((r) => r.id === code) : null;
    let key = found ? found.public_key : '';
    let name = found ? found.name : '';
    if (!key) {
      try {
        const r = await fetch('/api/v2/did/' + encodeURIComponent(links.didOf(code)));
        if (r.status === 404) throw new Error(T('chat.add_link.not_here'));
        if (!r.ok) throw new Error(T('chat.add_link.failed'));
        key = links.keyOfResolution(await r.json());
        // The key is held to the code: a server cannot answer for a code with someone else's key.
        if (!key || !root.HosBlake3 || links.codeOfKey(key, root.HosBlake3.hash) !== code) throw new Error(T('chat.add_link.failed'));
        const m = await fetch('/api/members/' + key).then((x) => (x.ok ? x.json() : {})).catch(() => ({}));
        name = (m && m.name) || '';
      } catch (e) {
        if (fn('addNotice')) root.addNotice(T('chat.add_link.not_opened', { why: e.message }), 'red', 8);
        return;
      }
    }
    fromCode.add(key);
    if (fn('requestViewProfile')) root.requestViewProfile(name, key);
  }

  /** The address's `#add=<code>`, opened once the identity is ready, then taken out of the address
   *  (replaced, so Back does not open it again). */
  function takeAddHash() {
    const links = root.HosAddLink;
    const hash = root.location ? root.location.hash : '';
    // A code left by the /add page for a visitor who first chose a name (web/pages/add-app.js).
    let pending = '';
    try { pending = root.localStorage ? root.localStorage.getItem(PENDING) || '' : ''; } catch (e) { pending = ''; }
    if (!links || (hash.indexOf('#add=') !== 0 && !pending)) return;
    if (!read('myKey', '')) { setTimeout(takeAddHash, 500); return; }
    let code = '';
    if (hash.indexOf('#add=') === 0) {
      code = links.codeOfHash(hash);
      try { root.history.replaceState(null, '', root.location.pathname + root.location.search); } catch (e) { /* no history */ }
    } else {
      code = links.isCode(pending) ? pending : '';
    }
    try { if (pending) root.localStorage.removeItem(PENDING); } catch (e) { /* no storage */ }
    if (code) openCode(code);
  }

  // ── The card: Add, Follow back, Unfollow; Invite ───────────────────────────

  function standingOf(key) {
    const followers = read('myFollowers', null);
    const inFlight = fn('passPutInFlight') ? root.passPutInFlight(key) : false;
    return standing({
      me: key === read('myKey', ''),
      following: fn('isFollowing') ? root.isFollowing(key) : false,
      followsYou: !!(followers && followers.has(key)),
      asked: asked.has(key) || inFlight,
    });
  }

  /** The card's relationship button and note, as HTML with ids `wireCard` binds. Nobody blocked is
   *  added or followed back before Unblock (the desktop's card_actions.rs draw_follow). */
  function followHtml(key, name) {
    const s = standingOf(key);
    if (s === 'me') return '';
    const words = { following: 'chat.card.unfollow', follows_you: 'chat.card.follow_back', asked: 'chat.card.request_sent_button', stranger: 'chat.card.add' }[s];
    const hint = { following: 'chat.card.unfollow_hint', follows_you: 'chat.card.follow_back_hint', asked: 'chat.card.request_sent_hint', stranger: 'chat.card.add_hint' }[s];
    let html = '<button id="profile-follow-btn" class="people-btn people-btn-primary" type="button" data-standing="' + s + '"'
      + (s === 'asked' || (s !== 'following' && fn('isBlockedKey') && root.isBlockedKey(key)) ? ' disabled' : '') + ' data-tip-desc="' + esc(T(hint)) + '" title="' + esc(T(hint)) + '">' + esc(T(words)) + '</button>';
    if (s === 'stranger' && fromCode.has(key)) html += '<p id="profile-add-note" class="people-note">' + esc(T('chat.card.from_code', { name })) + '</p>';
    else html += '<p id="profile-add-note" class="people-note" hidden></p>';
    if (s === 'following' && followers(key)) {
      html += '<button id="profile-invite-btn" class="people-btn" type="button" data-tip-desc="' + esc(T('chat.card.invite_hint')) + '" title="' + esc(T('chat.card.invite_hint')) + '">' + esc(T('chat.card.invite')) + '</button>'
        + '<div id="profile-invite-list" class="people-invite-list" hidden></div>';
    }
    return html;
  }

  function followers(key) {
    const f = read('myFollowers', null);
    return !!(f && f.has(key));
  }

  /** Bind the card's buttons (after its HTML is in the page). */
  function wireCard(key, name) {
    const btn = doc.getElementById('profile-follow-btn');
    const note = doc.getElementById('profile-add-note');
    if (btn) btn.addEventListener('click', async () => {
      const s = btn.getAttribute('data-standing');
      if (s === 'following') { if (fn('setFollowLocal')) await root.setFollowLocal(key, false); }
      else if (s === 'follows_you') { if (fn('setFollowLocal')) await root.setFollowLocal(key, true); }
      else if (s === 'stranger' && fn('sendContactRequest')) {
        // The request goes only now, on this tap.
        const sent = await root.sendContactRequest(key);
        if (sent) {
          asked.add(key);
          btn.textContent = T('chat.card.request_sent_button');
          btn.disabled = true;
          if (note) { note.textContent = T('chat.card.request_sent'); note.hidden = false; }
          return;
        }
      }
      if (fn('closeViewProfileOverlay')) root.closeViewProfileOverlay();
    });
    const inv = doc.getElementById('profile-invite-btn');
    const list = doc.getElementById('profile-invite-list');
    if (inv && list) inv.addEventListener('click', () => {
      list.hidden = !list.hidden;
      if (!list.hidden) fillInvites(list, key, name);
    });
  }

  function fillInvites(list, key, name) {
    list.textContent = '';
    const groups = (root._p2pGroups || []).filter((g) => g && g.group_id);
    const rooms = (read('channelList', null) || []).filter((c) => c && c.id);
    if (!groups.length && !rooms.length) { list.appendChild(el('p', 'people-note', T('chat.card.invite_none'))); return; }
    if (groups.length) list.appendChild(el('p', 'people-note', T('chat.card.invite_groups')));
    for (const g of groups) {
      list.appendChild(button(g.name || g.group_id.slice(0, 8), 'chat.card.invite_group_hint', 'people-btn people-btn-wide', async () => {
        if (!fn('createP2pInvite')) return;
        const ticket = await root.createP2pInvite(g.group_id, g.name || '');
        if (ticket) await sendInConversation(key, name, inviteText(ticket));
      }));
    }
    if (rooms.length) list.appendChild(el('p', 'people-note', T('chat.card.invite_rooms')));
    for (const c of rooms) {
      list.appendChild(button('# ' + c.id, 'chat.card.invite_room_hint', 'people-btn people-btn-wide', async () => {
        const link = root.HosChatLinks ? root.HosChatLinks.link(root.location.origin, c.id) : '';
        if (link) await sendInConversation(key, name, T('chat.card.invite_room_text', { room: c.id, link }));
      }));
    }
  }

  /** Open the conversation with `key` and send `text` there, as typed words would go. */
  async function sendInConversation(key, name, text) {
    if (fn('closeViewProfileOverlay')) root.closeViewProfileOverlay();
    if (fn('openDmConversation')) await root.openDmConversation(key, name);
    if (fn('sendComposedContent')) await root.sendComposedContent(text);
  }

  // ── An invitation in a conversation ─────────────────────────────────────────

  /** The invitation's card as HTML: the group's name and Join (never the ticket); my own copy
   *  says I invited them. */
  function inviteHtml(inv, fromKey) {
    const mine = fromKey === read('myKey', '');
    const group = inv.groupName.trim() || T('chat.invite.unnamed');
    const joined = (root._p2pGroups || []).some((g) => g && g.group_id === inv.groupId);
    const peers = read('peerData', {}) || {};
    const who = (peers[fromKey] && peers[fromKey].display_name) || String(fromKey || '').slice(0, 8);
    let html = '<div class="people-invite"><p>' + esc(mine ? T('chat.invite.sent', { group }) : T('chat.invite.received', { name: who, group })) + '</p>';
    if (!mine) {
      html += joined ? '<p class="people-note">' + esc(T('chat.invite.joined')) + '</p>'
        : '<button class="people-btn people-btn-primary people-invite-join" type="button" data-tip-desc="' + esc(T('chat.invite.join_hint')) + '" title="' + esc(T('chat.invite.join_hint')) + '">' + esc(T('chat.invite.join')) + '</button>';
    }
    return html + '</div>';
  }

  /** Bind an invitation's Join inside the message element `msgEl`: it joins only on this tap. */
  function wireInvite(msgEl, inv) {
    const join = msgEl.querySelector('.people-invite-join');
    if (join) join.addEventListener('click', async () => {
      join.disabled = true;
      if (fn('joinP2pGroupByTicket')) await root.joinP2pGroupByTicket(inv.ticket);
    });
  }

  root.hosPeople = { ...pure, shownWith, redraw, openPeopleSheet, closePeopleSheet, openMyCode, openCode, scanCode, followHtml, wireCard, inviteHtml, wireInvite };
  root.openPeopleSheet = openPeopleSheet;
  root.openMyCode = openMyCode;
  root.scanCode = scanCode;
  if (doc.readyState === 'loading') doc.addEventListener('DOMContentLoaded', takeAddHash);
  else takeAddHash();
  root.addEventListener('hashchange', takeAddHash);
})(typeof globalThis !== 'undefined' ? globalThis : this);
