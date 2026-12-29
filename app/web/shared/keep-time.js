// How long a room keeps its messages (2026-12-24, docs/design/chat-channels.md section 9): the
// words, and the picker the Server settings page sets it with. The twin of the desktop app's
// src/gui/widgets/keep_time.rs and of crates/humanity-protocol/src/keep_time.rs; one list of answers
// holds all three (scripts/tests/fixtures/keep-time-v1.json, scripts/tests/keep-time-web.test.js).
//
// ONE UNIT, MINUTES: 0 is forever, and null (or no such field) is no time of the room's own: it goes
// by the server's.
(function () {
  'use strict';

  const HOUR = 60;
  const DAY = 24 * HOUR;
  const YEAR = 365 * DAY;
  /** The longest time that is not forever: ten years. */
  const MINUTES_MAX = 3650 * DAY;
  /** What is sent to take a room's own time away. */
  const AS_SERVER = -1;
  /** What a time is counted in, shortest first, as the picker lists them. */
  const UNITS = [['minutes', 1], ['hours', HOUR], ['days', DAY]];
  /** What the picker starts from when a unit is chosen and there was no number yet. */
  const FIRST_NUMBER = 30;

  const isTime = (m) => typeof m === 'number' && isFinite(m);
  const held = (m) => Math.min(MINUTES_MAX, Math.max(0, Math.floor(m)));

  /** How long a room keeps its messages: its own time when it has one, else the server's (null while
   *  that is not known). */
  function kept(room, server) {
    if (isTime(room) && room >= 0) return held(room);
    return isTime(server) ? held(server) : null;
  }

  /** The largest unit `minutes` is a whole number of, and that number: ['hours', 2] for 120. */
  function unitOf(minutes) {
    const u = UNITS.slice().reverse().find((x) => minutes % x[1] === 0) || UNITS[0];
    return [u[0], minutes / u[1]];
  }

  /** A time in words: "30 minutes", "one day", "one year"; "forever" for 0. */
  function words(minutes) {
    const i = window.i18n;
    if (minutes <= 0) return i.t('keep_time.forever');
    if (minutes === YEAR) return i.t('keep_time.year');
    const said = unitOf(minutes);
    return i.tn('keep_time.' + said[0], said[1]);
  }

  /** The line that says it in a room: "Messages here are kept for 30 minutes. Pinned ones stay." */
  function roomLine(minutes) {
    return minutes <= 0 ? window.i18n.t('chat.kept_always') : window.i18n.t('chat.kept_for', { time: words(minutes) });
  }

  /** Whether going from `now` to `then` deletes messages at once: a shorter time, or any time in
   *  place of forever. */
  function shortens(now, then) {
    return then > 0 && (now <= 0 || then < now);
  }

  /**
   * The picker for `minutes` (null: as the server). `server`: the server's own time where a room may
   * go by it, or null where that cannot be chosen (the server's own). `name` is what it is called for
   * a screen reader, `hintKey` its hint; `changed` is called after each change.
   * Gives { el, value() } with value() in minutes, or null for as the server.
   */
  function picker(minutes, server, name, hintKey, changed) {
    const i = window.i18n;
    const box = document.createElement('span');
    box.className = 'keep-time';
    const number = document.createElement('input');
    number.type = 'number';
    number.className = 'hos-text srv-number';
    number.setAttribute('min', '1');
    number.setAttribute('step', '1');
    number.setAttribute('inputmode', 'numeric');
    number.setAttribute('aria-label', name);
    i.hint(number, 'keep_time.number_hint');
    const unit = document.createElement('select');
    unit.className = 'hos-select';
    unit.setAttribute('aria-label', name);
    i.hint(unit, hintKey);
    const choice = (value, text) => {
      const o = document.createElement('option');
      o.value = value;
      o.textContent = text;
      unit.appendChild(o);
    };
    if (isTime(server)) choice('server', i.t('keep_time.as_server', { time: words(server) }));
    for (const u of UNITS) choice(u[0], i.t('keep_time.unit_' + u[0]));
    choice('forever', i.t('keep_time.forever'));
    const own = isTime(minutes) && minutes >= 0;
    const said = own && minutes > 0 ? unitOf(held(minutes)) : null;
    unit.value = said ? said[0] : own || !isTime(server) ? 'forever' : 'server';
    number.value = String(said ? said[1] : FIRST_NUMBER);
    const per = () => (UNITS.find((u) => u[0] === unit.value) || [])[1];
    const show = () => {
      number.hidden = !per();
      if (per()) number.setAttribute('max', String(MINUTES_MAX / per()));
    };
    show();
    const turned = () => { show(); if (changed) changed(); };
    unit.addEventListener('change', turned);
    number.addEventListener('input', turned);
    number.addEventListener('change', turned);
    box.append(number, unit);
    return {
      el: box,
      value() {
        if (unit.value === 'server') return null;
        // An empty box or 0 is one of the unit, never forever: that is chosen by its name.
        return per() ? held(Math.max(1, Math.floor(Number(number.value) || 0)) * per()) : 0;
      },
    };
  }

  const api = { HOUR, DAY, YEAR, MINUTES_MAX, AS_SERVER, kept, unitOf, words, roomLine, shortens, picker };
  if (typeof window !== 'undefined') window.HosKeepTime = api;
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
})();
