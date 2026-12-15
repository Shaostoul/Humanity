// ── calendar-orgs.js ──────────────────────────────────────────────────────
// Organisations' events in the one Calendar (organisations rung 3d,
// 2026-12-10, docs/design/organisations.md section 8c.10): the website's twin
// of the desktop app's src/gui/calendar_orgs.rs and calendar_month.rs. Pure:
// no page, no storage, no engine. The Calendar page (web/pages/calendar-app.js)
// and the Organisations page (web/pages/orgs-app.js) use it.
//
// - THE CALENDARS: mine first, then one per organisation I belong to, A to Z,
//   each ticked to show or not (the ticks are kept, sealed, with my own events:
//   calendar-mine.js). An organisation's calendar is editable when my role
//   holds `calendar.edit`; the fold refuses anyone else's change in the end.
// - THE DAYS (buckets): every event of every calendar shown, expanded ONCE over
//   the days a view shows (42 for the month) and put in each day it touches,
//   rather than each day expanding every event (42 expansions a render).
// - THE ZONE, READ PER YEAR ONCE A RENDER (frameZone, the desktop's FrameZone):
//   expanding a timed event asks the browser's offset from UTC about three
//   times an occurrence (a Date each), 17,000 times for 1,000 weekly events in
//   a month; instead each year met is read at its months' starts, every change
//   found to the second by halving, and every time looked up in that. Made
//   afresh each render, so nothing is kept between them (the no-caches rule).
// - THE LINK from an organisation's Coming up card: /calendar#org=<id>&day=
//   YYYY-MM-DD. In the FRAGMENT, never a query: a fragment is never sent to the
//   server, so no log learns which organisation anyone looked at.
//
// A classic script in the browser (window.HosCalendarOrgs), a CommonJS module
// under Node (scripts/tests/calendar-orgs-web.test.js).
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  const C = (typeof module === 'object' && module && module.exports)
    ? require('./calendar-event.js')
    : root.HosCalendarEvent;
  const MINE = 'mine';
  const ORG_ID = /^[0-9a-f]{64}$/;
  const DAY_MS = 86400000;

  /** The reader's zone for one render: `raw(ms)` (seconds east of UTC) read once per year met, at
   *  each month's start, every change found by halving to the second; two changes less than a
   *  month apart would be missed (no zone has had them). The returned function answers any ms. */
  function frameZone(raw) {
    const years = new Map();
    // The span the last answer came from, [first ms, the ms after its last, offset]: nearly every
    // time a month asks about falls in the same one (the desktop's FrameZone does the same).
    let span = null;
    const readYear = (year) => {
      const marks = [];
      for (let i = 0; i <= 12; i++) marks.push(C.daysFromCivil(year + Math.floor(i / 12), (i % 12) + 1, 1) * DAY_MS);
      let atMark = raw(marks[0]);
      const changes = [[marks[0], atMark]];
      for (let i = 0; i < 12; i++) {
        const next = raw(marks[i + 1]);
        if (next !== atMark) {
          let lo = Math.floor(marks[i] / 1000);
          let hi = Math.floor(marks[i + 1] / 1000);
          while (hi - lo > 1) {
            const mid = lo + Math.floor((hi - lo) / 2);
            if (raw(mid * 1000) === atMark) lo = mid; else hi = mid;
          }
          changes.push([hi * 1000, next]);
        }
        atMark = next;
      }
      return { from: marks[0], to: marks[12], changes };
    };
    return (ms) => {
      if (span && ms >= span[0] && ms < span[1]) return span[2];
      const year = C.civilFromDays(Math.floor(ms / DAY_MS))[0];
      if (!years.has(year)) years.set(year, readYear(year));
      const y = years.get(year);
      const ch = y.changes;
      let k = ch.length - 1;
      while (k > 0 && ms < ch[k][0]) k--;
      span = [ch[k][0], k + 1 < ch.length ? ch[k + 1][0] : y.to, ch[k][1]];
      return span[2];
    };
  }

  /** The calendars, mine first, then the organisations A to Z (by name, then id). `orgs`:
   *  [{id, name, edit, events}]; `shows(id)`: whether a calendar is ticked to show. */
  function calendars(mineName, orgs, shows) {
    const sorted = [...orgs].sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()) || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0));
    return [{ id: MINE, name: mineName, edit: true, events: null, shown: shows(MINE) }]
      .concat(sorted.map((o) => ({ id: o.id, name: o.name, edit: !!o.edit, events: o.events || [], shown: shows(o.id) })));
  }

  /**
   * Each day of fromDay..toDay (day numbers) with the occurrences touching it:
   * an array of toDay - fromDay + 1 arrays of {cal, e, o}, in calendar order.
   * `cals` as calendars() makes them; `mine` my own live events.
   */
  function buckets(cals, mine, fromDay, toDay, offset) {
    const zone = offset || frameZone(C.localOffsetSecs);
    const days = Array.from({ length: Math.max(0, toDay - fromDay + 1) }, () => []);
    cals.forEach((cal, i) => {
      if (!cal.shown) return;
      for (const e of (cal.id === MINE ? mine : cal.events)) {
        for (const o of C.occurrences(e, fromDay, toDay, zone)) {
          for (let d = Math.max(o.first_day, fromDay); d <= Math.min(o.last_day, toDay); d++) days[d - fromDay].push({ cal: i, e, o });
        }
      }
    });
    return days;
  }

  /** An event the form made, as an organisation's `event` entry carries it: my own fields
   *  (remind, updated_at, deleted) left out, empty ones absent, `cancelled` always. */
  function orgEventFrom(ev) {
    const out = { id: ev.id, title: ev.title };
    for (const k of ['day', 'last_day', 'at', 'until', 'repeat', 'repeat_until']) if (ev[k] !== undefined && ev[k] !== null) out[k] = ev[k];
    for (const k of ['place', 'details', 'color']) if (ev[k]) out[k] = ev[k];
    out.cancelled = !!ev.cancelled;
    return out;
  }

  /**
   * An organisation's next events for its own page: each event's next
   * occurrence not ended by nowMs, soonest first, at most n: [{e, o}]. A
   * cancelled one is included (shown struck through). A month ahead, then a
   * year past that (calendar_orgs.rs coming_up).
   */
  function comingUp(events, nowMs, n, offset) {
    const zone = offset || frameZone(C.localOffsetSecs);
    const today = C.localDay(nowMs, zone);
    const notEnded = (o) => (o.start !== undefined ? Math.max(o.end, o.start + 1) > nowMs : o.last_day >= today);
    const out = [];
    for (const e of events) {
      for (const [from, to] of [[today, today + 31], [today + 32, today + 400]]) {
        const o = C.occurrences(e, from, to, zone).find(notEnded);
        if (o) { out.push({ e, o }); break; }
      }
    }
    out.sort((a, b) => a.o.first_day - b.o.first_day || (a.o.start !== undefined) - (b.o.start !== undefined) || (a.o.start || 0) - (b.o.start || 0));
    return out.slice(0, n);
  }

  /** The Calendar's address for an organisation's day, in the fragment (the file's words). */
  function link(orgId, day) {
    return '/calendar#org=' + encodeURIComponent(orgId) + '&day=' + encodeURIComponent(day);
  }

  /** What a Calendar address's fragment asks for: {org, day}, each null when absent or not one. */
  function parseFragment(hash) {
    const out = { org: null, day: null };
    const h = String(hash || '').replace(/^#/, '');
    for (const part of h.split('&')) {
      const i = part.indexOf('=');
      if (i < 0) continue;
      let v;
      try { v = decodeURIComponent(part.slice(i + 1)); } catch (_e) { continue; }
      const k = part.slice(0, i);
      if (k === 'org' && ORG_ID.test(v)) out.org = v;
      if (k === 'day' && C.parseDate(v) !== null) out.day = v;
    }
    return out;
  }

  const api = { MINE, frameZone, calendars, buckets, orgEventFrom, comingUp, link, parseFragment };
  root.HosCalendarOrgs = api;
  if (typeof module === 'object' && module && module.exports) module.exports = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
