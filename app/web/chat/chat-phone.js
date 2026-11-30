/* chat-phone.js: the chat page on a phone (2026-11-27; docs/design/chat-layout.md, "The phone
 * layout"), the website's mirror of the desktop app's chat/phone.rs and chat/phone_header.rs.
 *
 * The operator, 2026-11-27: "We still want to work on the phone since we need it to be usable to
 * have people test it for us." On his phone the rows above the messages took about a quarter of
 * the screen. Under the chat's phone width (640 px, the media queries of layout.css, sidebar.css
 * and inputs.css; phone.css holds this layout's rules) the page shows ONE compact row above the
 * messages, as the desktop app does on a phone:
 *
 *   [Rooms arrow]  server / # room            [room menu]
 *                  the room's description, cut short
 *
 * The page's own header row (the rooms button, the title, search, sounds, people, account) and the
 * server strip fold into it: the arrow opens the rooms list, the title opens "About this room",
 * and the menu holds the room header's own buttons (Copy link; a conversation's Back, Report and
 * Block; a group's Copy invite ticket), Switch server, About this room, the notification sounds
 * and the account; the People button beside the menu opens the People list (chat-people.js).
 * Under the box you type in, which takes the bar's whole width, one
 * row holds Attach, the message tools (search, the pins, the commands) and Send.
 *
 * The room header (#channel-header) is still drawn by its own code (app.js, chat-dms.js,
 * chat-groups-p2p.js); this file reads it, so every kind of conversation keeps its words and its
 * buttons without a second renderer. Words by key (data/i18n/en.json, chat.phone.*), each control
 * with its hint. Its rules are held by scripts/tests/chat-phone-web.test.js.
 */
(function (root) {
  'use strict';

  /** The chat's phone width, in CSS pixels (the media queries above). */
  const PHONE_MAX_PX = 640;

  /** The title line: "server / # room" for a room, a conversation's own name ("DM: Ada", a
   *  group's name) as it is, the server alone when nothing is open. */
  function phoneTitle(server, name) {
    const s = String(server || '').trim();
    const n = String(name || '').replace(/\s+/g, ' ').trim();
    if (!n) return s;
    if (!s || !n.startsWith('#')) return n;
    return s + ' / ' + n;
  }

  /** The room menu's own items, after the room header's buttons: [id, words key, hint key]. */
  const ROOM_ITEMS = [
    ['switch', 'chat.phone.switch_server', 'chat.phone.switch_server_hint'],
    ['info', 'chat.phone.room_info', 'chat.phone.room_info_hint'],
    ['sounds', 'chat.phone.sounds', 'chat.phone.sounds_hint'],
    ['account', 'chat.phone.account', 'chat.phone.account_hint'],
  ];

  /** The message tools under the box (the desktop app's tools menu, plus the website's command
   *  palette): [id, words key, hint key]. */
  const TOOL_ITEMS = [
    ['search', 'chat.phone.search', 'chat.phone.search_hint'],
    ['pins', 'chat.phone.pins', 'chat.phone.pins_hint'],
    ['commands', 'chat.phone.commands', 'chat.phone.commands_hint'],
    ['palette', 'chat.phone.palette', 'chat.phone.palette_hint'],
  ];

  if (typeof module === 'object' && module && module.exports) {
    module.exports = { PHONE_MAX_PX, phoneTitle, ROOM_ITEMS, TOOL_ITEMS };
    return;
  }

  const doc = root.document;
  const T = (k) => (root.i18n && root.i18n.t ? root.i18n.t(k) : k);
  const call = (name, ...args) => { if (typeof root[name] === 'function') root[name](...args); };

  /** The server's label as the strip shows it: its own name, else its host. */
  function serverLabel() {
    const name = doc.querySelector('#hos-server-strip .hos-strip-name');
    const host = doc.querySelector('#hos-server-strip .hos-strip-host');
    const n = name ? name.textContent.trim() : '';
    return n || (host ? host.textContent.trim() : String(root.location ? root.location.host : ''));
  }

  /** A menu item: a button with its words and its hint, by key. */
  function item(words, hint, act) {
    const b = doc.createElement('button');
    b.type = 'button';
    b.className = 'phone-menu-item';
    b.setAttribute('role', 'menuitem');
    b.textContent = words;
    if (hint) {
      b.setAttribute('data-tip-desc', hint);
      b.title = hint;
    }
    b.addEventListener('click', (e) => {
      e.stopPropagation();
      closeMenus();
      act();
    });
    return b;
  }

  const menus = [];
  function closeMenus() {
    for (const m of menus) {
      m.list.hidden = true;
      m.button.setAttribute('aria-expanded', 'false');
    }
  }

  /** A menu button and its list, the list filled by `fill` each time it opens. */
  function menu(button, list, fill) {
    menus.push({ button, list });
    button.addEventListener('click', (e) => {
      e.stopPropagation();
      const open = list.hidden;
      closeMenus();
      if (!open) return;
      list.replaceChildren(...fill());
      list.hidden = false;
      button.setAttribute('aria-expanded', 'true');
    });
  }

  /** "About this room": the room's whole description, its server and who can read and post. */
  function showInfo() {
    let box = doc.getElementById('room-info');
    if (!box) {
      box = doc.createElement('div');
      box.id = 'room-info';
      box.setAttribute('role', 'dialog');
      box.setAttribute('aria-modal', 'false');
      doc.body.appendChild(box);
    }
    const header = doc.getElementById('channel-header');
    const name = header && header.querySelector('.ch-name');
    const desc = header && header.querySelector('.ch-desc');
    const who = doc.getElementById('chat-audience');
    const part = (tag, cls, text) => { const e = doc.createElement(tag); e.className = cls; e.textContent = text; return e; };
    const close = doc.createElement('button');
    close.type = 'button';
    close.className = 'room-info-close';
    close.textContent = T('common.close');
    close.title = T('chat.phone.info_close_hint');
    close.setAttribute('data-tip-desc', T('chat.phone.info_close_hint'));
    close.addEventListener('click', () => { box.hidden = true; });
    box.setAttribute('aria-label', name ? name.textContent.trim() : T('chat.phone.room_info'));
    box.replaceChildren(
      part('h2', 'room-info-name', name ? name.textContent.trim() : T('chat.phone.room_info')),
      part('p', 'room-info-head', T('chat.phone.info_server')),
      part('p', 'room-info-text', serverLabel()),
      part('p', 'room-info-head', T('chat.phone.info_about')),
      part('p', 'room-info-text', desc && desc.textContent.trim() ? desc.textContent.trim() : T('chat.phone.info_none')),
      ...(who && !who.hidden && who.textContent.trim()
        ? [part('p', 'room-info-head', T('chat.phone.info_who')), part('p', 'room-info-text', who.textContent.trim())]
        : []),
      close,
    );
    box.hidden = false;
    close.focus();
  }

  /** Switch server: the server strip's own list, under the room bar. */
  function openSwitch() {
    const strip = doc.getElementById('hos-server-strip');
    const handle = strip && strip.__hosStrip;
    if (!handle) return;
    const bar = doc.getElementById('room-bar');
    if (bar) doc.documentElement.style.setProperty('--room-bar-bottom', Math.round(bar.getBoundingClientRect().bottom) + 'px');
    handle.openMenu();
  }

  function mount() {
    const bar = doc.getElementById('room-bar');
    const header = doc.getElementById('channel-header');
    if (!bar || !header) return;
    const rooms = doc.getElementById('room-bar-rooms');
    const title = doc.getElementById('room-bar-title');
    const line = doc.getElementById('room-bar-line');
    const desc = doc.getElementById('room-bar-desc');
    const menuBtn = doc.getElementById('room-bar-menu');
    const menuList = doc.getElementById('room-bar-list');
    const tools = doc.getElementById('composer-tools-btn');
    const toolsList = doc.getElementById('composer-tools-list');

    // The title follows the room header and the strip's name, whoever redraws them.
    const sync = () => {
      const name = header.querySelector('.ch-name');
      const d = header.querySelector('.ch-desc');
      line.textContent = phoneTitle(serverLabel(), name ? name.textContent : '');
      const words = d ? d.textContent.replace(/\s+/g, ' ').trim() : '';
      desc.textContent = words;
      desc.hidden = !words;
    };
    const watch = new MutationObserver(sync);
    watch.observe(header, { childList: true, subtree: true, characterData: true });
    const strip = doc.getElementById('hos-server-strip');
    if (strip) watch.observe(strip, { childList: true, subtree: true, characterData: true });
    sync();

    // While the chat itself shows (not the sign-in screen), the server strip folds into the room
    // bar on a phone (phone.css, body.chat-phone).
    const screen = doc.getElementById('chat-screen');
    const onScreen = () => doc.body.classList.toggle('chat-phone', !!screen && screen.style.display === 'flex');
    if (screen) new MutationObserver(onScreen).observe(screen, { attributes: true, attributeFilter: ['style'] });
    onScreen();

    rooms.addEventListener('click', () => call('toggleSidebar', 'sidebar'));
    // The People list in place of the conversation (chat-people.js, 2026-11-30), as the desktop
    // app's People button does.
    const people = doc.getElementById('room-bar-people');
    if (people) people.addEventListener('click', () => call('openPeopleSheet'));
    title.addEventListener('click', showInfo);
    title.addEventListener('keydown', (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); showInfo(); } });

    menu(menuBtn, menuList, () => {
      // The room header's own buttons first: Copy link, a conversation's Back, Report and Block,
      // a group's Copy invite ticket. Each item presses the button it stands for.
      const own = Array.from(header.querySelectorAll('button, a')).map((b) =>
        item(b.textContent.trim(), b.getAttribute('data-tip-desc') || b.title || '', () => b.click()));
      const acts = {
        switch: openSwitch,
        info: showInfo,
        sounds: () => call('toggleSoundMenu'),
        account: () => call('toggleIdentityMenu'),
      };
      return own.concat(ROOM_ITEMS.map(([id, k, h]) => item(T(k), T(h), acts[id])));
    });

    menu(tools, toolsList, () => {
      const acts = {
        search: () => call('toggleSearch'),
        pins: () => call('togglePinList'),
        commands: () => call('toggleHelpModal'),
        palette: () => call('toggleCmdPalette'),
      };
      return TOOL_ITEMS.map(([id, k, h]) => item(T(k), T(h), acts[id]));
    });

    // A click anywhere else, or Escape, closes an open menu (and the room's information).
    doc.addEventListener('click', closeMenus);
    doc.addEventListener('keydown', (e) => {
      if (e.key !== 'Escape') return;
      closeMenus();
      const info = doc.getElementById('room-info');
      if (info) info.hidden = true;
    });
  }

  if (doc.readyState === 'loading') doc.addEventListener('DOMContentLoaded', mount);
  else mount();
})(typeof globalThis !== 'undefined' ? globalThis : this);
