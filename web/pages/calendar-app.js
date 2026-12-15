// The Calendar, the website's page (web/pages/calendar.html): the mirror of the desktop's
// src/gui/pages/calendar.rs. Moved out of calendar.html (2026-11-20) so the site's
// Content-Security-Policy can refuse inline script (docs/PRIORITIES.md item 6b).
//
// Since 2026-12-10 (organisations rung 3a, docs/design/organisations.md section 8c) the events are
// MY OWN EVENTS: one record (/shared/calendar-event.js, the twin of humanity_protocol::calendar,
// the one an organisation's events will use too), kept encrypted in this browser per identity
// (/shared/calendar-mine.js). Until then they sat in this browser's localStorage in plain sight;
// that is no longer read (no migration before v1.0). Without the identity Chat keeps in this
// browser, the page says my events open with it and adds nothing.
//
// Since rung 3b (2026-12-14, docs/design/organisations.md section 8c.6) MY EVENTS TRAVEL BETWEEN
// MY OWN DEVICES as my tasks do: each change goes as a sealed note to myself into my own mailbox
// and my other devices' notes are merged in (calendar-mine.js notesOn), on this page's relay
// session (startNotes), which the organisation engine shares. The page says so in one line
// (#cal-travel), with what a device away longer than its server keeps mail misses.
//
// Since rung 3d (2026-12-10) ORGANISATIONS' EVENTS show here too, from the shared organisation
// engine (/shared/org-engine.js, started by this page as by the Organisations page): a row of ticks
// above the views shows or hides each calendar (Mine, then each organisation I belong to; kept,
// sealed, with my own events); an organisation's event opens read-only unless my role holds
// calendar.edit, which gives Save and Cancel event, each signed as an `event` entry and sent to
// every member; the form's Calendar choice puts a new event in mine or such an organisation's. The
// Organisations page's Coming up card links here as /calendar#org=<id>&day=YYYY-MM-DD (the
// fragment, never sent to a server). ONE KEEPING TAB (8c.8): in a tab that does not hold the
// engine's lock the organisations are read from what the keeping tab wrote, a change is signed and
// handed to it, and this tab waits in the background to keep them once that tab closes.
// The days a view shows are worked out once a render (/shared/calendar-orgs.js `buckets`).
// ─────────────────────────────────────────────
// Data
// ─────────────────────────────────────────────
const CAL = window.HosCalendarEvent;
const MINE = window.HosCalendarMine;
const CORG = window.HosCalendarOrgs;
const REM = window.HosCalendarRemind;
// My events' store once open (calendar-mine.js openStore), and how opening went.
let store = null;
let mineState = 'opening'; // 'opening', 'open' or 'locked'
// The organisations I belong to, from the engine: [{id, name, edit, events}] (loadOrgs).
let orgCals = [];
// The calendar the open form's event is in: null for mine, else the organisation's id.
let editingCal = null;
// The form's choices, from /data/calendar/event_form.json (the desktop reads the same file).
let formFile = { remind_minutes: [], remind_default: null, org_remind_default: null, colors: [], default_color: '#3498db' };
let editingId = null;
let selectedColor = '#3498db';

const pad2 = (n) => String(n).padStart(2, '0');
/** HH:MM on this browser's clock for Unix ms. */
function clockOf(ms) {
  const d = new Date(ms);
  return `${pad2(d.getHours())}:${pad2(d.getMinutes())}`;
}
/** Words as kept: control characters out (line breaks and tabs kept when `lines`), trimmed. */
function cleanWords(s, lines) {
  return String(s || '').replace(lines ? /[\u0000-\u0008\u000B-\u001F\u007F-\u009F]/g : /[\u0000-\u001F\u007F-\u009F]/g, '').trim();
}

/** The calendars shown and offered: mine, then each organisation I belong to (calendar-orgs.js). */
function calendars() {
  return CORG ? CORG.calendars(i18n.t('calendar.mine'), orgCals, (id) => !store || store.shows(id)) : [];
}

/** What the views show of one occurrence of an event on day `day` (a day number), and its calendar. */
function occurrenceView(e, o, day, cal) {
  const timed = o.start !== undefined && o.first_day === day;
  let startTime = null;
  let endTime = null;
  if (timed) {
    startTime = clockOf(o.start);
    if (o.end > o.start) endTime = CAL.localDay(o.end - 1, CAL.localOffsetSecs) === day ? clockOf(o.end) : '23:59';
  }
  return {
    id: e.id, title: e.title, color: e.color || formFile.default_color, notes: e.details || '', place: e.place || '',
    allday: !timed, startTime, endTime, cancelled: !!e.cancelled, _recurring: !!e.repeat,
    cls: e.cancelled ? ' cancelled' : '', // i18n-exempt: a CSS class name (struck through), not words
    calName: cal ? cal.name : '', org: cal && cal.id !== CORG.MINE ? cal.id : null,
    n: o.n, // which occurrence (0 the first): an organisation's event is answered per occurrence (rung 3e)
  };
}

/** The views of each day from `fromStr` for `n` days: every shown calendar's events expanded once. */
function daysFrom(fromStr, n) {
  const from = CAL ? CAL.parseDate(fromStr) : null;
  if (!store || from === null) return Array.from({ length: n }, () => []);
  const cals = calendars();
  return CORG.buckets(cals, store.events(), from, from + n - 1).map((items, i) => items.map((x) => occurrenceView(x.e, x.o, from + i, cals[x.cal])));
}

function eventsOn(dateStr, views) {
  const out = views || daysFrom(dateStr, 1)[0];
  // Include quests with due dates on this day.
  try {
    const qs = JSON.parse(localStorage.getItem('hos_quests_v1') || '[]');
    for (const q of qs) {
      if (q.due === dateStr && !q.done) {
        out.push({ id: 'quest:'+q.id, title: '⚔️ '+q.title, date: dateStr, color: '#7f5af0', allday: true, _quest: true });
      }
    }
  } catch {}
  return out;
}

// ─────────────────────────────────────────────
// State
// ─────────────────────────────────────────────
const today = new Date();
let cursor = new Date(today);
let view = 'month';

// Day and month names in the person's language (the same keys as the desktop
// app's calendar): dayName(0) is Sunday, monthName(0) is January.
function dayName(i) { return i18n.t(`calendar.weekday_short_${i}`); }
function monthName(i) { return i18n.t(`calendar.month_${i + 1}`); }
function hourLabel(h) {
  if (h === 0) return '';
  if (h < 12) return i18n.t('calendar.hour_am', { h: h });
  return i18n.t('calendar.hour_pm', { h: h === 12 ? 12 : h - 12 });
}
// The words of a hover hint for a control this script makes, escaped for a
// data-tip-desc attribute (the key goes beside it as data-i18n-tip).
function hintWords(key) {
  return esc(i18n.t(key));
}

function fmtDate(d) {
  return `${d.getFullYear()}-${String(d.getMonth()+1).padStart(2,'0')}-${String(d.getDate()).padStart(2,'0')}`;
}
function todayStr() { return fmtDate(today); }

/** A reminder choice's words: "When it starts", "10 minutes before", "1 day before" (the desktop's remind_label). */
function remindLabel(m) {
  if (m === 0) return i18n.t('calendar.remind_at_start');
  if (m % 10080 === 0) return i18n.tn('calendar.remind_weeks', m / 10080);
  if (m % 1440 === 0) return i18n.tn('calendar.remind_days', m / 1440);
  if (m % 60 === 0) return i18n.tn('calendar.remind_hours', m / 60);
  return i18n.tn('calendar.remind_minutes', m);
}

// ─────────────────────────────────────────────
// Navigation
// ─────────────────────────────────────────────
function navigate(dir) {
  if (view === 'month') cursor.setMonth(cursor.getMonth() + dir);
  else if (view === 'week') cursor.setDate(cursor.getDate() + dir * 7);
  else cursor.setDate(cursor.getDate() + dir);
  render();
}

function goToday() {
  cursor = new Date(today);
  render();
}

function setView(v) {
  view = v;
  ['month','week','day'].forEach(x => {
    document.getElementById(x + '-view').style.display = x === v ? 'flex' : 'none';
    document.getElementById('tab-' + x).classList.toggle('active', x === v);
  });
  render();
}

// ─────────────────────────────────────────────
// Render dispatch
// ─────────────────────────────────────────────
function render() {
  updateTitle();
  renderTicks();
  if (view === 'month') renderMonth();
  else if (view === 'week') renderWeek();
  else renderDay();
  renderTodaySidebar();
}

/** Say what went wrong with my events' record, if anything (calendar-mine.js problem() and failed()). */
function showProblem() {
  const box = document.getElementById('cal-problem');
  const p = store && store.problem();
  const failed = store && store.failed();
  let words = '';
  if (p && p.kind === 'kept') words = i18n.t('calendar.kept_aside', { path: p.key });
  else if (p && p.kind === 'unreadable') words = i18n.t('calendar.unreadable', { why: 'IndexedDB' });
  else if (failed) words = i18n.t('calendar.not_saved', { why: failed });
  box.textContent = words;
  box.hidden = !words;
}

/** The ticks above the views: one per calendar, each showing or hiding its events (kept, sealed,
 *  with my own events). Shown once there is more than my own calendar, or mine is ticked off. */
function renderTicks() {
  const box = document.getElementById('cal-ticks');
  if (!box) return;
  const cals = store ? calendars() : [];
  box.textContent = '';
  if (!(cals.length > 1 || cals.some((c) => !c.shown))) { box.hidden = true; return; }
  // Built as elements, never markup: an organisation's name is somebody else's words.
  const label = document.createElement('span');
  label.className = 'cal-ticks-label';
  label.textContent = i18n.t('calendar.calendars');
  box.appendChild(label);
  for (const c of cals) {
    const row = document.createElement('label');
    i18n.hint(row, 'calendar.show_calendar_hint');
    row.className = 'cal-tick';
    const tick = document.createElement('input');
    i18n.hint(tick, 'calendar.show_calendar_hint');
    tick.type = 'checkbox';
    tick.checked = c.shown;
    tick.addEventListener('change', () => setShown(c.id, tick.checked));
    row.append(tick, ' ' + c.name);
    box.appendChild(row);
  }
  box.hidden = false;
}

/** Tick a calendar on or off: kept with my own events, the views drawn again. */
function setShown(id, on) {
  if (!store) return;
  store.setShown(id, !!on);
  store.save().then(showProblem);
  render();
}

function renderTodaySidebar() {
  const td = todayStr();
  const evs = eventsOn(td);
  const dateLabel = document.getElementById('today-date-label');
  const list = document.getElementById('today-events-list');
  dateLabel.textContent = today.toLocaleDateString(i18n.getLanguage(), { month: 'short', day: 'numeric' });

  if (!evs.length) {
    list.innerHTML = '<div class="today-ev-empty">' + esc(i18n.t('calendar.no_events_today')) + '</div>';
    return;
  }

  // Sort: timed events first by time, then all-day
  evs.sort((a, b) => {
    if (a.startTime && !b.startTime) return -1;
    if (!a.startTime && b.startTime) return 1;
    if (a.startTime && b.startTime) return a.startTime.localeCompare(b.startTime);
    return 0;
  });

  const openHint = hintWords('calendar.event_open_hint');
  list.innerHTML = evs.map(e => {
    const timeStr = e.allday || !e.startTime ? esc(i18n.t('calendar.all_day')) :
      esc(e.endTime ? i18n.t('calendar.when_times', { start: e.startTime, end: e.endTime }) : e.startTime);
    const extra = (e.cancelled ? ' ' + esc(i18n.t('calendar.cancelled')) : '') + (e._recurring ? ' ' + esc(i18n.t('calendar.recurring_note')) : '');
    return `<div role="button" tabindex="0" class="today-ev-item${e.cls || ''}" ${hosOn.attr('click', `openEditEvent(${hosArg(e.id)}, ${hosNum(e.n)})`)} title="${esc([e.place, e.notes].filter(Boolean).join('\n'))}" data-i18n-tip="calendar.event_open_hint" data-tip-desc="${openHint}">
      <div class="today-ev-dot" style="background:${esc(e.color || '#3498db')}"></div>
      <div class="today-ev-info">
        <div class="today-ev-title">${esc(e.title)}</div>
        <div class="today-ev-time">${timeStr}${extra}</div>
      </div>
    </div>`;
  }).join('');
}

function updateTitle() {
  let title;
  if (view === 'month') {
    title = i18n.t('calendar.month_year', { month: monthName(cursor.getMonth()), year: cursor.getFullYear() });
  } else if (view === 'week') {
    const ws = weekStart(cursor);
    const we = new Date(ws); we.setDate(we.getDate() + 6);
    const range = { month: monthName(ws.getMonth()), start: ws.getDate(), end: we.getDate(), year: we.getFullYear() };
    if (ws.getMonth() !== we.getMonth()) {
      range.end_month = monthName(we.getMonth());
      title = i18n.t('calendar.week_range_cross', range);
    } else {
      title = i18n.t('calendar.week_range_same', range);
    }
  } else {
    title = i18n.t('calendar.day_title', {
      weekday: dayName(cursor.getDay()), month: monthName(cursor.getMonth()),
      day: cursor.getDate(), year: cursor.getFullYear(),
    });
  }
  document.getElementById('cal-title').textContent = title;
}

// ─────────────────────────────────────────────
// Month view
// ─────────────────────────────────────────────
function renderMonth() {
  const el = document.getElementById('month-view');
  const year = cursor.getFullYear(), month = cursor.getMonth();
  const first = new Date(year, month, 1);
  const last  = new Date(year, month+1, 0);
  const startDow = first.getDay();
  const td = todayStr();

  let html = `<div class="weekday-header">${[0,1,2,3,4,5,6].map(d=>`<div>${esc(dayName(d))}</div>`).join('')}</div>
    <div class="month-grid">`;

  // The 42 days shown, worked out once (calendar-orgs.js buckets), not once per day.
  const days = daysFrom(fmtDate(new Date(year, month, 1 - startDow)), 42);
  let cell = 0;
  // leading days from prev month
  const prevLast = new Date(year, month, 0);
  for (let i = startDow - 1; i >= 0; i--) {
    const d = new Date(year, month-1, prevLast.getDate() - i);
    html += dayCell(d, true, td, days[cell++]);
  }
  // current month
  for (let d = 1; d <= last.getDate(); d++) {
    html += dayCell(new Date(year, month, d), false, td, days[cell++]);
  }
  // trailing days
  const trail = 42 - (startDow + last.getDate());
  for (let d = 1; d <= trail; d++) {
    html += dayCell(new Date(year, month+1, d), true, td, days[cell++]);
  }

  el.innerHTML = html + '</div>';
}

function dayCell(d, otherMonth, todayStr, views) {
  const ds = fmtDate(d);
  const evs = eventsOn(ds, views);
  const isToday = ds === todayStr;
  const maxShow = 3;

  const openHint = hintWords('calendar.event_open_hint');
  const recurringTitle = '↻ ' + esc(i18n.t('calendar.recurring'));
  let chips = evs.slice(0, maxShow).map(e =>
    `<div role="button" tabindex="0" class="event-chip${e.cls || ''}" style="background:${esc(e.color||'#3498db')}" ${hosOn.attr('click', `event.stopPropagation();openEditEvent(${hosArg(e.id)}, ${hosNum(e.n)})`)} title="${e._recurring ? recurringTitle : ''}" data-i18n-tip="calendar.event_open_hint" data-tip-desc="${openHint}">${e._recurring ? '↻ ' : ''}${esc(e.title)}</div>`
  ).join('');
  if (evs.length > maxShow) chips += `<div class="more-chip">${esc(i18n.t('calendar.more', { n: evs.length - maxShow }))}</div>`;

  return `<div role="button" tabindex="0" class="cal-day${otherMonth?' other-month':''}${isToday?' today':''}" ${hosOn.attr('click', `dayClick(${hosArg(ds)})`)} data-i18n-tip="calendar.day_add_hint" data-tip-desc="${hintWords('calendar.day_add_hint')}">
    <div class="day-num">${d.getDate()}</div>
    <div class="day-events">${chips}</div>
  </div>`;
}

// ─────────────────────────────────────────────
// Week view
// ─────────────────────────────────────────────
function weekStart(d) {
  const s = new Date(d);
  s.setDate(s.getDate() - s.getDay());
  return s;
}

function renderWeek() {
  const el = document.getElementById('week-view');
  const ws = weekStart(cursor);
  const td = todayStr();
  const days = Array.from({length:7}, (_,i) => { const x=new Date(ws); x.setDate(ws.getDate()+i); return x; });
  const weekViews = daysFrom(fmtDate(ws), 7);

  let header = `<div class="week-header"><div style="border-right:1px solid var(--bg-secondary)"></div>`;
  days.forEach(d => {
    const isToday = fmtDate(d) === td;
    header += `<div class="week-header-cell${isToday?' today-col':''}">
      <div class="wday">${esc(dayName(d.getDay()))}</div>
      <div class="wdate">${d.getDate()}</div>
    </div>`;
  });
  header += '</div>';

  // Time labels
  let timeCol = '';
  for (let h = 0; h < 24; h++) {
    timeCol += `<div class="week-time-label">${esc(hourLabel(h))}</div>`;
  }

  // Day columns with events
  const hourHint = hintWords('calendar.hour_add_hint');
  const openHint = hintWords('calendar.event_open_hint');
  let daysCols = days.map((d, di) => {
    const ds = fmtDate(d);
    const dayEvs = eventsOn(ds, weekViews[di]).filter(e => !e.allday && e.startTime);
    let cells = '';
    for (let h = 0; h < 24; h++) {
      cells += `<div role="button" tabindex="0" aria-label="${hourHint}" class="week-hour-cell" ${hosOn.attr('click', `dayHourClick(${hosArg(ds)},${hosNum(h)})`)} data-i18n-tip="calendar.hour_add_hint" data-tip-desc="${hourHint}"></div>`;
    }
    let eventMarkup = dayEvs.map(e => {
      const [sh,sm] = e.startTime.split(':').map(Number);
      const [eh,em] = (e.endTime||e.startTime).split(':').map(Number);
      const top = (sh*60+sm) * 48/60;
      const height = Math.max(20, ((eh*60+em)-(sh*60+sm)) * 48/60);
      return `<div role="button" tabindex="0" class="week-event${e.cls || ''}" style="top:${top}px;height:${height}px;background:${esc(e.color||'#3498db')}" ${hosOn.attr('click', `event.stopPropagation();openEditEvent(${hosArg(e.id)}, ${hosNum(e.n)})`)} data-i18n-tip="calendar.event_open_hint" data-tip-desc="${openHint}">${esc(e.title)}</div>`;
    }).join('');
    return `<div class="week-day-col" style="position:relative">${cells}${eventMarkup}</div>`;
  }).join('');

  el.innerHTML = header + `<div class="week-grid-wrap">
    <div class="week-time-col">${timeCol}</div>
    <div class="week-days-grid">${daysCols}</div>
  </div>`;

  positionNowLine('week');
}

// ─────────────────────────────────────────────
// Day view
// ─────────────────────────────────────────────
function renderDay() {
  const el = document.getElementById('day-view');
  const ds = fmtDate(cursor);
  const dayViews = eventsOn(ds);
  const dayEvs = dayViews.filter(e => !e.allday && e.startTime);

  const hourHint = hintWords('calendar.hour_add_hint');
  const openHint = hintWords('calendar.event_open_hint');
  let timeLabels = '', hourCells = '';
  for (let h = 0; h < 24; h++) {
    timeLabels += `<div class="day-hour-label">${esc(hourLabel(h))}</div>`;
    hourCells   += `<div role="button" tabindex="0" aria-label="${hourHint}" class="day-hour-cell" ${hosOn.attr('click', `dayHourClick(${hosArg(ds)},${hosNum(h)})`)} data-i18n-tip="calendar.hour_add_hint" data-tip-desc="${hourHint}"></div>`;
  }

  const eventMarkup = dayEvs.map(e => {
    const [sh,sm] = e.startTime.split(':').map(Number);
    const [eh,em] = (e.endTime||e.startTime).split(':').map(Number);
    const top = (sh*60+sm) * 56/60;
    const height = Math.max(24, ((eh*60+em)-(sh*60+sm)) * 56/60);
    return `<div role="button" tabindex="0" class="day-event${e.cls || ''}" style="top:${top}px;height:${height}px;background:${esc(e.color||'#3498db')}" ${hosOn.attr('click', `event.stopPropagation();openEditEvent(${hosArg(e.id)}, ${hosNum(e.n)})`)} data-i18n-tip="calendar.event_open_hint" data-tip-desc="${openHint}">${esc(e.title)}<br><span style="opacity:.7;font-size:.65rem">${esc(e.startTime)}-${esc(e.endTime||'')}</span></div>`;
  }).join('');

  const allDay = dayViews.filter(e => e.allday);
  const allDayBar = allDay.length ? `<div style="padding:.4rem .8rem;border-bottom:1px solid var(--bg-secondary);display:flex;gap:.4rem;flex-wrap:wrap">
    ${allDay.map(e=>`<span role="button" tabindex="0" class="event-chip${e.cls || ''}" style="background:${esc(e.color||'#3498db')};cursor:pointer" ${hosOn.attr('click', `openEditEvent(${hosArg(e.id)}, ${hosNum(e.n)})`)} data-i18n-tip="calendar.event_open_hint" data-tip-desc="${openHint}">${esc(e.title)}</span>`).join('')}
  </div>` : '';

  const dayHeader = i18n.t('calendar.day_header', {
    weekday: dayName(cursor.getDay()), month: monthName(cursor.getMonth()), day: cursor.getDate(),
  });
  el.innerHTML = `<div class="day-header">${esc(dayHeader)}</div>
    ${allDayBar}
    <div class="day-grid-wrap">
      <div class="day-time-col">${timeLabels}</div>
      <div class="day-events-col" style="position:relative">${hourCells}${eventMarkup}</div>
    </div>`;

  positionNowLine('day');
}

// ─────────────────────────────────────────────
// Now line
// ─────────────────────────────────────────────
function positionNowLine(v) {
  const now = new Date();
  if (v === 'day') {
    const ds = fmtDate(cursor);
    if (ds !== fmtDate(now)) return;
    const col = document.querySelector('.day-events-col');
    if (!col) return;
    const mins = now.getHours() * 60 + now.getMinutes();
    const top = mins * 56 / 60;
    col.insertAdjacentHTML('beforeend', `<div class="now-line" style="top:${top}px"><div class="now-dot"></div></div>`);
  }
  if (v === 'week') {
    const ws = weekStart(cursor);
    const dow = now.getDay();
    const cols = document.querySelectorAll('.week-day-col');
    const col = cols[dow];
    if (!col) return;
    const ds = fmtDate(now);
    if (fmtDate(ws) > fmtDate(now) || fmtDate(new Date(ws.getTime()+6*86400000)) < ds) return;
    const mins = now.getHours() * 60 + now.getMinutes();
    const top = mins * 48 / 60;
    col.insertAdjacentHTML('beforeend', `<div class="now-line" style="top:${top}px"><div class="now-dot"></div></div>`);
  }
}

// ─────────────────────────────────────────────
// Interactions
// ─────────────────────────────────────────────
function dayClick(ds) {
  openAddEvent(ds);
}

function dayHourClick(ds, hour) {
  const pad = n => String(n).padStart(2,'0');
  openAddEvent(ds, `${pad(hour)}:00`, `${pad(hour+1<24?hour+1:23)}:${hour+1<24?'00':'59'}`);
}

// ─────────────────────────────────────────────
// Modal
// ─────────────────────────────────────────────
function buildColorPicker() {
  const swatchHint = hintWords('calendar.color_swatch_hint');
  document.getElementById('color-picker').innerHTML = formFile.colors.filter(CAL.isColor).map(c =>
    `<div role="button" tabindex="0" aria-label="${swatchHint}" class="color-swatch${c===selectedColor?' selected':''}" style="background:${c}" data-color="${c}" ${hosOn.attr('click', `pickColor(${hosArg(c)})`)} data-i18n-tip="calendar.color_swatch_hint" data-tip-desc="${swatchHint}"></div>` // i18n-exempt: a CSS class name, not words
  ).join('');
}

function pickColor(c) {
  selectedColor = c;
  document.querySelectorAll('.color-swatch').forEach(el => el.classList.toggle('selected', el.getAttribute('data-color') === c));
}

/** The reminder choices, from the form file: No reminder, then each choice in minutes; the same
 *  for my own event's form and an organisation's event's Remind me (rung 3f). */
function buildRemindChoices() {
  for (const id of ['ef-remind', 'ef-org-remind']) {
    const sel = document.getElementById(id);
    sel.textContent = '';
    const none = document.createElement('option');
    none.value = '';
    none.textContent = i18n.t('calendar.remind_none');
    sel.appendChild(none);
    for (const m of formFile.remind_minutes) {
      const o = document.createElement('option');
      o.value = String(m);
      o.textContent = remindLabel(m);
      sel.appendChild(o);
    }
  }
}

function toggleTime() {
  const allday = document.getElementById('ef-allday').value === '1';
  document.getElementById('ef-time-row').style.display = allday ? 'none' : 'flex';
}

function toggleRepeatUntil() {
  document.getElementById('ef-recur-until-field').style.display = document.getElementById('ef-recur').value ? '' : 'none';
}

function showFormError(key, vars) {
  const box = document.getElementById('ef-error');
  box.textContent = key ? i18n.t(key, vars) : '';
  box.hidden = !key;
}

/** The form's Calendar choice: Mine, then each organisation where my role holds calendar.edit.
 *  Absent when there is none; fixed to its own calendar while an event is edited. */
function fillCalendarChoice(fixed) {
  const field = document.getElementById('ef-cal-field');
  const sel = document.getElementById('ef-cal');
  const cals = calendars().filter((c) => c.id === CORG.MINE || c.edit || c.id === fixed);
  sel.textContent = '';
  for (const c of cals) {
    const o = document.createElement('option');
    o.value = c.id;
    o.textContent = c.name;
    sel.appendChild(o);
  }
  sel.value = fixed || CORG.MINE;
  sel.disabled = !!editingId;
  field.style.display = cals.length > 1 || fixed ? '' : 'none';
  toggleCalendar();
}

/** The form for the calendar chosen: the form's Remind me is my own event's, kept with it; an
 *  organisation's is picked beside the answers and kept in this browser only (rung 3f). */
function toggleCalendar() {
  const org = document.getElementById('ef-cal').value;
  document.getElementById('ef-remind-field').style.display = org && org !== CORG.MINE ? 'none' : '';
}

/** The event with this id and its calendar: mine, or an organisation's I belong to. */
function findEvent(id) {
  const mine = store && store.get(id);
  if (mine) return { ev: mine, cal: null, edit: true };
  for (const c of orgCals) {
    const ev = c.events.find((e) => e.id === id);
    if (ev) return { ev, cal: c.id, edit: c.edit, name: c.name };
  }
  return null;
}

/** The form's controls, on, or off for an organisation's event I may only read. */
function setReadOnly(off) {
  for (const id of ['ef-title', 'ef-date', 'ef-allday', 'ef-start', 'ef-end', 'ef-place', 'ef-recur', 'ef-recur-until', 'ef-remind', 'ef-notes']) document.getElementById(id).disabled = off;
  document.getElementById('ef-readonly').hidden = !off;
  document.getElementById('ev-save-btn').style.display = off ? 'none' : '';
}

/** Which of Delete (mine), Cancel event and Put it back on (an organisation's) the form offers. */
function showEventButtons(found) {
  const mine = found && !found.cal;
  const org = found && found.cal && found.edit;
  document.getElementById('ev-delete-btn').style.display = mine ? '' : 'none';
  document.getElementById('ev-cancel-btn').style.display = org && !found.ev.cancelled ? '' : 'none';
  document.getElementById('ev-uncancel-btn').style.display = org && found.ev.cancelled ? '' : 'none';
}

function openModal() {
  document.getElementById('ev-backdrop').classList.add('open');
  toggleTime();
  toggleRepeatUntil();
  showFormError(null);
}

function openAddEvent(dateStr, startTime, endTime) {
  if (!store) return; // locked: the page says why (#cal-locked)
  editingId = null;
  editingCal = null;
  document.getElementById('ev-modal-title').textContent = i18n.t('calendar.new_event');
  document.getElementById('ef-title').value = '';
  document.getElementById('ef-date').value = dateStr || fmtDate(cursor);
  document.getElementById('ef-allday').value = startTime ? '0' : '1';
  document.getElementById('ef-start').value = startTime || '09:00';
  document.getElementById('ef-end').value = endTime || '10:00';
  document.getElementById('ef-place').value = '';
  document.getElementById('ef-notes').value = '';
  document.getElementById('ef-recur').value = '';
  document.getElementById('ef-recur-until').value = '';
  document.getElementById('ef-remind').value = formFile.remind_default == null ? '' : String(formFile.remind_default);
  showEventButtons(null);
  setReadOnly(false);
  showAnswers(null);
  fillCalendarChoice(null);
  selectedColor = formFile.default_color;
  buildColorPicker();
  openModal();
  setTimeout(() => document.getElementById('ef-title').focus(), 50);
}

/** Open an event in the form: `n`, which occurrence was clicked (an organisation's event is
 *  answered per occurrence, rung 3e). */
function openEditEvent(id, n) {
  const found = findEvent(id);
  if (!found) return;
  const ev = found.ev;
  editingId = id;
  editingCal = found.cal;
  document.getElementById('ev-modal-title').textContent = i18n.t('calendar.edit_event');
  document.getElementById('ef-title').value = ev.title;
  const timed = ev.at != null;
  document.getElementById('ef-date').value = timed ? fmtDate(new Date(ev.at)) : ev.day;
  document.getElementById('ef-allday').value = timed ? '0' : '1';
  document.getElementById('ef-start').value = timed ? clockOf(ev.at) : '09:00';
  document.getElementById('ef-end').value = timed && ev.until != null ? clockOf(ev.until) : (timed ? '' : '10:00');
  document.getElementById('ef-place').value = ev.place || '';
  document.getElementById('ef-notes').value = ev.details || '';
  document.getElementById('ef-recur').value = ev.repeat || '';
  document.getElementById('ef-recur-until').value = ev.repeat_until || '';
  document.getElementById('ef-remind').value = ev.remind == null ? '' : String(ev.remind);
  showEventButtons(found);
  setReadOnly(!found.edit);
  showAnswers(found, id, n);
  fillCalendarChoice(found.cal);
  selectedColor = (ev.color || formFile.default_color).toLowerCase();
  buildColorPicker();
  openModal();
}

function closeModal() {
  document.getElementById('ev-backdrop').classList.remove('open');
  editingId = null;
  editingCal = null;
  answering = null;
}

// ── Answers (organisations rung 3e, 2026-12-13, docs/design/organisations.md section 8c.2): every
// member answers each occurrence of an organisation's event Going, Maybe or Can't go in its form; the
// form counts the members' answers and, on asking, names them as the directory lets me see them (a
// member who keeps their name to organisers counted, shown as "a member"). The rules are
// /shared/org-answers.js; the organisation engine keeps my answer and sends it to every other member.
// The desktop's twin is the event card (src/gui/pages/calendar.rs draw_answers). ──
let answering = null; // {org, id, n} while an organisation's event is open in the form
let answersOpen = false; // Who answered unfolded
let answerView = null; // what the form shows: {mine, yes, maybe, no, lines}

/** Show the answers to occurrence `n` of the event opened (none for my own events or one called off). */
function showAnswers(found, id, n) {
  answering = found && found.cal && !found.ev.cancelled ? { org: found.cal, id, n: Number.isInteger(n) ? n : 0 } : null;
  answersOpen = false;
  answerView = null;
  document.getElementById('ef-answers').hidden = !answering;
  if (answering) showOrgRemind();
  if (answering) return refreshAnswers();
  return Promise.resolve();
}

// ── An organisation's event's reminder (rung 3f, docs/design/organisations.md section 8c.4): picked
// here, kept in this browser only, sealed with my own events (calendar-mine.js); until one is
// picked, event_form.json's org_remind_default applies. It rings from an open Chat tab
// (web/chat/chat-reminders.js) for an occurrence I answered Going or Maybe to. The desktop's twin is
// the card's Remind me row (src/gui/pages/calendar.rs draw_org_remind). ──

/** Show the reminder in force for the organisation's event open in the form. */
function showOrgRemind() {
  const a = answering;
  const sel = document.getElementById('ef-org-remind');
  if (!a || !store) return;
  const kept = store.orgRemindOf(a.org, a.id);
  const m = kept === undefined ? formFile.org_remind_default : kept;
  sel.value = m === null || m === undefined ? '' : String(m);
}

/** Keep the reminder picked for the organisation's event open in the form. */
function setOrgRemind() {
  const a = answering;
  if (!a || !store) return;
  const v = document.getElementById('ef-org-remind').value;
  if (store.setOrgRemind(a.org, a.id, v === '' ? null : Number(v))) store.save().then(showProblem);
}

/** How a member is named to me: their name, the start of their id, or "a member". */
function shownName(s) {
  if (!s || s.private) return i18n.t('orgs.private_person');
  return s.name || String(s.did || '').replace(/^did:hum:/, '').slice(0, 10);
}

/** Read the answers again and draw them. */
async function refreshAnswers() {
  const E = window.HosOrgEngine;
  const a = answering;
  if (!a || !E) return;
  try {
    const m = await E.me();
    const { ans } = await E.deps();
    const st = await E.stateOf(await E.logs(m.did), a.org);
    const book = await E.answerBook(a.org);
    if (!st || !book || answering !== a) return;
    const mine = ans.of(book, m.did, a.id, a.n);
    const t = ans.tally(st, book, a.id, a.n, m.pub);
    answerView = {
      mine: mine ? mine.say : null, yes: t.yes, maybe: t.maybe, no: t.no,
      lines: t.who.map((w) => i18n.t('calendar.answer_line', { name: shownName(w.shown), answer: i18n.t(SAY_KEYS[w.say]) })),
    };
    drawAnswers();
  } catch (e) {
    console.info('[calendar] the answers did not read:', e && e.message);
  }
}

const SAY_KEYS = { yes: 'calendar.answer_yes', maybe: 'calendar.answer_maybe', no: 'calendar.answer_no' };

/** Draw the answers: mine marked among the three, the counts, and who answered when unfolded. */
function drawAnswers() {
  const v = answerView;
  if (!v) return;
  for (const say of Object.keys(SAY_KEYS)) {
    const b = document.getElementById('ef-ans-' + say);
    b.classList.toggle('primary', v.mine === say);
    b.setAttribute('aria-pressed', v.mine === say ? 'true' : 'false');
  }
  document.getElementById('ef-answer-counts').textContent = v.lines.length ? i18n.t('calendar.answer_counts', { yes: v.yes, maybe: v.maybe, no: v.no }) : i18n.t('calendar.answer_none');
  const btn = document.getElementById('ef-answer-who-btn');
  btn.hidden = !v.lines.length;
  btn.textContent = i18n.t(answersOpen ? 'calendar.answer_who_hide' : 'calendar.answer_who');
  i18n.hint(btn, answersOpen ? 'calendar.answer_who_hide_hint' : 'calendar.answer_who_hint');
  const list = document.getElementById('ef-answer-list');
  list.hidden = !answersOpen || !v.lines.length;
  list.textContent = '';
  if (!list.hidden) {
    for (const line of v.lines) {
      const li = document.createElement('li');
      li.textContent = line;
      list.appendChild(li);
    }
  }
}

/** Unfold or fold Who answered. */
function toggleWhoAnswered() {
  answersOpen = !answersOpen;
  drawAnswers();
}

/** Answer the occurrence open in the form: 'yes' (Going), 'maybe' or 'no' (Can't go). */
async function answerEvent(say) {
  const E = window.HosOrgEngine;
  const a = answering;
  if (!a || !E) return;
  showFormError(null);
  try {
    if (!(await E.answer(a.org, a.id, a.n, say))) showFormError('calendar.answer_failed', { why: i18n.t('calendar.answer_gone') });
  } catch (e) {
    showFormError('calendar.answer_failed', { why: String((e && e.message) || e) });
  }
  await refreshAnswers();
}

function closeBdrop(e) {
  if (e.target === document.getElementById('ev-backdrop')) closeModal();
}

/** The Unix ms of HH:MM on date YYYY-MM-DD on this browser's clock, `addDays` later. */
function momentOf(dateStr, hhmm, addDays) {
  const [y, m, d] = dateStr.split('-').map(Number);
  const [h, mi] = hhmm.split(':').map(Number);
  return new Date(y, m - 1, d + (addDays || 0), h, mi).getTime();
}

async function saveEvent() {
  if (!store) return;
  const cal = editingId ? editingCal : (document.getElementById('ef-cal').value || CORG.MINE);
  const org = cal && cal !== CORG.MINE ? cal : null;
  if (editingId && org && !(findEvent(editingId) || {}).edit) return; // read-only: no Save
  const title = cleanWords(document.getElementById('ef-title').value, false);
  if (!title) { showFormError('calendar.bad_title'); document.getElementById('ef-title').focus(); return; }
  const date = document.getElementById('ef-date').value;
  if (CAL.parseDate(date) === null) { showFormError('calendar.bad_date'); return; }
  const allday = document.getElementById('ef-allday').value === '1';
  const found = editingId ? findEvent(editingId) : null;
  const base = found ? found.ev : null;
  const ev = Object.assign({}, base || { id: CAL.newId() });
  ev.title = title;
  ev.place = cleanWords(document.getElementById('ef-place').value, false);
  ev.details = cleanWords(document.getElementById('ef-notes').value, true);
  ev.repeat = document.getElementById('ef-recur').value || null;
  const until = document.getElementById('ef-recur-until').value;
  ev.repeat_until = ev.repeat && until ? until : null;
  const remind = document.getElementById('ef-remind').value;
  ev.remind = remind === '' ? null : Number(remind);
  ev.color = selectedColor;
  if (allday) {
    // A kept event's several days stay when its first day still comes first.
    ev.last_day = ev.last_day && ev.last_day > date ? ev.last_day : null;
    ev.day = date;
    ev.at = null;
    ev.until = null;
  } else {
    const start = document.getElementById('ef-start').value;
    const end = document.getElementById('ef-end').value;
    if (!/^\d\d:\d\d$/.test(start) || (end && !/^\d\d:\d\d$/.test(end))) { showFormError('calendar.bad_time'); return; }
    ev.day = null;
    ev.last_day = null;
    ev.at = momentOf(date, start);
    // An end at or before the start is the next day's (a night shift).
    ev.until = end ? momentOf(date, end, end <= start ? 1 : 0) : null;
  }
  if (org) {
    // Signed into the organisation (sent to every member), checked as its fold will check it.
    const oe = CORG.orgEventFrom(ev);
    const why = await signOrgEvent(org, oe);
    if (why) return;
    if (!store.shows(org)) { store.setShown(org, true); store.save().then(showProblem); }
    closeModal();
    render();
    return;
  }
  if (!store.saveEvent(ev, Date.now())) { showFormError('calendar.bad_event'); return; }
  if (!store.shows(CORG.MINE)) store.setShown(CORG.MINE, true);
  keepAndSend();
  closeModal();
  render();
}

/** Sign an organisation's event (a new one, a change, or calling it off) through the engine, which
 *  keeps it and sends it to every member (or hands it to the tab that keeps the organisations).
 *  The form says why when it is not one or the fold did not apply it: the words' key, else null. */
async function signOrgEvent(orgId, oe) {
  const E = window.HosOrgEngine;
  try {
    const { org } = await E.deps();
    const field = org.eventProblem(oe);
    if (field) { const key = { title: 'calendar.bad_title', when: 'calendar.org_bad_when', repeat: 'calendar.bad_repeat_until' }[field] || 'calendar.bad_event'; showFormError(key); return key; }
    const r = await E.sign(orgId, { act: 'event', event: oe });
    if (r && r.refused) { showFormError('orgs.not_applied', { why: i18n.t('orgs.refused.' + r.refused) }); return 'orgs.not_applied'; }
  } catch (e) {
    showFormError('orgs.sign_failed', { why: String((e && e.message) || e) });
    return 'orgs.sign_failed';
  }
  await loadOrgs();
  return null;
}

/** Call the organisation's event being shown off for every member (after the hold), or put it
 *  back on: every other field as it is. */
async function setCancelled(off) {
  const found = editingId && findEvent(editingId);
  if (!found || !found.cal || !found.edit) return;
  if (off && !await holdConfirm(i18n.t('calendar.org_cancel_confirm'), { seconds: 3 })) return;
  const oe = Object.assign({}, found.ev, { cancelled: !!off });
  if (await signOrgEvent(found.cal, oe)) return;
  closeModal();
  render();
}

async function deleteEvent() {
  if (!editingId || !store || editingCal) return;
  if (!await holdConfirm(i18n.t('calendar.delete_confirm'), { seconds: 3 })) return;
  store.remove(editingId, Date.now());
  keepAndSend();
  closeModal();
  render();
}

function esc(s) {
  return String(s||'').replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
}

// ─────────────────────────────────────────────
// Keyboard shortcuts
// ─────────────────────────────────────────────
document.addEventListener('keydown', e => {
  if (e.key === 'Escape') closeModal();
  if ((e.ctrlKey||e.metaKey) && e.key === 'Enter') saveEvent();
  if (!document.getElementById('ev-backdrop').classList.contains('open')) {
    if (e.key === 'ArrowLeft') navigate(-1);
    if (e.key === 'ArrowRight') navigate(1);
    if (e.key === 't') goToday();
    if (e.key === 'm') setView('month');
    if (e.key === 'w') setView('week');
    if (e.key === 'd') setView('day');
  }
});

// ─────────────────────────────────────────────
// My events: the identity this browser keeps, and the key they are kept under
// ─────────────────────────────────────────────
async function loadFormFile() {
  try {
    const r = await fetch('/data/calendar/event_form.json');
    if (!r.ok) throw new Error('HTTP ' + r.status);
    const f = await r.json();
    formFile = {
      remind_minutes: (Array.isArray(f.remind_minutes) ? f.remind_minutes : []).filter((m) => Number.isInteger(m) && m >= 0 && m <= CAL.REMIND_MAX),
      remind_default: Number.isInteger(f.remind_default) && f.remind_default <= CAL.REMIND_MAX ? f.remind_default : null,
      colors: (Array.isArray(f.colors) ? f.colors : []).filter(CAL.isColor),
      default_color: CAL.isColor(f.default_color) ? f.default_color : '#3498db',
      // An organisation's event's reminder until one is picked (rung 3f), read strictly as the
      // desktop reads it (calendar-remind.js readDefault).
      org_remind_default: REM ? REM.readDefault(f.org_remind_default) : null,
    };
  } catch (e) {
    console.info('[calendar] the form offers no reminder or colour choices:', e && e.message);
  }
  buildRemindChoices();
  buildColorPicker();
}

async function openMine() {
  try {
    if (!CAL || !MINE || typeof window.getPqIdentity !== 'function' || typeof window.getPqRecoverySeed !== 'function' || !window.indexedDB) throw new Error('not on this page');
    const id = await window.getPqIdentity();
    const seed = id && await window.getPqRecoverySeed();
    if (!id || !seed) throw new Error('no identity this page can open');
    const s = await MINE.openStore(id.dilithiumPublicHex, await MINE.keyFromSeed(seed), window.indexedDB);
    await s.load();
    store = s;
    mineState = 'open';
    await startNotes(id);
  } catch (e) {
    console.info('[calendar] my events are not open here:', e && e.message);
    mineState = 'locked';
    document.getElementById('cal-locked').hidden = false;
    document.getElementById('add-event-btn').disabled = true;
  }
  showProblem();
  openFragment();
  render();
  if (store) startOrgs();
}

/** My events between my own devices (rung 3b): this page's relay session (the organisation engine
 *  is handed it too) and the notes driver on it. Without the DM keys or the session's scripts the
 *  events stay in this browser and the line saying they travel is not shown. */
let session = null;
let notes = null;
async function startNotes(id) {
  let dm = null;
  try { dm = typeof window.getPqDmKeys === 'function' ? await window.getPqDmKeys() : null; } catch (e) {
    console.info('[calendar] my events stay in this browser (no DM keys here):', e && e.message);
  }
  if (!dm || typeof window.createRelaySession !== 'function' || typeof window.pqDmSeal !== 'function' || !window.HosMineTasks) return;
  session = window.createRelaySession({
    getIdentity: async () => id,
    signBytes: (secret, bytes) => window.pqSignMessage(secret, bytes),
    WebSocket: window.WebSocket, location: window.location, storage: window.localStorage,
  });
  notes = MINE.notesOn(store, {
    session,
    ids: { me: id.dilithiumPublicHex, dilithiumSecret: id.dilithiumSecret, kyberPublicB64: dm.kyberPublicB64, kyberSecret: dm.kyberSecret },
    host: window.location.host,
    onChange: () => { showProblem(); render(); },
  });
  session.start();
  document.getElementById('cal-travel').hidden = false;
}

/** A change to my own events was kept: written, then sent to my other devices (once written, so a
 *  closed page loses nothing; what cannot go now goes on the next sign-in). */
function keepAndSend() {
  store.save().then(() => { showProblem(); if (notes) notes.sendKept(); });
}

/** The organisations I belong to, read through the engine: this tab's kept copy where it keeps
 *  them, else what the keeping tab wrote (8c.8). Each with its name, whether my role holds
 *  calendar.edit, and its events (the fold's). The engine says 'changed' often (each mailbox page),
 *  so a read asked for while one runs is one more read after it, not one each. */
let orgsLoading = null;
let orgsAgain = false;
function loadOrgs() {
  if (orgsLoading) { orgsAgain = true; return orgsLoading; }
  orgsLoading = (async () => {
    do { orgsAgain = false; await readOrgs(); } while (orgsAgain);
    orgsLoading = null;
  })();
  return orgsLoading;
}
async function readOrgs() {
  const E = window.HosOrgEngine;
  if (!E || !store) return;
  try {
    const m = await E.me();
    if (!m) return;
    const { org } = await E.deps();
    const logs = await E.logs(m.did);
    const out = [];
    for (const id of Object.keys(logs)) {
      const st = await E.stateOf(logs, id);
      if (!st || !org.memberOf(st, m.pub)) continue;
      out.push({ id, name: st.name, edit: org.can(st, m.pub, org.PERM.CALENDAR), events: [...st.events.values()].map((r) => r.event) });
    }
    orgCals = out;
  } catch (e) {
    console.info('[calendar] the organisations are not open here:', e && e.message);
  }
  render();
}

/** Start the organisation engine (as the Organisations page does): it signs in on this page's relay
 *  session (startNotes; one of its own when there is none) and, in the tab holding its lock, delivers. A tab without the lock reads what the
 *  keeping tab writes (its `stored`) and waits in the background to keep the organisations once
 *  that tab is closed (no page did so by itself before this rung), so their mail does not stop. */
let orgsStarted = false;
async function startOrgs() {
  const E = window.HosOrgEngine;
  if (!E || orgsStarted) return;
  orgsStarted = true;
  E.subscribe((ev) => { if (ev.type === 'changed' || ev.type === 'stored') { loadOrgs(); if (answering) refreshAnswers(); } });
  try {
    await E.start(session ? { session } : undefined);
    await loadOrgs();
    const m = await E.me();
    if (m && !(await E.keepsHere(m.did))) E.moveHere(m.did);
  } catch (e) {
    console.info('[calendar] the organisation engine did not start:', e && e.message);
  }
}

/** /calendar#org=<id>&day=YYYY-MM-DD (an organisation's Coming up card): that day, in the day view,
 *  with that organisation ticked to show. The fragment is then taken off the address, so a reload
 *  does not tick it again. */
function openFragment() {
  const f = CORG && CORG.parseFragment(window.location && window.location.hash);
  if (!f || (!f.org && !f.day)) return;
  if (f.org && store && !store.shows(f.org)) { store.setShown(f.org, true); store.save().then(showProblem); }
  if (f.day) {
    const [y, m, d] = f.day.split('-').map(Number);
    cursor = new Date(y, m - 1, d);
    origSetView('day'); // shown, not kept as the view this page opens on
  }
  try { window.history.replaceState(null, '', window.location.pathname); } catch (_e) { /* no history here */ }
}

// Back to this tab: take in what another tab wrote meanwhile (each save merges too).
document.addEventListener('visibilitychange', () => {
  if (document.visibilityState !== 'visible' || !store) return;
  if (document.getElementById('ev-backdrop').classList.contains('open')) return;
  store.refresh().then(() => { showProblem(); render(); });
});

// ─────────────────────────────────────────────
// Init
// ─────────────────────────────────────────────
const savedView = localStorage.getItem('hos_cal_view') || 'month';
// init month-view flex
document.getElementById('month-view').style.display = 'flex';
setView(savedView);
loadFormFile();
openMine();

// Save view preference
const origSetView = setView;
window.setView = function(v) {
  origSetView(v);
  localStorage.setItem('hos_cal_view', v);
};
