/* ── chat-reminders.js ───────────────────────────────────────────────────────
 * The Calendar's reminders on the website (organisations rung 3f, 2026-12-14,
 * docs/design/organisations.md section 8c.4): the desktop's
 * src/engine/reminders.rs mirrored, in the Chat tab.
 *
 * - WHERE IT RINGS: only from an open Chat tab, and one of them: the tab
 *   holding the Web Locks lock `calendar-reminders:<identity>` (another Chat
 *   tab waits for it, and takes over when that tab closes). Never a web push,
 *   never a time sent to a server (docs/design/tasks.md section 8): worked out
 *   from what this browser holds, rung through the chat's own notices
 *   (HosChatNotify.onReminder: THE rule, kind event_reminder, scope device:
 *   only Mute everything and quiet hours stop it).
 * - WHAT RINGS: my own events that have a reminder, and each organisation's
 *   events whose occurrence I answered Going or Maybe to, at the reminder
 *   picked on its card in this browser, else data/calendar/event_form.json's
 *   org_remind_default (read strictly, calendar-remind.js readDefault). When
 *   one is due, and each occurrence ringing once, is calendar-remind.js (the
 *   twin of humanity_protocol::calendar_remind); what rang is kept, sealed,
 *   with my own events (calendar-mine.js), so it never rings twice, also after
 *   the tab is opened again. One the rule holds back is not remembered: it is
 *   looked at again each minute and rings when the hold ends, while it is
 *   still due.
 * - WHEN: once a minute. The first look waits a minute for the server's
 *   switches (quiet hours) unless they are here already: a reminder never
 *   waits for them, so a server out of reach cannot silence it.
 * - AN ORGANISATION'S EVENTS: read from the organisations' store as the
 *   Organisations or Calendar page left it (HosOrgEngine.peek: read only,
 *   never the lock those pages keep the organisations with), so what changed
 *   since one of them was last open arrives with them. Folding an organisation
 *   checks every signature of its log, so each fold is kept between looks
 *   while its log is the same and refolded every hour (a fold depends on the
 *   time too). reuse: site: the folds (`folds`) are rebuilt on every look with
 *   the reuse switch off (localStorage humanity_no_reuse = "1").
 *
 * window.HosChatReminders.dueNow is pure (scripts/tests/chat-reminders-web.test.js
 * drives it, and calendar-orgs-web.test.js drives orgsOf on the real engine); start() runs them
 * in the page. Every word by key from
 * data/i18n/en.json.
 */
(function (root) {
  'use strict';

  var node = typeof module === 'object' && module && module.exports;
  var C = node ? require('../shared/calendar-event.js') : root.HosCalendarEvent;
  var R = node ? require('../shared/calendar-remind.js') : root.HosCalendarRemind;

  var KIND = 'event_reminder';
  var EVERY = 60 * 1000;
  var REFOLD = 60 * 60 * 1000;

  /** "December 19" for a day number (the desktop's calendar.rs date_short). */
  function dateShort(day, t) {
    var ymd = C.civilFromDays(day);
    return t('calendar.date_short', { month: t('calendar.month_' + ymd[1]), day: ymd[2] });
  }

  /** A reminder's candidate: from the calendar `calName`, saying the title and when. */
  function candidate(cal, calName, title, o, rang, offset, t) {
    var date = dateShort(o.first_day, t);
    var text = o.start !== undefined
      ? t('calendar.reminder_body_at', { title: title, date: date, time: R.clock(o.start, offset) })
      : t('calendar.reminder_body_day', { title: title, date: date });
    return {
      kind: KIND, from_me: false, server: '', room: null,
      conversation: 'cal:' + cal + '/' + C.dateString(o.first_day) + '/' + rang.event + '/' + rang.n,
      sender: calName, room_name: '', text: text, from_friend: false, from_allowed: false, from_level: null,
      event: '', count: 0, variant: '',
    };
  }

  /**
   * The reminders due at `now` (for a reader in zone `offset`) that have not rung in this browser:
   * my own events' first (`mine`: calendar-mine.js's store), then each organisation's events whose
   * occurrence I answered Going or Maybe to, at the reminder picked on its card, else `orgDefault`.
   * `orgs`: [{id, name, events: [event record], answer(event, n) -> 'yes' | 'maybe' | 'no' | null}].
   * Each [{c, rang}]: the notice's candidate and the occurrence, remembered once it rings.
   */
  function dueNow(mine, orgs, now, offset, orgDefault, t) {
    var out = [];
    var mineName = t('calendar.reminder_mine');
    mine.events().forEach(function (e) {
      if (e.remind === undefined || e.remind === null) return;
      R.due(e, e.remind, now, offset).forEach(function (o) {
        var rang = R.rangOf(R.MINE, e.id, o, offset);
        if (!mine.hasRung(rang)) out.push({ c: candidate(R.MINE, mineName, e.title, o, rang, offset, t), rang: rang });
      });
    });
    (orgs || []).forEach(function (org) {
      org.events.forEach(function (e) {
        var kept = mine.orgRemindOf(org.id, e.id);
        var minutes = kept === undefined ? orgDefault : kept;
        if (minutes === null || minutes === undefined) return;
        R.due(e, minutes, now, offset).forEach(function (o) {
          var say = org.answer(e.id, o.n);
          if (say !== 'yes' && say !== 'maybe') return;
          var rang = R.rangOf(org.id, e.id, o, offset);
          if (!mine.hasRung(rang)) out.push({ c: candidate(org.id, org.name, e.title, o, rang, offset, t), rang: rang });
        });
      });
    });
    return out;
  }

  /**
   * One look: each reminder due is handed to `ring(c)` (the rule and the notice; it answers the
   * rule's {why}), remembered as rung only when it rang ('notify'), what rang over a day ago
   * forgotten, and the record saved when anything changed. Answers the conversations rung.
   */
  async function look(mine, orgs, now, offset, orgDefault, t, ring) {
    var rung = [];
    dueNow(mine, orgs, now, offset, orgDefault, t).forEach(function (d) {
      var answer = ring(d.c);
      if (answer && answer.why === 'notify') {
        mine.noteRang(d.rang);
        rung.push(d.c.conversation);
      }
    });
    var forgot = mine.forgetOldRang(now);
    if (rung.length || forgot) await mine.save();
    return rung;
  }

  // ── In the page ──────────────────────────────────────────────────────────

  function T(key, vars) { return root.i18n ? root.i18n.t(key, vars) : key; }
  function reuseOn() {
    try { return root.localStorage.getItem('humanity_no_reuse') !== '1'; } catch (_) { return true; }
  }

  var store = null;
  var orgDefault = null;
  // reuse: site: org id -> {tag, at, st}; rebuilt every look with the reuse switch off (above).
  var folds = new Map();

  /** event_form.json's org_remind_default, read strictly (null: none, or the file not read). */
  async function readDefault() {
    try {
      var r = await fetch('/data/calendar/event_form.json', { cache: 'no-cache' });
      if (!r.ok) return null;
      return R.readDefault((await r.json()).org_remind_default);
    } catch (_) { return null; }
  }

  /** The organisations I belong to, from what the engine `E` (HosOrgEngine) finds in the store,
   *  read only: [{id, name, events, answer}], as dueNow takes them. */
  async function orgsOf(E, now) {
    if (!E || typeof E.peek !== 'function') return [];
    var held = await E.peek();
    if (!held) return [];
    var deps = await E.deps();
    var out = [];
    var seen = new Set();
    for (var id of Object.keys(held.logs)) {
      seen.add(id);
      var tag = (held.ids[id] || []).join(',');
      var f = folds.get(id);
      if (!f || !reuseOn() || f.tag !== tag || now - f.at >= REFOLD) {
        f = { tag: tag, at: now, st: await E.stateOf(held.logs, id) };
        folds.set(id, f);
      }
      var st = f.st;
      var member = st && deps.org.memberOf(st, held.me);
      if (!member) continue;
      var book = held.books[id] || deps.ans.newBook();
      var did = held.did;
      out.push({
        id: id,
        name: st.name,
        events: Array.from(st.events.values()).map(function (r) { return r.event; }),
        answer: function (event, n) { var a = deps.ans.of(book, did, event, n); return a ? a.say : null; },
      });
    }
    // An organisation no longer in the store is no longer folded.
    Array.from(folds.keys()).forEach(function (id) { if (!seen.has(id)) folds.delete(id); });
    return out;
  }

  /** Open my events' sealed record (as the Calendar page does): null without an identity here. */
  async function openStore() {
    var M = root.HosCalendarMine;
    if (!M || typeof root.getPqIdentity !== 'function' || typeof root.getPqRecoverySeed !== 'function' || !root.indexedDB) return null;
    var id = await root.getPqIdentity();
    var seed = id && await root.getPqRecoverySeed();
    if (!id || !seed) return null;
    var s = await M.openStore(id.dilithiumPublicHex, await M.keyFromSeed(seed), root.indexedDB);
    await s.load();
    return { s: s, me: id.dilithiumPublicHex };
  }

  /** The look the page runs each minute: what other tabs wrote taken in first. */
  async function lookNow() {
    var N = root.HosChatNotify;
    if (!store || !N || typeof N.onReminder !== 'function') return;
    var now = Date.now();
    await store.refresh();
    var orgs = [];
    try { orgs = await orgsOf(root.HosOrgEngine, now); } catch (e) { console.info('[reminders] the organisations are not read here:', e && e.message); }
    // The chat's own focus flag (app.js), as its task notices read it.
    var focused = typeof windowFocused === 'undefined' ? !root.document.hidden : windowFocused; // eslint-disable-line no-undef
    var canShow = ('Notification' in root) && root.Notification.permission === 'granted';
    await look(store, orgs, now, C.localOffsetSecs, orgDefault, T, function (c) { return N.onReminder(c, focused, canShow); });
  }

  var started = false;
  /** Begin, once: open my events, take the lock (or wait for it), then look once a minute. */
  function start() {
    if (started) return;
    started = true;
    var began = Date.now();
    (async function () {
      var opened = null;
      // The identity may come later (a phrase restored, a key unlocked): asked once a minute.
      while (!opened) {
        try { opened = await openStore(); } catch (e) { console.info('[reminders] my events are not open here:', e && e.message); }
        if (!opened) await new Promise(function (r) { setTimeout(r, EVERY); });
      }
      orgDefault = await readDefault();
      var go = function () {
        store = opened.s;
        var tick = function () {
          var N = root.HosChatNotify;
          // The first look waits for the server's switches, or a minute.
          if (N && typeof N.prefsLoaded === 'function' && !N.prefsLoaded() && Date.now() - began < EVERY) return;
          lookNow().catch(function (e) { console.warn('[reminders] a look failed:', e && e.message); });
        };
        tick();
        setInterval(tick, EVERY);
        return new Promise(function () {}); // the lock is held until the tab closes
      };
      var locks = root.navigator && root.navigator.locks;
      if (locks && typeof locks.request === 'function') locks.request('calendar-reminders:' + opened.me, go).catch(function () { go(); });
      else go();
    })();
  }

  var api = { KIND: KIND, dueNow: dueNow, look: look, orgsOf: orgsOf, start: start };
  root.HosChatReminders = api;
  if (node) module.exports = api;
  else if (root.document) {
    // After the chat is up: nothing here is needed for the first paint.
    root.setTimeout(start, 3000);
  }
})(typeof globalThis !== 'undefined' ? globalThis : this);
