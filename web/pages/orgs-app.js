// Organisations on the website (rung 1, 2026-11-14, docs/design/organisations.md): the mirror of
// the desktop page src/gui/pages/orgs.rs. This file draws the page; keeping the logs, signing, delivery
// and the door are the shared organisation engine, /shared/org-engine.js (rung 3w, 2026-12-10, section
// 8c.8), loaded before it and used by the Calendar and Chat pages too. The rules are
// web/shared/org-log.js (the twin of crates/humanity-protocol/src/org.rs); every change is signed with
// the person's own Dilithium3 key. The logs are kept in this browser (IndexedDB `humanity_orgs`,
// /shared/org-store.js), never on a server; every change goes to each member as a sealed DM (rung 2,
// 2026-11-15; the rules are web/shared/org-mail.js), copying text staying as the fallback; members'
// notes come in through passes (rung 0, the organisation door, 2026-12-09; the rules are
// web/shared/org-door.js, the twin of the desktop's src/gui/org_door.rs).
(function () {
  'use strict';
  const DAY = 86400000;
  const $ = (id) => document.getElementById(id);
  const t = (k, v) => window.i18n.t(k, v);
  const tn = (k, n, v) => window.i18n.tn(k, n, v);
  // The engine: the kept copy, the writer lock, delivery and the door (its door and writer objects are
  // never replaced, so this page reads them as they change).
  const E = window.HosOrgEngine;
  const { me, stateOf, viewFor, moveHere, sendPassAgain, setSwitch, pump, hexToBytes } = E;
  const door = E.door;
  const writer = E.writer;
  let mods = null;
  async function deps() { mods = await E.deps(); return mods; }

  // ── Small DOM helpers: every control gets its words and its hint by key ──
  function el(tag, cls, text) {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.textContent = text;
    return e;
  }
  /** A button of the shared kind: `cls` is its look (secondary when none is given, as the app's). */
  function btn(labelKey, hintKey, onClick, cls, labelText) {
    const b = el('button', 'hos-button ' + (!cls || cls === 'active' ? 'secondary ' + (cls || '') : cls).trim(), labelText != null ? labelText : t(labelKey));
    b.type = 'button';
    b.setAttribute('data-i18n-tip', hintKey);
    b.setAttribute('data-tip-desc', t(hintKey));
    b.addEventListener('click', onClick);
    return b;
  }
  /** A form's row (widgets::form_row): its words, then the control. */
  function field(labelKey, hintKey, input) {
    const wrap = el('div', 'hos-form-row' + (input.tagName === 'TEXTAREA' ? ' tall' : ''));
    const id = 'og-f-' + labelKey.replace(/\W/g, '_');
    const l = el('label', '', t(labelKey));
    l.htmlFor = id;
    input.id = id;
    input.setAttribute('data-i18n-tip', hintKey);
    input.setAttribute('data-tip-desc', t(hintKey));
    wrap.append(l, input);
    return wrap;
  }
  /** A tick box or, with `group`, one of a set of round ones, and its words. */
  function check(labelKey, hintKey, checked, onChange, labelText, group) {
    const wrap = el('label', group ? 'hos-radio-row' : 'hos-check-row');
    const i = el('input', group ? 'hos-radio' : 'hos-check');
    i.type = group ? 'radio' : 'checkbox';
    if (group) i.name = group;
    i.checked = !!checked;
    i.setAttribute('data-i18n-tip', hintKey);
    i.setAttribute('data-tip-desc', t(hintKey));
    i.addEventListener('change', () => onChange(i.checked));
    wrap.append(i, el('span', '', labelText != null ? labelText : t(labelKey)));
    return wrap;
  }
  /** A form's row of round choices (the app's radio_value): `ids` under `prefix`, each with its hint. */
  function choose(labelKey, prefix, ids, current, onPick) {
    const wrap = el('div', 'hos-form-row tall');
    const words = el('span', 'hos-form-words', t(labelKey));
    const name = 'og-c-' + labelKey.replace(/\W/g, '_');
    words.id = name;
    const set = el('div', 'og-choices');
    set.setAttribute('role', 'radiogroup');
    set.setAttribute('aria-labelledby', name);
    for (const id of ids) set.append(check(prefix + id, prefix + id + '_hint', id === current, () => onPick(id), null, name));
    wrap.append(words, set);
    return wrap;
  }
  function textInput(value, max) {
    const i = el('input', 'hos-text');
    i.type = 'text';
    i.value = value || '';
    if (max) i.maxLength = max;
    return i;
  }
  function say(text) { $('og-msg').textContent = text || ''; }
  function when(ms) { return new Date(ms).toISOString().slice(0, 16).replace('T', ' '); }
  function shortDid(did) { return (did || '').replace('did:hum:', '').slice(0, 10); }

  const ui = { view: 'list', selected: null, tab: 'members', out: null, outNote: null, pending: null };
  function dayWord(day) { return new Date(day * DAY).toISOString().slice(0, 10); }

  function roleWord(st, id) {
    const { org } = mods;
    if (org.isBuiltIn(id)) return t('orgs.role.' + id);
    const r = org.roleOf(st, id);
    return r ? (r.name || r.id) : id;
  }
  function permWord(p) { return t('orgs.perm.' + p.replace(/\./g, '_')); }
  function shownWord(s) { return s.private ? t('orgs.private_person') : (s.name || shortDid(s.did)); }

  function refusedWords(r) { return t('orgs.not_applied', { why: t('orgs.refused.' + r) }); }

  /** "Updates from members" (D5): the whole organisation's switch, each member's, and the former
   *  members whose pass from me still holds with no removal row standing (the desktop's draw_door). */
  function doorSection(body, st, m) {
    if (!door.rec) return;
    const { org, door: dr } = mods;
    const orgId = st.orgId;
    const nameOf = (key) => { const x = org.memberOf(st, key); return (x && x.name) || shortDid(st.did(key)); };
    const card = body;
    card.append(el('h2', '', t('orgs.door.title')), el('p', 'og-muted', t('orgs.door.intro')));
    const whole = !door.rec.off.has(dr.pairKey(orgId, dr.ALL));
    card.append(check('orgs.door.whole', 'orgs.door.whole_hint', whole, async (on) => { await setSwitch(orgId, dr.ALL, !on); pump(); render(); }));
    if (whole) {
      const each = el('div', 'og-indent');
      card.append(each);
      for (const x of st.members.values()) {
        const w = org.hex(x.key);
        if (w === m.hex) continue;
        each.append(check(null, 'orgs.door.member_hint', !door.rec.off.has(dr.pairKey(orgId, w)), async (on) => { await setSwitch(orgId, w, !on); pump(); render(); }, nameOf(x.key)));
      }
    }
    const former = door.today == null ? [] : [...door.rec.given].filter(([k, g]) => {
      const cut = k.indexOf('|');
      const o = k.slice(0, cut);
      const w = k.slice(cut + 1);
      return o === orgId && g.until >= door.today && !dr.isOff(door.rec, o, w) && !door.removalRows.has(g.serial) && dr.isLost(st, hexToBytes(w));
    }).map(([k, g]) => [k.slice(k.indexOf('|') + 1), g.until]);
    if (former.length) {
      card.append(el('p', '', t('orgs.door.former_title', { when: dayWord(Math.max(...former.map((f) => f[1]))) })), el('p', 'og-muted', t('orgs.door.former_intro')));
      for (const [w, until] of former) {
        const row = el('div', 'og-row');
        row.append(el('span', '', t('common.aside', { words: nameOf(hexToBytes(w)), aside: dayWord(until) })), btn('orgs.door.former_off', 'orgs.door.former_off_hint', async () => { await setSwitch(orgId, w, true); pump(); render(); }));
        card.append(row);
      }
    }
    if (door.full) card.append(el('p', 'og-warn', t('orgs.door.full')));
    if (door.today != null && door.budgetOut === door.today) card.append(el('p', 'og-warn', t('orgs.door.budget')));
  }

  /** How delivery stands for one organisation, in words (the desktop's draw_delivery). */
  function deliveryLines(view, st) {
    view.append(el('p', 'og-muted', t('orgs.mail.how')));
    const waiting = E.waiting(st.orgId);
    if (waiting) view.append(el('p', 'og-second', tn('orgs.mail.waiting', waiting)));
    const names = E.unreachable(st.orgId).map((w) => {
      const key = hexToBytes(w);
      const mem = mods.org.memberOf(st, key);
      return (mem && mem.name) || shortDid(st.did(key));
    });
    if (names.length) view.append(el('p', 'og-warn', t('orgs.mail.unreachable', { names: names.join(t('common.list_separator')) })));
    if (st.held) view.append(el('p', 'og-muted', tn('orgs.held', st.held)));
  }

  /** Handing the organisation on (the desktop's draw_handover). */
  function handover(view, st, m, act) {
    const { org } = mods;
    const now = Date.now();
    const open = org.openTransfer(st, now);
    const nameOf = (key) => { const mem = org.memberOf(st, key); return (mem && mem.name) || shortDid(st.did(key)); };
    if (open && org.hex(open.who) === m.hex) {
      const c = el('div', 'hos-card');
      c.append(el('p', '', t('orgs.handover.offered_you', { who: nameOf(open.by), when: when(open.until) })));
      c.append(btn('orgs.handover.take', 'orgs.handover.take_hint', async () => { await act({ act: 'accept_transfer', transfer: open.id }); render(); }, 'primary'));
      view.append(c);
      return;
    }
    const mine = org.memberOf(st, m.pub);
    if (!mine || mine.role !== org.OWNER) return;
    view.append(el('h2', '', t('orgs.handover.title')), el('p', 'og-muted', t('orgs.handover.intro')));
    if (open) {
      view.append(el('p', 'og-second', t('orgs.handover.offered', { who: nameOf(open.who), when: when(open.until) })));
      view.append(btn('orgs.handover.withdraw', 'orgs.handover.withdraw_hint', async () => { await act({ act: 'withdraw', invite: open.id }); render(); }));
      return;
    }
    const pick = el('select', 'hos-select');
    pick.append(new Option(t('orgs.handover.pick'), ''));
    for (const x of st.members.values()) if (org.hex(x.key) !== m.hex) pick.append(new Option(nameOf(x.key), org.hex(x.key)));
    view.append(field('orgs.handover.member', 'orgs.handover.member_hint', pick));
    view.append(btn('orgs.handover.offer', 'orgs.handover.offer_hint', async () => {
      if (!pick.value) return;
      await act({ act: 'transfer', who: hexToBytes(pick.value), until: now + 7 * DAY });
      render();
    }, 'primary'));
  }

  // ── Views ──
  /** Draws the page: into a part of its own, shown whole once done, and only if nothing newer began
   *  meanwhile. (Two at once, a press while the engine said something had changed, each emptied the page and
   *  then both filled it: every line stood there twice.) */
  let drawing = 0;
  async function render() {
    const turn = ++drawing, view = el('div');
    await draw(view);
    if (turn === drawing) $('og-view').replaceChildren(...view.childNodes);
  }
  async function draw(view) {
    const m = await me();
    $('og-signed-out').hidden = true;
    $('og-intro').hidden = !m;
    $('og-actions').hidden = true;
    if (!m) { window.HosSignIn.show($('og-signed-out'), { words: t('orgs.signed_out'), picture: 'choice_org_start', page: 'nav.orgs', open: render }); return; }
    await deps();
    if (!(await E.keepsHere(m.did))) {
      const c = el('div', 'hos-card');
      c.append(el('p', '', t('orgs.store.other_tab')));
      if (writer.waiting) c.append(el('p', 'og-muted', t('orgs.store.waiting')));
      else c.append(btn('orgs.store.move_here', 'orgs.store.move_here_hint', () => moveHere(m.did), 'primary'));
      view.append(c);
      return;
    }
    const logs = await E.logs(m.did);
    const unreadable = E.unreadable();
    if (unreadable) view.append(el('p', 'og-muted', t('orgs.store.unreadable', { why: unreadable })));
    if (E.persist() === 'denied') view.append(el('p', 'og-muted', t('orgs.store.persist_denied')));
    if (ui.view === 'found') return renderFound(view);
    if (ui.view === 'open') return renderOpen(view, m, logs);
    if (ui.view === 'org' && ui.selected) return renderOrg(view, m, logs);
    if (ui.pending) await renderPending(view, m, logs);
    outCard(view);
    const ids = Object.keys(logs);
    if (!ids.length) { view.append(firstChoices()); return; }
    $('og-actions').hidden = false;
    for (const id of ids) {
      const st = await stateOf(logs, id);
      if (!st) continue;
      const mine = mods.org.memberOf(st, m.pub);
      const role = mine ? t('orgs.my_role', { role: roleWord(st, mine.role) }) : t('orgs.not_member');
      const b = btn(null, 'orgs.list_hint', () => { ui.view = 'org'; ui.selected = id; ui.tab = 'members'; ui.out = null; render(); }, '', st.name + '  (' + tn('orgs.members_count', st.members.size) + ', ' + role + ')');
      view.append(b);
    }
  }

  const goTo = (v) => { ui.view = v; ui.out = null; say(''); render(); };

  /** In no organisation yet: two large choices (desktop: picture_cards::press). */
  function firstChoices() {
    const two = el('div', 'hos-picture-cards large');
    two.append(
      window.HosSignIn.choice('choice_org_start', t('orgs.found_button'), t('orgs.found_note'), 'orgs.found_button_hint', () => goTo('found')),
      window.HosSignIn.choice('choice_org_invited', t('orgs.invited_button'), t('orgs.invited_note'), 'orgs.open_button_hint', () => goTo('open')),
    );
    return two;
  }

  function backButton() {
    return btn('orgs.back', 'orgs.back_hint', () => { ui.view = 'list'; ui.out = null; ui.pending = null; render(); });
  }

  function outCard(view) {
    if (!ui.out) return;
    const c = el('div', 'hos-card');
    if (ui.outNote) c.append(el('p', '', t(ui.outNote)));
    c.append(btn('orgs.copy', 'orgs.copy_hint', async () => {
      try { await navigator.clipboard.writeText(ui.out); say(t('orgs.copied')); } catch (_e) { say(t('orgs.copy_hint')); }
    }, 'primary'));
    view.append(c);
  }

  const directoryRadios = (current, onPick) => choose('orgs.directory', 'orgs.dir.', ['members', 'organisers', 'public'], current, onPick);

  /** The button `b` waits for `ready()`, looked at again whenever something in `form` changes. */
  function waitFor(b, form, ready) {
    const look = () => { b.disabled = !ready(); };
    form.addEventListener('input', look);
    form.addEventListener('change', look);
    look();
    return b;
  }

  function renderFound(view) {
    view.append(backButton(), el('h2', '', t('orgs.found_title')));
    view.append(el('p', 'og-muted', t('orgs.store.web')));
    const name = textInput('', 80);
    name.placeholder = t('orgs.name_placeholder');
    const about = el('textarea', 'hos-text');
    about.maxLength = 500;
    about.rows = 3;
    let directory = 'members';
    const form = el('div', 'hos-card');
    form.append(field('orgs.name', 'orgs.name_hint', name), field('orgs.about', 'orgs.about_hint', about), directoryRadios(directory, (d) => { directory = d; }));
    view.append(form);
    view.append(waitFor(btn('orgs.found_submit', 'orgs.found_submit_hint', async () => {
      if (!name.value.trim()) return;
      try {
        const { org } = await deps();
        const book = org.roleBookFrom(await (await fetch('/data/orgs/roles.json')).json());
        const built = await E.found({ name: name.value.trim(), about: about.value.trim(), directory, roles: book.roles }); // kept, and a copy to my other devices
        ui.view = 'org'; ui.selected = built.objectId; ui.tab = 'members';
        say(t('orgs.signed'));
        render();
      } catch (e) { say(t('orgs.sign_failed', { why: String(e && e.message) })); }
    }, 'primary'), form, () => !!name.value.trim()));
  }

  function renderOpen(view, m, logs) {
    view.append(backButton(), el('h2', '', t('orgs.open_title')));
    // Whoever invites somebody needs their key first: the step people could not find.
    view.append(el('p', '', t('orgs.your_key_step')), btn('orgs.your_key', 'orgs.your_key_hint', async () => {
      try { await navigator.clipboard.writeText(m.hex); say(t('orgs.copied')); } catch (_e) { say(m.hex); }
    }), el('p', '', t('orgs.paste_step')));
    const ta = el('textarea', 'hos-text og-paste');
    ta.setAttribute('data-i18n-tip', 'orgs.paste_hint');
    ta.setAttribute('data-tip-desc', t('orgs.paste_hint'));
    ta.setAttribute('aria-label', t('orgs.paste'));
    ta.placeholder = t('orgs.paste');
    view.append(ta);
    view.append(btn('orgs.open_submit', 'orgs.open_submit_hint', async () => {
      const { org } = await deps();
      const parsed = org.parseBundle(ta.value);
      if (parsed.error) { say(t('orgs.bad.' + parsed.error)); return; }
      const added = await E.open(parsed.org, parsed.objects); // merged into `logs`, the engine's kept copy
      const st = await viewFor(logs, parsed.org, { act: 'accept' }); // as the invitee sees it
      if (!st) { say(t('orgs.bad.no_founding')); return; }
      say(added ? tn('orgs.opened', added) : t('orgs.opened_nothing'));
      const inv = org.openInvites(st, Date.now()).find((i) => i.whoDid === m.did && !org.memberOf(st, m.pub));
      ui.pending = inv ? { orgId: parsed.org, inviteId: inv.id } : null;
      render();
    }, 'primary'));
    if (ui.pending) renderPending(view, m, logs);
    outCard(view);
  }

  async function renderPending(view, m, logs) {
    const { orgId, inviteId } = ui.pending;
    const st = await viewFor(logs, orgId, { act: 'accept' }); // as the invitee sees it
    const inv = st && st.invites.get(inviteId);
    if (!inv) return;
    const by = mods.org.memberOf(st, inv.by);
    const inviter = (by && by.name) || shortDid(st.did(inv.by));
    const c = el('div', 'hos-card');
    c.append(el('p', '', t('orgs.invited', { inviter, org: st.name, role: roleWord(st, inv.role) })));
    c.append(el('p', 'og-muted', t('orgs.invited_until', { when: when(inv.until) })));
    // The accept card's box (D4), ticked by default, and the day the inviter's pass ends.
    c.append(check('orgs.door.box', 'orgs.door.box_hint', door.box, (on) => { door.box = on; }));
    const held = door.today != null && door.rec ? mods.door.heldFor(door.rec, orgId, mods.org.hex(inv.by), door.today) : null;
    if (held) c.append(el('p', 'og-muted', t('orgs.door.box_until', { inviter, when: dayWord(held.until) })));
    const row = el('div', 'og-row');
    row.append(btn('orgs.accept', 'orgs.accept_hint', async () => {
      const r = await E.sign(orgId, { act: 'accept', invite: inviteId });
      if (r.refused) { say(refusedWords(r.refused)); return; }
      ui.out = mods.org.bundleText(orgId, [r.built.submission]);
      ui.outNote = 'orgs.send_back';
      ui.pending = null;
      say(t('orgs.signed'));
      render();
    }, 'primary'), btn('orgs.not_now', 'orgs.not_now_hint', () => { ui.pending = null; render(); }));
    c.append(row);
    view.append(c);
  }

  /** Coming up (rung 3d): the organisation's next three events, each with a link that opens the one
   *  Calendar on its day with this organisation shown (/calendar#org=<id>&day=..., the fragment
   *  never sent to a server); a called-off one struck through. The desktop's twin is
   *  src/gui/pages/orgs_coming_up.rs. */
  function drawComingUp(view, orgId, st) {
    const CAL = window.HosCalendarEvent;
    const CORG = window.HosCalendarOrgs;
    if (!CAL || !CORG) return;
    const c = el('div', 'hos-card wide');
    c.append(el('h3', '', t('orgs.coming_up')));
    const next = CORG.comingUp([...st.events.values()].map((r) => r.event), Date.now(), 3);
    if (!next.length) c.append(el('p', 'og-muted', t('orgs.coming_up_none')));
    const pad = (n) => String(n).padStart(2, '0');
    const clock = (ms) => { const d = new Date(ms); return pad(d.getHours()) + ':' + pad(d.getMinutes()); };
    const dateWords = (day) => { const [, mo, d] = CAL.civilFromDays(day); return t('calendar.date_short', { month: t('calendar.month_' + mo), day: d }); };
    // The same line as the Calendar's card says (calendar.rs when_line), after the day.
    const whenLine = (o) => {
      if (o.start !== undefined) {
        if (o.end <= o.start) return clock(o.start);
        const endDay = CAL.localDay(o.end, CAL.localOffsetSecs);
        if (endDay === CAL.localDay(o.start, CAL.localOffsetSecs)) return t('calendar.when_times', { start: clock(o.start), end: clock(o.end) });
        return t('calendar.when_times_days', { start: clock(o.start), end: clock(o.end), end_day: dateWords(endDay) });
      }
      if (o.last_day > o.first_day) return t('calendar.when_days', { first: dateWords(o.first_day), last: dateWords(o.last_day) });
      return t('calendar.all_day');
    };
    for (const { e, o } of next) {
      const title = el('div', e.cancelled ? 'og-name cancelled' : 'og-name', e.title);
      const when = o.start === undefined && o.last_day > o.first_day ? whenLine(o) : t('orgs.coming_up_when', { day: dateWords(o.first_day), when: whenLine(o) });
      const line = el('div', 'og-row');
      line.append(el('span', 'og-muted', when));
      if (e.cancelled) line.append(el('span', 'og-warn', t('calendar.cancelled')));
      const a = el('a', 'hos-button secondary', t('orgs.open_in_calendar'));
      a.href = CORG.link(orgId, CAL.dateString(o.first_day));
      a.setAttribute('data-i18n-tip', 'orgs.open_in_calendar_hint');
      a.setAttribute('data-tip-desc', t('orgs.open_in_calendar_hint'));
      line.append(a);
      c.append(title, line);
    }
    view.append(c);
  }

  /** Latest announcement (rung 3g): the newest one's first lines, who posted it and when, and Open
   *  the chat, which opens this organisation's conversation in the one Chat (/chat#org:<id>, the
   *  fragment never sent to a server). The desktop's twin is src/gui/pages/orgs_latest.rs. */
  function drawLatest(view, orgId, st, m) {
    const c = el('div', 'hos-card wide');
    c.append(el('h3', '', t('orgs.latest')));
    const newest = [...st.announcements.values()].filter((a) => !a.withdrawn).sort((a, b) => (b.firstAt || 0) - (a.firstAt || 0) || (a.id < b.id ? 1 : -1))[0];
    if (!newest) c.append(el('p', 'og-muted', t('orgs.latest_none')));
    else {
      const lines = newest.text.split('\n');
      let text = lines.slice(0, 3).join('\n');
      const cut = lines.length > 3 || [...text].length > 280;
      if ([...text].length > 280) text = [...text].slice(0, 280).join('');
      c.append(el('p', 'og-words', cut ? text + '\u2026' : text), el('p', 'og-muted', t('orgs.latest_by', { name: shownWord(mods.ch.writer(st, m.pub, st.did(newest.by))), when: when(newest.firstAt || newest.at) })));
    }
    const a = el('a', 'hos-button secondary', t('orgs.open_chat'));
    a.href = '/chat#org:' + orgId;
    a.setAttribute('data-i18n-tip', 'orgs.open_chat_hint');
    a.setAttribute('data-tip-desc', t('orgs.open_chat_hint'));
    c.append(a);
    view.append(c);
  }

  async function renderOrg(view, m, logs) {
    const orgId = ui.selected;
    const { org } = mods;
    const st = await stateOf(logs, orgId);
    view.append(backButton());
    if (!st) { view.append(el('p', 'og-muted', t('orgs.bad.no_founding'))); return; }
    view.append(el('h2', '', st.name));
    if (st.about) view.append(el('p', 'og-muted', st.about));
    const mine = org.memberOf(st, m.pub);
    const head = el('div', 'og-row');
    head.append(el('span', 'og-second', mine ? t('orgs.my_role', { role: roleWord(st, mine.role) }) : t('orgs.not_member')));
    if (mine) head.append(btn('orgs.share_latest', 'orgs.share_latest_hint', () => { ui.out = org.bundleText(orgId, logs[orgId]); ui.outNote = 'orgs.share_latest_note'; render(); }));
    view.append(head);
    if (st.waiting) view.append(el('p', 'og-muted', tn('orgs.waiting', st.waiting)));
    deliveryLines(view, st);
    outCard(view);
    if (mine) { drawComingUp(view, orgId, st); drawLatest(view, orgId, st, m); }
    const tabs = el('div', 'og-row');
    tabs.setAttribute('role', 'group');
    tabs.setAttribute('aria-label', t('orgs.tab_label'));
    for (const tab of ['members', 'invite', 'roles', 'log', 'settings', 'me']) {
      tabs.append(btn('orgs.tab.' + tab, 'orgs.tab.' + tab + '_hint', () => { ui.tab = tab; render(); }, ui.tab === tab ? 'active' : ''));
    }
    view.append(tabs);
    const act = async (a) => {
      const r = await E.sign(orgId, a);
      if (r.refused) { say(refusedWords(r.refused)); render(); return null; }
      say(t('orgs.signed'));
      return r;
    };
    const body = el('div', 'og-body');
    view.append(body);
    const rank = org.rankOf(st, m.pub) ?? 0;
    if (ui.tab === 'members') {
      const d = org.directoryFor(st, m.pub);
      if (d.refused) { body.append(el('p', 'og-muted', t('orgs.refused_read.' + d.refused))); return; }
      for (const s of d.named) {
        const mem = st.members.get(s.did);
        const c = el('div', 'hos-card');
        const line = el('div', 'og-row');
        line.append(el('span', 'og-name', (s.name || t('orgs.no_name')) + (s.did === m.did ? '  (' + t('orgs.you') + ')' : '')), el('span', 'og-second', roleWord(st, s.role)), el('span', 'og-muted', shortDid(s.did)));
        c.append(line);
        const theirs = org.roleOf(st, mem.role);
        if (s.did !== m.did && mem.role !== org.OWNER && theirs && theirs.rank < rank) {
          const acts = el('div', 'og-row');
          if (org.can(st, m.pub, org.PERM.ASSIGN)) {
            for (const r of st.roles.filter((r) => r.rank < rank && r.id !== mem.role)) {
              acts.append(btn(null, 'orgs.change_role_hint', async () => { await act({ act: 'assign', who: mem.key, role: r.id }); render(); }, '', roleWord(st, r.id)));
            }
          }
          if (org.can(st, m.pub, org.PERM.REMOVE)) acts.append(btn('orgs.remove', 'orgs.remove_hint', async () => { await act({ act: 'remove', who: mem.key }); render(); }, 'danger'));
          c.append(acts);
        }
        // D4 (v16, the restored install): my pass for this member again, in its own note at once.
        if (s.did !== m.did && door.rec) {
          const again = el('div', 'og-row');
          again.append(btn('orgs.door.send_again', 'orgs.door.send_again_hint', async () => { await sendPassAgain(st.orgId, org.hex(mem.key)); render(); }));
          c.append(again);
        }
        body.append(c);
      }
      // The members this browser cannot reach yet (no pass of theirs held) and the day by which, at
      // the latest, their renewal reaches it (D4, LV14; BUG-508).
      const unreached = door.rec ? mods.door.unreachedUntil(door.rec, st.orgId) : [];
      if (unreached.length) {
        const c = el('div', 'hos-card');
        c.append(el('div', 'og-name', t('orgs.door.unreached_title')), el('p', 'og-muted', t('orgs.door.unreached_intro')));
        for (const [w, day] of unreached) {
          const named = d.named.find((s) => s.did === st.did(hexToBytes(w)));
          c.append(el('p', 'og-second', t('orgs.door.unreached_line', { who: named ? (named.name || shortDid(named.did)) : t('orgs.private_person'), when: dayWord(day) })));
        }
        body.append(c);
      }
      if (d.private) body.append(el('p', 'og-muted', tn('orgs.private_count', d.private)));
      body.append(el('p', 'og-muted', t('orgs.privacy_note')));
    } else if (ui.tab === 'invite') {
      if (!org.can(st, m.pub, org.PERM.INVITE)) { body.append(el('p', 'og-muted', t('orgs.invite_needs'))); return; }
      const key = textInput('');
      let role = 'member';
      const days = el('input', 'hos-text');
      days.type = 'number'; days.min = '1'; days.max = '60'; days.value = '7';
      const roles = el('div', 'og-row');
      for (const r of st.roles.filter((r) => r.rank < rank)) {
        const b = btn(null, 'orgs.invite_role_hint', () => { role = r.id; [...roles.children].forEach((x) => x.classList.toggle('active', x === b)); }, r.id === role ? 'active' : '', roleWord(st, r.id));
        roles.append(b);
      }
      const pick = el('div', 'hos-form-row');
      const pickWords = el('span', 'hos-form-words', t('orgs.invite_role'));
      pickWords.id = 'og-invite-role';
      roles.setAttribute('role', 'group');
      roles.setAttribute('aria-labelledby', pickWords.id);
      pick.append(pickWords, roles);
      const form = el('div', 'hos-card');
      form.append(field('orgs.invite_key', 'orgs.invite_key_hint', key), pick, field('orgs.invite_days', 'orgs.invite_days_hint', days));
      body.append(form);
      body.append(btn('orgs.invite_submit', 'orgs.invite_submit_hint', async () => {
        const hex = key.value.trim();
        if (!/^[0-9a-fA-F]{3904}$/.test(hex)) { say(t('orgs.invite_key_bad')); return; }
        const n = Math.max(1, Math.min(60, parseInt(days.value, 10) || 7));
        const r = await act({ act: 'invite', who: hexToBytes(hex), role, until: Date.now() + n * DAY });
        if (!r) return;
        const st2 = await stateOf(logs, orgId);
        ui.out = org.inviteBundle(st2, logs[orgId], r.built.objectId, mods.blake3);
        ui.outNote = 'orgs.invite_send';
        render();
      }, 'primary'));
      body.append(el('h2', '', t('orgs.open_invites')));
      const open = org.openInvites(st, Date.now());
      if (!open.length) body.append(el('p', 'og-muted', t('orgs.no_open_invites')));
      for (const inv of open) {
        const row = el('div', 'og-row');
        row.append(el('span', 'og-second', shortDid(inv.whoDid) + '  ' + roleWord(st, inv.role) + '  ' + when(inv.until)));
        row.append(btn('orgs.copy', 'orgs.copy_hint', async () => { try { await navigator.clipboard.writeText(org.inviteBundle(st, logs[orgId], inv.id, mods.blake3)); say(t('orgs.copied')); } catch (_e) { /* the browser refused the clipboard */ } }));
        row.append(btn('orgs.withdraw', 'orgs.withdraw_hint', async () => { await act({ act: 'withdraw', invite: inv.id }); render(); }, 'danger'));
        body.append(row);
      }
    } else if (ui.tab === 'roles') {
      body.append(el('p', 'og-muted', t('orgs.roles_intro')));
      for (const r of st.roles.slice().sort((a, b) => b.rank - a.rank)) {
        const c = el('div', 'hos-card');
        const line = el('div', 'og-row');
        line.append(el('span', 'og-name', roleWord(st, r.id)), el('span', 'og-muted', t('orgs.rank', { n: r.rank })));
        if (!org.isBuiltIn(r.id) && r.rank < rank && org.can(st, m.pub, org.PERM.DEFINE)) line.append(btn('orgs.role_drop', 'orgs.role_drop_hint', async () => { await act({ act: 'role_drop', role: r.id }); render(); }, 'danger'));
        c.append(line);
        if (!r.perms.length) c.append(el('div', 'og-muted', t('orgs.no_perms')));
        for (const p of r.perms) c.append(el('div', 'og-second', permWord(p)));
        body.append(c);
      }
      body.append(el('h2', '', t('orgs.new_role')));
      if (!org.can(st, m.pub, org.PERM.DEFINE)) { body.append(el('p', 'og-muted', t('orgs.role_needs'))); return; }
      const name = textInput('', 40);
      const rk = el('input', 'hos-text');
      rk.type = 'number'; rk.min = '0'; rk.max = String(Math.max(0, rank - 1)); rk.value = String(Math.min(20, rank - 1));
      const myPerms = org.roleOf(st, mine.role).perms;
      const picked = new Set();
      const form = el('div', 'hos-card');
      form.append(field('orgs.role_name', 'orgs.role_name_hint', name), field('orgs.role_rank', 'orgs.role_rank_hint', rk));
      for (const p of myPerms) form.append(check(null, 'orgs.role_perm_hint', false, (on) => { if (on) picked.add(p); else picked.delete(p); }, permWord(p)));
      body.append(form);
      body.append(btn('orgs.role_submit', 'orgs.role_submit_hint', async () => {
        const id = name.value.trim().toLowerCase().replace(/[^a-z0-9]/g, '_').slice(0, 32);
        if (!id.replace(/_/g, '') || org.isBuiltIn(id)) return;
        const r = Math.max(0, Math.min(rank - 1, parseInt(rk.value, 10) || 0));
        await act({ act: 'role_set', role: { id, name: name.value.trim(), rank: r, perms: myPerms.filter((p) => picked.has(p)) } });
        render();
      }, 'primary'));
    } else if (ui.tab === 'log') {
      const a = org.auditLogFor(st, m.pub);
      if (a.refused) { body.append(el('p', 'og-muted', t('orgs.refused_read.log_not_a_member'))); return; }
      body.append(el('p', 'og-muted', t('orgs.log_intro')));
      for (const { line, actor, subject } of a.lines.slice(0, 500)) {
        let what;
        if (line.entryId === st.orgId) what = t('orgs.act.founding');
        else if (!line.act) what = t('orgs.act.unknown');
        else {
          const ac = line.act;
          const role = ac.act === 'role_set' ? (ac.role.name || ac.role.id) : (ac.role ? roleWord(st, ac.role) : '');
          what = t('orgs.act.' + ac.act, { subject: subject ? shownWord(subject) : '', role });
        }
        let text = when(line.at) + '  ' + t('common.label_value', { label: shownWord(actor), value: what });
        if (line.refused) text += '  ' + refusedWords(line.refused);
        body.append(el('div', line.refused ? 'og-muted' : 'og-second', text));
      }
    } else if (ui.tab === 'settings') {
      // Rung 3c (section 8c.1): the log's cap, used so far, shown to every member (desktop draw_settings).
      const used = el('p', 'og-second', t('orgs.changes_used', { used: org.changesUsed(st).toLocaleString('en-US'), max: org.MAX_ENTRIES.toLocaleString('en-US') }));
      used.setAttribute('data-i18n-tip', 'orgs.changes_used_hint'); used.setAttribute('data-tip-desc', t('orgs.changes_used_hint'));
      body.append(used);
      if (!org.can(st, m.pub, org.PERM.SETTINGS)) { body.append(el('p', 'og-muted', t('orgs.settings_needs'))); return; }
      const name = textInput(st.name, 80);
      const about = el('textarea', 'hos-text');
      about.value = st.about; about.maxLength = 500; about.rows = 3;
      let directory = st.directory;
      const form = el('div', 'hos-card');
      form.append(field('orgs.name', 'orgs.name_hint', name), field('orgs.about', 'orgs.about_hint', about), directoryRadios(directory, (d) => { directory = d; }));
      body.append(form);
      const changed = () => !!name.value.trim() && (name.value.trim() !== st.name || about.value !== st.about || directory !== st.directory);
      body.append(waitFor(btn('orgs.settings_submit', 'orgs.settings_submit_hint', async () => {
        const a = { act: 'settings', name: name.value.trim() !== st.name ? name.value.trim() : null, about: about.value !== st.about ? about.value : null, directory: directory !== st.directory ? directory : null };
        if (a.name == null && a.about == null && a.directory == null) return;
        await act(a);
        render();
      }, 'primary'), form, changed));
    } else if (ui.tab === 'me') {
      if (!mine) {
        body.append(el('p', 'og-muted', t('orgs.not_member')));
      } else {
        const name = textInput(mine.name || '', 60);
        let level = mine.listing;
        const form = el('div', 'hos-card');
        form.append(field('orgs.me_name', 'orgs.me_name_hint', name), choose('orgs.me_level', 'orgs.listing.', ['members', 'organisers'], level, (l) => { level = l; }));
        body.append(form);
        body.append(btn('orgs.me_submit', 'orgs.me_submit_hint', async () => { await act({ act: 'listing', name: name.value.trim(), level }); render(); }, 'primary'));
        doorSection(body, st, m);
        if (mine.role === org.OWNER) body.append(el('p', 'og-muted', t('orgs.leave_owner')));
        else body.append(btn('orgs.leave', 'orgs.leave_hint', async () => { await act({ act: 'leave' }); render(); }, 'danger'));
      }
      handover(body, st, m, act);
      body.append(btn('orgs.forget', 'orgs.forget_hint', async () => { await E.forget(orgId); ui.view = 'list'; ui.selected = null; render(); }, 'danger'));
    }
  }

  function start() {
    $('og-found').addEventListener('click', () => goTo('found'));
    $('og-open').addEventListener('click', () => goTo('open'));
    E.subscribe(onEngine);
    render();
    // The engine signs in on a relay session of its own (this page has no other socket), and keeps
    // the once-a-minute pump (the daily read of my rows on a connection held for days).
    E.start();
  }

  /** What the engine tells the page: draw again, a line to show, an invitation that came in the mail
   *  (`stored`, another tab's write, changes nothing here: a tab that does not keep the organisations
   *  shows only that they are open in another tab). */
  function onEngine(ev) {
    if (ev.type === 'changed') render();
    else if (ev.type === 'say') say(t(ev.key, ev.vars));
    else if (ev.type === 'invited') { ui.pending = { orgId: ev.orgId, inviteId: ev.inviteId }; say(t('orgs.mail.invited', { org: ev.org })); }
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start); else start();
})();
