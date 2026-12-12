// ── calendar-event.js ─────────────────────────────────────────────────────
// One calendar event (docs/design/organisations.md section 8c.2, rung 3a,
// 2026-12-10): the website's twin of the shared Rust module
// crates/humanity-protocol/src/calendar.rs. The same record, the same limits,
// the same refusals, the same repeats and the same merge, held to the desktop
// app's bytes by scripts/tests/fixtures/calendar-event-v1.json. My own events
// use it on the Calendar page (web/shared/calendar-mine.js keeps them), and
// an organisation's events use its rules and its repeats (rung 3d, below).
//
// - THE RECORD: id (32 lowercase hex), title (1 to 120 characters), exactly one
//   of day (YYYY-MM-DD, with last_day) or at (Unix ms, with until after it),
//   repeat (daily, weekly, monthly, yearly) with repeat_until (a date), place
//   (up to 200), details (up to 2,000), color (#rrggbb), cancelled; my own
//   events also remind (minutes before), updated_at and deleted. Written in
//   that order with empty fields left out, as the desktop app writes them.
// - REFUSED, NOT MENDED: a record that breaks a rule is refused whole (null),
//   so a kept record writes back to the bytes it was read from; only a
//   deletion is mended to its id and time.
// - REPEATS step in the READER'S own calendar from the first occurrence's local
//   date and time; monthly on the 31st skips the months without one, yearly on
//   29 February the years without one; occurrences are numbered by step, the
//   same in every time zone. No time-zone database (8c.9): seen from another
//   zone a repeat may be an hour off around a daylight-saving change.
// - THE MERGE: the larger updated_at wins; at the same time a deletion wins;
//   two different versions at the same time keep the one whose written JSON
//   sorts later BY ITS UTF-8 BYTES (the desktop's order; JavaScript's own string
//   order is by UTF-16 units, which differs past U+FFFF).
// - ONE SET OF RULES FOR BOTH RECORDS (rung 3d, 2026-12-10): an organisation's
//   `event` entry carries the same fields, so its checks are shapeProblem and
//   limitProblem here, with the three rules the two records were frozen with
//   apart (RULES.org: a timed event needs its end, a colour in either case, a
//   repeat may not stop before its first day; RULES.mine is freer on all three),
//   and its repeats are occurrences here. web/shared/org-log.js imports this
//   file for them, as calendar.rs serves org.rs.
//
// A classic script in the browser (its names land on window.HosCalendarEvent),
// a CommonJS module under Node (scripts/tests/calendar-event-web.test.js); an
// ES module that imports it for its effect (org-log.js) reads
// globalThis.HosCalendarEvent, set in every case.
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  // The limits (crates/humanity-protocol/src/calendar.rs).
  const TITLE_MAX = 120;
  const PLACE_MAX = 200;
  const DETAILS_MAX = 2000;
  const REMIND_MAX = 40320;
  const TIME_MAX = Number.MAX_SAFE_INTEGER;
  const DAY_MS = 86400000;
  const REPEATS = ['daily', 'weekly', 'monthly', 'yearly'];
  // The most steps one expansion takes (calendar.rs STEPS_MAX).
  const STEPS_MAX = 100000;

  const ID_RE = /^[0-9a-f]{32}$/;
  const COLOR_RE = /^#[0-9a-f]{6}$/;
  const DATE_RE = /^(\d{4})-(\d{2})-(\d{2})$/;
  // Unicode's control characters (Cc), and the same without the tab and the line break.
  const CONTROL = /[\u0000-\u001F\u007F-\u009F]/;
  const CONTROL_BUT_LINES = /[\u0000-\u0008\u000B-\u001F\u007F-\u009F]/;

  const isId = (id) => typeof id === 'string' && ID_RE.test(id);
  const isColor = (c) => typeof c === 'string' && COLOR_RE.test(c);
  const isTime = (n) => Number.isSafeInteger(n) && n >= 0;
  const chars = (s) => Array.from(s).length;
  const floorDiv = (a, b) => Math.floor(a / b);
  const mod = (a, b) => a - floorDiv(a, b) * b;

  // ── Dates ──────────────────────────────────────────────────────────────

  function isLeap(y) { return (y % 4 === 0 && y % 100 !== 0) || y % 400 === 0; }

  function daysInMonth(y, m) {
    if (m === 2) return isLeap(y) ? 29 : 28;
    if ([4, 6, 9, 11].includes(m)) return 30;
    return m >= 1 && m <= 12 ? 31 : 0;
  }

  /** The day number (days since 1970-01-01) of a date: Howard Hinnant's days_from_civil. */
  function daysFromCivil(y, m, d) {
    const yy = m <= 2 ? y - 1 : y;
    const era = floorDiv(yy, 400);
    const yoe = yy - era * 400;
    const mp = (m + 9) % 12;
    const doy = Math.floor((153 * mp + 2) / 5) + d - 1;
    const doe = yoe * 365 + Math.floor(yoe / 4) - Math.floor(yoe / 100) + doy;
    return era * 146097 + doe - 719468;
  }

  /** [year, month, day] of a day number: Howard Hinnant's civil_from_days. */
  function civilFromDays(z0) {
    const z = z0 + 719468;
    const era = floorDiv(z, 146097);
    const doe = z - era * 146097;
    const yoe = Math.floor((doe - Math.floor(doe / 1460) + Math.floor(doe / 36524) - Math.floor(doe / 146096)) / 365);
    const doy = doe - (365 * yoe + Math.floor(yoe / 4) - Math.floor(yoe / 100));
    const mp = Math.floor((5 * doy + 2) / 153);
    const d = doy - Math.floor((153 * mp + 2) / 5) + 1;
    const m = mp < 10 ? mp + 3 : mp - 9;
    return [yoe + era * 400 + (m <= 2 ? 1 : 0), m, d];
  }

  /** The day number of YYYY-MM-DD, or null when it is not exactly that or not a real date. */
  function parseDate(s) {
    const m = typeof s === 'string' ? DATE_RE.exec(s) : null;
    if (!m) return null;
    const y = Number(m[1]);
    const mo = Number(m[2]);
    const d = Number(m[3]);
    if (mo < 1 || mo > 12 || d < 1 || d > daysInMonth(y, mo)) return null;
    return daysFromCivil(y, mo, d);
  }

  /** YYYY-MM-DD for a day number. */
  function dateString(day) {
    const [y, m, d] = civilFromDays(day);
    return `${String(y).padStart(4, '0')}-${String(m).padStart(2, '0')}-${String(d).padStart(2, '0')}`;
  }

  // ── The record ─────────────────────────────────────────────────────────

  /** A deletion: the id and when, nothing else (no time written when it is 0, as the desktop). */
  function gone(id, at) {
    const out = { id, deleted: true };
    if (at) out.updated_at = at;
    return out;
  }

  const wordsOk = (s, max, lines) => typeof s === 'string' && chars(s) <= max && !(lines ? CONTROL_BUT_LINES : CONTROL).test(s);

  // ── The field rules, one copy for both records (calendar.rs shape_problem) ──

  /** The three rules where the two records differ (the file's words). */
  const RULES = {
    mine: { untilNeeded: false, colorAnyCase: false, repeatUntilFromDay: false },
    org: { untilNeeded: true, colorAnyCase: true, repeatUntilFromDay: true },
  };
  const COLOR_ANY_CASE_RE = /^#[0-9a-fA-F]{6}$/;
  const given = (x) => x !== undefined && x !== null;

  /**
   * What makes an event unreadable, its shape, as the field's name ('id',
   * 'title', 'when', 'repeat', 'place', 'details', 'color'), or null; checked
   * before the limits, in calendar.rs's order. `e` holds either record's fields
   * (an absent one undefined or null; a place or details may also be '').
   */
  function shapeProblem(e, rules) {
    if (!isId(e.id)) return 'id';
    if (!wordsOk(e.title, Infinity, false)) return 'title';
    const day = given(e.day) ? e.day : null;
    const at = given(e.at) ? e.at : null;
    const until = given(e.until) ? e.until : null;
    if (day !== null && at === null) {
      const first = parseDate(day);
      if (first === null || until !== null) return 'when';
      if (given(e.last_day)) {
        const last = parseDate(e.last_day);
        if (last === null || last < first) return 'when';
      }
    } else if (day === null && at !== null) {
      if (given(e.last_day) || !isTime(at)) return 'when';
      if (until === null ? rules.untilNeeded : !isTime(until) || until <= at) return 'when';
    } else {
      return 'when';
    }
    if (given(e.repeat_until)) {
      const last = parseDate(e.repeat_until);
      if (last === null || !given(e.repeat)) return 'repeat';
      if (rules.repeatUntilFromDay && day !== null && last < parseDate(day)) return 'repeat';
    }
    if (given(e.place) && !wordsOk(e.place, Infinity, false)) return 'place';
    if (given(e.details) && !wordsOk(e.details, Infinity, true)) return 'details';
    if (given(e.color) && !(typeof e.color === 'string' && (rules.colorAnyCase ? COLOR_ANY_CASE_RE : COLOR_RE).test(e.color))) return 'color';
    return null;
  }

  /** Which words are empty where words are needed (the title) or over their limit, or null. */
  function limitProblem(e) {
    if (!e.title || chars(e.title) > TITLE_MAX) return 'title';
    if (given(e.place) && chars(e.place) > PLACE_MAX) return 'place';
    if (given(e.details) && chars(e.details) > DETAILS_MAX) return 'details';
    return null;
  }

  /** Everything wrong with an event's fields, its shape first, or null. */
  function problem(e, rules) {
    return shapeProblem(e, rules) || limitProblem(e);
  }

  /**
   * The record as it may be kept, in the desktop's field order with empty ones
   * left out, or null when it breaks a rule (the module's words). The type
   * checks are the desktop's reader's: a text field absent or text, an optional
   * field absent, null or of its type, a time a whole number from 0 to 2^53 - 1.
   */
  function normalize(r) {
    if (!r || typeof r !== 'object' || Array.isArray(r) || !isId(r.id)) return null;
    const absent = (k) => r[k] === undefined;
    const optional = (k) => r[k] === undefined || r[k] === null;
    if (!['title', 'place', 'details'].every((k) => absent(k) || typeof r[k] === 'string')) return null;
    if (!['day', 'last_day', 'repeat_until', 'color'].every((k) => optional(k) || typeof r[k] === 'string')) return null;
    if (!['at', 'until'].every((k) => optional(k) || isTime(r[k]))) return null;
    if (!['deleted', 'cancelled'].every((k) => absent(k) || typeof r[k] === 'boolean')) return null;
    if (!(absent('updated_at') || isTime(r.updated_at))) return null;
    if (!(optional('repeat') || REPEATS.includes(r.repeat))) return null;
    if (!(optional('remind') || (Number.isInteger(r.remind) && r.remind >= 0 && r.remind <= 0xffffffff))) return null;
    const updatedAt = r.updated_at || 0;
    if (r.deleted === true) return gone(r.id, updatedAt);

    const title = r.title || '';
    const day = optional('day') ? null : r.day;
    const at = optional('at') ? null : r.at;
    const lastDay = optional('last_day') ? null : r.last_day;
    const until = optional('until') ? null : r.until;
    const repeat = optional('repeat') ? null : r.repeat;
    const repeatUntil = optional('repeat_until') ? null : r.repeat_until;
    const place = r.place || '';
    const details = r.details || '';
    const color = optional('color') ? null : r.color;
    if (problem({ id: r.id, title, day, last_day: lastDay, at, until, repeat, repeat_until: repeatUntil, place, details, color }, RULES.mine)) return null;
    const remind = optional('remind') ? null : r.remind;
    if (remind !== null && remind > REMIND_MAX) return null;

    const out = { id: r.id, title };
    if (day !== null) out.day = day;
    if (lastDay !== null) out.last_day = lastDay;
    if (at !== null) out.at = at;
    if (until !== null) out.until = until;
    if (repeat !== null) out.repeat = repeat;
    if (repeatUntil !== null) out.repeat_until = repeatUntil;
    if (place) out.place = place;
    if (details) out.details = details;
    if (color !== null) out.color = color;
    if (r.cancelled === true) out.cancelled = true;
    if (remind !== null) out.remind = remind;
    if (updatedAt) out.updated_at = updatedAt;
    return out;
  }

  /** The record's written JSON (a normalized record's keys are already in the desktop's order). */
  function toJson(e) {
    return JSON.stringify(e);
  }

  /** The event as an organisation's entry carries it: my own fields left out. */
  function shared(e) {
    const out = {};
    for (const [k, v] of Object.entries(e)) if (!['deleted', 'remind', 'updated_at'].includes(k)) out[k] = v;
    return out;
  }

  /** Compare two texts by their UTF-8 bytes (the desktop's order): negative, 0 or positive. */
  function compareUtf8(a, b) {
    const x = new TextEncoder().encode(a);
    const y = new TextEncoder().encode(b);
    const n = Math.min(x.length, y.length);
    for (let i = 0; i < n; i++) if (x[i] !== y[i]) return x[i] - y[i];
    return x.length - y.length;
  }

  /** Does `a` win over `b` (two versions of one event)? The module's words; the same never wins. */
  function wins(a, b) {
    const at = a.updated_at || 0;
    const bt = b.updated_at || 0;
    if (at !== bt) return at > bt;
    if (!!a.deleted !== !!b.deleted) return !!a.deleted;
    // Written as the desktop writes them (normalized: its field order), then byte by byte.
    return compareUtf8(toJson(normalize(a) || a), toJson(normalize(b) || b)) > 0;
  }

  // ── Repeats ────────────────────────────────────────────────────────────

  /** This browser's offset from UTC at Unix ms `ms`, in seconds east (daylight saving included). */
  function localOffsetSecs(ms) {
    return -new Date(ms).getTimezoneOffset() * 60;
  }

  /** The local day number of Unix ms `ms` in the zone `offset` (ms -> seconds east). */
  function localDay(ms, offset) {
    return floorDiv(ms + offset(ms) * 1000, DAY_MS);
  }

  /** The Unix ms of a local wall time (ms since 1970-01-01 00:00 on the reader's clock). */
  function utcOfLocal(localMs, offset) {
    const guess = localMs - offset(localMs) * 1000;
    return localMs - offset(guess) * 1000;
  }

  function step(first, [fy, fm, fd], repeat, n) {
    if (repeat === 'daily') return first + n;
    if (repeat === 'weekly') return first + 7 * n;
    if (repeat === 'monthly') {
      const t = fm - 1 + n;
      const y = fy + floorDiv(t, 12);
      const m = mod(t, 12) + 1;
      return fd <= daysInMonth(y, m) ? daysFromCivil(y, m, fd) : null;
    }
    const y = fy + n;
    return fd <= daysInMonth(y, fm) ? daysFromCivil(y, fm, fd) : null;
  }

  /**
   * The occurrences of event `e` (a normalized record) touching the local days
   * fromDay..toDay (day numbers), in order, for a reader whose zone is `offset`
   * (default: this browser's): [{n, first_day, last_day, start?, end?}], day
   * numbers and, for a timed event, Unix ms. calendar.rs `occurrences`, step for step.
   */
  function occurrences(e, fromDay, toDay, offset) {
    const zone = offset || localOffsetSecs;
    const out = [];
    if (!e || e.deleted || fromDay > toDay) return out;
    let first;
    let reach;
    let timed = null;
    if (e.day != null && e.at == null) {
      first = parseDate(e.day);
      if (first === null) return out;
      const last = e.last_day != null ? parseDate(e.last_day) : null;
      reach = Math.max(last === null ? first : last, first) - first;
    } else if (e.day == null && e.at != null) {
      const local = e.at + zone(e.at) * 1000;
      const length = Math.max(0, e.until != null ? e.until - e.at : 0);
      first = floorDiv(local, DAY_MS);
      reach = floorDiv(length, DAY_MS) + 1;
      timed = { at: e.at, timeOfDay: mod(local, DAY_MS), length };
    } else {
      return out;
    }
    const make = (n, day) => {
      if (!timed) return { n, first_day: day, last_day: day + reach };
      const start = n === 0 ? timed.at : utcOfLocal(day * DAY_MS + timed.timeOfDay, zone);
      const end = start + timed.length;
      const last = timed.length > 0 ? Math.max(localDay(end - 1, zone), day) : day;
      return { n, first_day: day, last_day: last, start, end };
    };
    if (e.repeat == null) {
      const o = make(0, first);
      if (o.first_day <= toDay && o.last_day >= fromDay) out.push(o);
      return out;
    }
    const ymd = civilFromDays(first);
    const untilDay = e.repeat_until != null ? parseDate(e.repeat_until) : null;
    const reachFrom = fromDay - reach;
    let n;
    if (e.repeat === 'daily') n = reachFrom - first;
    else if (e.repeat === 'weekly') n = floorDiv(reachFrom - first, 7);
    else if (e.repeat === 'monthly') {
      const [y, m] = civilFromDays(reachFrom);
      n = (y - ymd[0]) * 12 + (m - ymd[1]) - 1;
    } else n = civilFromDays(reachFrom)[0] - ymd[0] - 1;
    n = Math.max(0, n);
    for (let i = 0; i < STEPS_MAX; i++) {
      if (n > 0xffffffff) break;
      const day = step(first, ymd, e.repeat, n);
      if (day === null) { n += 1; continue; }
      if (day > toDay || (n > 0 && untilDay !== null && day > untilDay)) break;
      const o = make(n, day);
      if (o.last_day >= fromDay) out.push(o);
      n += 1;
    }
    return out;
  }

  /** A new event id: 128 random bits. */
  function newId() {
    const bytes = root.crypto.getRandomValues(new Uint8Array(16));
    return Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
  }

  const api = {
    TITLE_MAX, PLACE_MAX, DETAILS_MAX, REMIND_MAX, TIME_MAX, DAY_MS, REPEATS,
    isId, isColor, isLeap, daysInMonth, daysFromCivil, civilFromDays, parseDate, dateString,
    RULES, shapeProblem, limitProblem, problem,
    gone, normalize, toJson, shared, compareUtf8, wins,
    localOffsetSecs, localDay, utcOfLocal, occurrences, newId,
  };
  root.HosCalendarEvent = api;
  if (typeof module === 'object' && module && module.exports) module.exports = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
