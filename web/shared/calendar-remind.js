// ── calendar-remind.js ────────────────────────────────────────────────────
// Reminders for the Calendar's events (organisations rung 3f, 2026-12-14,
// docs/design/organisations.md section 8c.4): the website's twin of
// crates/humanity-protocol/src/calendar_remind.rs, held to the same answers
// and the same bytes by scripts/tests/fixtures/calendar-remind-v1.json.
//
// - WORKED OUT ON THE DEVICE ONLY: from what this browser holds, rung through
//   the chat tab's own notices (web/chat/chat-reminders.js); never a web push,
//   never a time sent to a server (docs/design/tasks.md section 8).
// - WHEN ONE IS DUE (due, isDue): `remind` minutes before an occurrence
//   starts (a timed event at its start, an all-day one at the first local
//   midnight of its first day, startOf), until it starts, or GRACE_MS after
//   it fell due when that is later (a reminder at the start). An event called
//   off never rings.
// - EACH OCCURRENCE RINGS ONCE: the device remembers what rang by calendar,
//   event, occurrence number and start (`rang`), forgotten a day after the
//   start (prune). One held back by quiet hours or Mute everything is not
//   remembered, so it rings when the hold ends while it is still due.
// - AN ORGANISATION'S EVENT: the time chosen on its card is kept on this
//   device per organisation and event (`org_remind`: minutes, or null for
//   none); with none kept, event_form.json's org_remind_default applies.
// - READ STRICTLY, THE SAME IN BOTH APPS (readRang, readChoices): exactly the
//   keys, the calendar ('mine' or 64 lowercase hex; organisations only in
//   org_remind) and the event (32 lowercase hex) in their one spelling, whole
//   numbers from 0 to 2^53 - 1, remind null or at most REMIND_MAX; one item
//   read otherwise refuses its whole list. The organisations' default from
//   event_form.json is read the same way (readDefault).
//
// A classic script in the browser (its names land on window.HosCalendarRemind),
// a CommonJS module under Node (scripts/tests/calendar-remind-web.test.js).
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  const node = typeof module === 'object' && module && module.exports;
  const C = node ? require('./calendar-event.js') : root.HosCalendarEvent;
  // Looked up when used: a page may load strict-json.js after this file (the Calendar page does).
  const J = node ? require('./strict-json.js') : null;
  const wholeNumber = (v) => (J || root.HosStrictJson).wholeNumber(v);

  const MINUTE_MS = 60000;
  const GRACE_MS = 5 * MINUTE_MS;
  const RANG_MAX = 2000;
  const CHOICES_MAX = 2000;
  const MINE = 'mine';

  const isOrgId = (id) => typeof id === 'string' && /^[0-9a-f]{64}$/.test(id);
  const isCalId = (id) => id === MINE || isOrgId(id);
  const own = (o, k) => Object.prototype.hasOwnProperty.call(o, k);
  const isObject = (v) => v !== null && typeof v === 'object' && !Array.isArray(v);

  /** When occurrence `o` starts (Unix ms): a timed one's start, an all-day one's local midnight. */
  function startOf(o, offset) {
    return o.start !== undefined ? o.start : C.utcOfLocal(o.first_day * C.DAY_MS, offset);
  }

  /** Is the reminder `remind` minutes before an occurrence starting at `start` due at `now`? */
  function isDue(start, remind, now) {
    const at = start - remind * MINUTE_MS;
    return at <= now && now < Math.max(start, at + GRACE_MS);
  }

  /** The occurrences of event `e` whose reminder `remind` minutes before is due at `now`. */
  function due(e, remind, now, offset) {
    if (!e || e.cancelled || !Number.isInteger(remind) || remind < 0 || remind > C.REMIND_MAX) return [];
    const from = C.localDay(now - GRACE_MS, offset) - 1;
    const to = C.localDay(now + remind * MINUTE_MS, offset) + 1;
    return C.occurrences(e, from, to, offset).filter((o) => isDue(startOf(o, offset), remind, now));
  }

  /** The `rang` entry for occurrence `o` of `event` in calendar `cal` (keys in byte order). */
  function rangOf(cal, event, o, offset) {
    return { cal, event, n: o.n, start: Math.max(0, startOf(o, offset)) };
  }

  /** One `rang` entry read strictly, or null. */
  function rangFrom(v) {
    if (!isObject(v) || Object.keys(v).length !== 4 || !own(v, 'cal') || !own(v, 'event') || !own(v, 'n') || !own(v, 'start')) return null;
    if (!isCalId(v.cal) || typeof v.event !== 'string' || !C.isId(v.event)) return null;
    const n = wholeNumber(v.n);
    const start = wholeNumber(v.start);
    return n === null || start === null ? null : { cal: v.cal, event: v.event, n, start };
  }

  /** One `org_remind` choice read strictly, or null. */
  function choiceFrom(v) {
    if (!isObject(v) || Object.keys(v).length !== 3 || !own(v, 'cal') || !own(v, 'event') || !own(v, 'remind')) return null;
    if (!isOrgId(v.cal) || typeof v.event !== 'string' || !C.isId(v.event)) return null;
    let remind = null;
    if (v.remind !== null) {
      remind = wholeNumber(v.remind);
      if (remind === null || remind > C.REMIND_MAX) return null;
    }
    return { cal: v.cal, event: v.event, remind };
  }

  function readList(v, max, one) {
    if (!Array.isArray(v) || v.length > max) return [];
    const out = [];
    for (const item of v) {
      const x = one(item);
      if (!x) return [];
      out.push(x);
    }
    return out;
  }

  /** A body's `rang` read strictly: absent or refused is []. */
  function readRang(v) { return readList(v, RANG_MAX, rangFrom); }
  /** A body's `org_remind` read strictly: absent or refused is []. */
  function readChoices(v) { return readList(v, CHOICES_MAX, choiceFrom); }

  /** The choice kept for `event` of organisation `cal`: minutes, null (none), or undefined (none kept). */
  function choiceOf(choices, cal, event) {
    for (let i = choices.length - 1; i >= 0; i--) {
      if (choices[i].cal === cal && choices[i].event === event) return choices[i].remind;
    }
    return undefined;
  }

  /** Keep `remind` (minutes or null) for `event` of `cal`: a new list, or null when nothing changed. */
  function setChoice(choices, cal, event, remind) {
    if (!isOrgId(cal) || !C.isId(event) || (remind !== null && (!Number.isInteger(remind) || remind < 0 || remind > C.REMIND_MAX))) return null;
    if (choiceOf(choices, cal, event) === remind) return null;
    const out = choices.filter((c) => !(c.cal === cal && c.event === event));
    out.push({ cal, event, remind });
    return out.slice(Math.max(0, out.length - CHOICES_MAX));
  }

  /** What rang more than a day before `now` forgotten (and past RANG_MAX the earliest starts): a new list. */
  function prune(rang, now) {
    let out = rang.filter((r) => r.start >= now - C.DAY_MS);
    if (out.length > RANG_MAX) {
      // The latest starts kept; a tie in the desktop's order (calendar, event, number).
      const cmp = (a, b) => (a < b ? -1 : a > b ? 1 : 0);
      out = out.slice().sort((a, b) => b.start - a.start || cmp(a.cal, b.cal) || cmp(a.event, b.event) || a.n - b.n).slice(0, RANG_MAX);
    }
    return out;
  }

  /** Has occurrence `r` (a rangOf) rung already? */
  function hasRung(rang, r) {
    return rang.some((x) => x.cal === r.cal && x.event === r.event && x.n === r.n && x.start === r.start);
  }

  /** `rang` with `more` added, each once (two tabs' lists taken together). */
  function union(rang, more) {
    const out = rang.slice();
    for (const r of more) if (!hasRung(out, r)) out.push(r);
    return out;
  }

  /** event_form.json's org_remind_default read strictly: whole minutes up to REMIND_MAX, else null. */
  function readDefault(v) {
    if (v === undefined || v === null) return null;
    const m = wholeNumber(v);
    return m === null || m > C.REMIND_MAX ? null : m;
  }

  /** HH:MM of Unix ms `ms` on the reader's clock (calendar_remind.rs `clock`). */
  function clock(ms, offset) {
    const minutes = Math.floor((((ms + offset(ms) * 1000) % C.DAY_MS) + C.DAY_MS) % C.DAY_MS / MINUTE_MS);
    const pad = (x) => String(x).padStart(2, '0');
    return pad(Math.floor(minutes / 60)) + ':' + pad(minutes % 60);
  }

  const api = {
    MINUTE_MS, GRACE_MS, RANG_MAX, CHOICES_MAX, MINE, isOrgId, isCalId,
    startOf, isDue, due, rangOf, readRang, readChoices, readDefault, choiceOf, setChoice, prune, hasRung, union, clock,
  };
  root.HosCalendarRemind = api;
  if (node) module.exports = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
