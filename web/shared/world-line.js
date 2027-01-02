// The line for the shared world, on the website's Game page (2026-12-23, docs/design/flood-defense.md section 15;
// the desktop app's: src/gui/world_line.rs, whose words and rules these are). The game runs in the desktop app, so
// here a person can take a place in line, watch it move while the app downloads, and be told when they are next:
// the place belongs to their account, and the app they open then goes in with it.
//
// Asked of the server that serves this page: POST /api/world-line once, signed with the account's key, then
// GET /api/world-line?ticket= as often as the server says (src/relay/world_line_api.rs). The ticket is kept for this
// browser tab, so a reload keeps the place.
(function () {
  'use strict';

  const KEPT = 'humanity_world_line';

  /** What the server says of a place: { kind: 'line' | 'next' | 'turn' | 'in' | 'full' | 'closed' | 'shut' | 'sent_out' | 'verified' | 'let_in', ... }, or null for words this page
   *  does not know. */
  function read(v) {
    if (!v) return null;
    if (v.in === true) return { kind: 'in' };
    if (v.full === true) return { kind: 'full' };
    if (v.closed === true) return { kind: 'closed', until: String(v.until || '') };
    if (v.verified_only === true) return { kind: 'verified', owner: String(v.owner || ''), asked: v.asked === true, days: Number(v.days) || 0 };
    if (v.shut === true) return { kind: 'shut' };
    if (v.sent_out === true) return { kind: 'sent_out', minutes: Number(v.minutes) || 0 };
    // (Or as a visitor, for somebody who asked while only verified people could.)
    if (v.let_in === true || v.visitor === true) return { kind: 'let_in' };
    if (v.next === true) return { kind: 'next', seconds: Number(v.seconds) || 0, again: Math.max(Number(v.again_s) || 0, 5) };
    if (v.turn === true) return { kind: 'turn', seconds: Number(v.seconds) || 0, again: Math.min(Number(v.seconds) || 0, 10) + 1 };
    if (!Number.isInteger(v.place) || !Number.isInteger(v.of)) return null;
    const m = Array.isArray(v.minutes) && v.minutes.length === 2 ? v.minutes : null;
    return { kind: 'line', place: v.place, of: v.of, minutes: m, address: v.why === 'address', friend: typeof v.friend === 'boolean' ? v.friend : null, again: Math.min(Math.max(Number(v.again_s) || 10, 2), 600) };
  }

  /** Who sees what somebody writes who asks to be let in, and for how long. */
  function whoSeesWords(i18n, owner, days) {
    return owner ? i18n.t('line.ask_who', { owner: owner, days: days }) : i18n.t('line.ask_who_nameless', { days: days });
  }

  /** "You are number 1,356 of 4,210 in line". */
  function placeWords(i18n, p) {
    return i18n.t('line.number', { place: p.place.toLocaleString('en-US'), of: p.of.toLocaleString('en-US') });
  }

  /** "About 25 minutes", "20 to 45 minutes", "3 to 5 hours", or that nobody can tell. */
  function timeWords(i18n, minutes) {
    if (!minutes) return i18n.t('line.time_unknown');
    const hours = minutes[1] >= 180;
    const of = function (m) { return hours ? Math.max(Math.floor((m + 30) / 60), 1) : m; };
    const least = of(minutes[0]), most = of(minutes[1]), unit = hours ? 'hours' : 'minutes';
    return least === most ? i18n.tn('line.about_' + unit, most) : i18n.t('line.range_' + unit, { least: least, most: most });
  }

  /** "2027-01-01" as a person writes it: "1 January 2027". */
  function dateWords(i18n, day) {
    const p = String(day).split('-').map(Number);
    return i18n.t('files.item_view.day', { day: p[2], month: i18n.t('calendar.month_' + p[1]), year: p[0] });
  }

  /** The card, in `box`. Its `worldFor(who)` is told who may come into this server's shared world (`world_for`): for verified
   *  people only the card starts with how to ask to be let in, not with the line, and while the world is closed it only says so. */
  function start(box) {
    const i18n = window.i18n, t = function (k, v) { return i18n.t(k, v); };
    let ticket = '', now = null, until = 0, timer = 0, said = '', found = '', small = false, shut = false;

    function el(tag, cls, words) {
      const n = document.createElement(tag);
      if (cls) n.className = cls;
      if (words) n.textContent = words;
      return n;
    }
    function button(key, act) {
      const b = el('button', 'game-btn', t(key));
      b.type = 'button';
      b.dataset.tipDesc = t(key + '_hint');
      b.addEventListener('click', act);
      return b;
    }
    function keep(id) {
      ticket = id || '';
      if (ticket) sessionStorage.setItem(KEPT, ticket); else sessionStorage.removeItem(KEPT);
    }
    function draw() {
      const kind = now ? now.kind : '';
      const parts = [];
      if (kind === 'line') {
        parts.push(el('strong', '', placeWords(i18n, now)), el('p', '', timeWords(i18n, now.minutes)));
        if (now.address) parts.push(el('p', '', t('line.address')));
        // On a server where friends go ahead: that one did bring them, or that one can (from the app: the game runs there).
        if (now.friend !== null) parts.push(el('p', '', t(now.friend ? 'line.friend_ahead' : 'line.friend_may')));
        parts.push(el('p', '', t('line.web_meanwhile')), button('line.leave', leave));
      } else if (kind === 'next') {
        // No seat is held for them while the app downloads (src/relay/world_line.rs `getting_app`).
        parts.push(el('strong', '', t('line.next_title')), el('p', '', t('line.next_body')), el('p', '', i18n.tn('line.next_kept', Math.max(Math.round((until - Date.now()) / 60000), 1))),
          button('line.leave', leave));
      } else if (kind === 'turn') {
        const s = Math.max(Math.round((until - Date.now()) / 1000), 0);
        parts.push(el('strong', '', t('line.turn_title')), el('p', '', t('line.turn_left', { time: Math.floor(s / 60) + ':' + String(s % 60).padStart(2, '0') })), el('p', '', t('line.web_turn')), button('line.leave', leave));
      } else if (kind === 'verified') {
        parts.push(el('p', '', t('line.verified_only')));
        if (now.asked) parts.push(el('p', '', t('line.asked'))); else parts.push.apply(parts, askForm());
        if (said) parts.push(el('p', '', said));
        parts.push(button('line.try_again', stand));
      } else if (kind === 'age') {
        // Asked once, of whoever has an account without having said it (/shared/age.js).
        const age = { age: HosAge.age };
        const yes = button('line.age_yes', function () { HosAge.yes(); now = null; stand(); });
        yes.textContent = t('line.age_yes', age);
        parts.push(el('strong', '', t('line.age_title', age)), el('p', '', t('line.age_body', age)), yes,
          button('line.age_no', function () { now = null; said = t('line.out_age', age); draw(); }));
      } else if (shut && !kind) {
        parts.push(el('p', '', t('line.out_shut')));
      } else {
        const ask = small && !kind;
        parts.push(el('p', '', t(kind === 'let_in' ? 'line.let_in' : kind === 'in' ? 'line.web_in' : ask ? 'line.ask_begin_body' : 'line.web_intro')));
        if (said) parts.push(el('p', '', said));
        if (kind !== 'in') parts.push(button(ask ? 'line.ask_begin' : 'line.stand', stand));
        if (ask) parts.push(toChat());
      }
      box.replaceChildren.apply(box, parts);
      box.setAttribute('aria-live', kind === 'turn' ? 'assertive' : 'polite');
    }
    /** The way to Chat, where a name is chosen. */
    function toChat() {
      const a = el('a', 'game-btn', t('nav.chat'));
      a.href = '/chat';
      a.dataset.tipDesc = t('nav.chat_hint');
      return a;
    }
    /** "Where did you find us?", who will see it, and the button that sends it. What is written outlives a card drawn anew. */
    function askForm() {
      const field = el('input', 'hos-text');
      field.type = 'text';
      field.maxLength = 200;
      field.value = found;
      field.placeholder = t('line.ask_found_example');
      field.setAttribute('aria-label', t('line.ask_found'));
      i18n.hint(field, 'line.ask_found_hint');
      const send = button('line.ask', letMeIn);
      send.disabled = !found.trim();
      field.addEventListener('input', function () { found = field.value; send.disabled = !found.trim(); });
      field.addEventListener('keydown', function (e) { if (e.key === 'Enter' && found.trim()) letMeIn(); });
      return [el('p', '', t('line.ask_found')), field, el('p', '', whoSeesWords(i18n, now.owner, now.days)), send];
    }
    /** Ask to be let in, signed with the words themselves (src/relay/world_asks.rs). */
    async function letMeIn() {
      const words = found.trim();
      said = '';
      const auth = window.getPqSignedAuth ? await window.getPqSignedAuth('world_line_ask_in\n' + words) : null;
      if (!auth) { said = t('line.web_no_account'); draw(); return; }
      try {
        const r = await fetch('/api/world-line/ask-in', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(Object.assign({ found: words }, auth)) });
        if (r.ok) { hear(await r.json()); return; }
        said = t(r.status === 409 ? 'line.ask_name_first' : r.status === 429 || r.status === 503 ? 'line.ask_full' : 'line.web_no_answer');
      } catch (e) { said = t('line.web_no_answer'); }
      draw();
    }
    function hear(v) {
      const was = now && now.kind;
      now = read(v);
      if (v && v.ticket) keep(v.ticket);
      if (!now || ['full', 'closed', 'shut', 'sent_out'].includes(now.kind)) {
        keep('');
        said = !now ? '' : now.kind === 'full' ? t('line.out_full') : now.kind === 'shut' ? t('line.out_shut') : now.kind === 'sent_out' ? t('line.out_sent_out', { minutes: now.minutes }) : t('line.out_closed', { date: dateWords(i18n, now.until) });
        now = null;
      } else if (now.kind === 'verified' || now.kind === 'let_in') {
        keep('');
      } else if (now.kind === 'turn' || now.kind === 'next') {
        until = Date.now() + now.seconds * 1000;
        if (was !== now.kind) ring(now.kind);
      }
      plan(now && now.again);
      draw();
    }
    function plan(seconds) {
      clearTimeout(timer);
      if (ticket && seconds) timer = setTimeout(ask, seconds * 1000);
    }
    /** Their turn: a sound, and the browser's own notice when the person allowed those. */
    function ring(kind) {
      const a = new Audio('/assets/audio/ui/notification.ogg');
      const p = a.play();
      if (p && p.catch) p.catch(function () { /* the browser allows no sound before a click on the page */ });
      if (window.Notification && Notification.permission === 'granted') {
        new Notification(t(kind === 'next' ? 'line.next_title' : 'line.turn_title'), { body: t(kind === 'next' ? 'line.next_body' : 'line.web_turn'), icon: '/favicon.png', tag: 'world-line' });
      }
    }
    async function ask() {
      try {
        const r = await fetch('/api/world-line?ticket=' + ticket);
        if (r.status === 404) {
          said = t(now && now.kind === 'turn' ? 'line.out_missed' : now && now.kind === 'next' ? 'line.next_over' : 'line.web_gone');
          keep('');
          now = null;
          draw();
        } else if (r.ok) hear(await r.json());
        else plan(20);
      } catch (e) { plan(20); }
    }
    async function stand() {
      said = '';
      const auth = window.getPqSignedAuth ? await window.getPqSignedAuth('world_line') : null;
      if (!auth) { said = t('line.web_no_account'); draw(); return; }
      if (!HosAge.said()) { now = { kind: 'age' }; draw(); return; }
      // Asked for here, on a click, and only from somebody who wants to be told.
      if (!small && window.Notification && Notification.permission === 'default') Notification.requestPermission();
      try {
        const r = await fetch('/api/world-line', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(Object.assign({ getting_app: true }, auth)) });
        if (r.ok) { hear(await r.json()); return; }
        said = r.status === 503 ? t('line.out_full') : t('line.web_no_answer');
      } catch (e) { said = t('line.web_no_answer'); }
      draw();
    }
    function leave() {
      if (ticket) fetch('/api/world-line?ticket=' + ticket, { method: 'DELETE' }).catch(function () { /* it goes by itself */ });
      keep('');
      clearTimeout(timer);
      now = null;
      said = t('line.out_left');
      draw();
    }

    draw();
    ticket = sessionStorage.getItem(KEPT) || '';
    if (/^[0-9a-f]{32}$/.test(ticket)) ask(); else ticket = '';
    // The seconds left of a turn.
    setInterval(function () { if (now && now.kind === 'turn') draw(); }, 1000);
    return { worldFor: function (who) {
      const is = [who === 'verified', who === 'nobody'];
      if (is[0] !== small || is[1] !== shut) { small = is[0]; shut = is[1]; draw(); }
    } };
  }

  window.HosWorldLine = { read: read, placeWords: placeWords, timeWords: timeWords, whoSeesWords: whoSeesWords, dateWords: dateWords, start: start };
})();
