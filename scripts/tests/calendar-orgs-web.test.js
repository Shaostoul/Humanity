// Organisations' events in the one Calendar, on the website (docs/design/organisations.md section
// 8c.10, rung 3d, 2026-12-10).
//
// Run: node --test scripts/tests/calendar-orgs-web.test.js   (in `just rig-tests`)
//
// web/shared/calendar-orgs.js is the website's twin of src/gui/calendar_orgs.rs and
// calendar_month.rs; web/pages/calendar-app.js draws on it, with the organisation engine
// (web/shared/org-engine.js) the Organisations page uses. This proves:
//  1. The calendars: mine first, then each organisation A to Z, each ticked or not.
//  2. The days: every shown calendar's events expanded once over the days a view shows, in each
//     day they touch; a calendar ticked off shows nothing.
//  3. The zone read once a render (frameZone) answers what the browser answers, to the second, and
//     asks it about 57 times a year rather than about four times an occurrence.
//  4. The budget: 1,000 weekly events (6,000 occurrences) in a month's 42 days, the zone asked once a
//     year, worked out in about 0.6 ms on the operator's PC (printed); asserted under 3 ms, because
//     the test runner runs many files at once and a loaded machine is slower throughout.
//  5. Coming up: an organisation's next three, soonest first, a called-off one kept, an ended one not.
//  6. The link from Coming up is in the FRAGMENT (/calendar#org=...&day=...), never a query, and the
//     Calendar opens that day with that organisation shown.
//  7. The Calendar page on the real engine: a member sees the organisation's event, a non-member's
//     organisation is not there; without calendar.edit the event is read-only and the organisation
//     is not a Calendar choice; with it, adding signs an `event` entry sent to every member and my
//     own mailbox, and Cancel event signs it called off; the ticks are kept with my own events.
//  8. Two tabs: a Calendar tab that does not keep the organisations reads what the keeping tab
//     wrote, hands its change over (it sends nothing), and keeps them once that tab is closed.
//  9. Reminders (rung 3f, 2026-12-14): an organisation's event's Remind me shows the file's default
//     and keeps what is picked with my own events; the Chat tab's reading of the store
//     (web/chat/chat-reminders.js orgsOf, through the engine's read-only peek) rings the
//     occurrence only once I answer Maybe, at the reminder picked.
// HOS_WEB_DIR points the page and calendar-orgs.js at another copy of web/ (used to see it red).
//
// Red first, 2026-12-10, each by a deliberate break of a scratch copy (through HOS_WEB_DIR), the
// real file untouched: written at each test.

'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const { WEB, fakeIdb, calendarPage, settle, fill } = require('./calendar-page-harness.js');
const H = require('./org-tabs-harness.js');

const C = require(path.join(WEB, 'shared', 'calendar-event.js'));
const O = require(path.join(WEB, 'shared', 'calendar-orgs.js'));

const day = (s) => C.parseDate(s);
const hexId = (c) => c.repeat(32);
const ORG_A = 'a'.repeat(64);
const ORG_B = 'b'.repeat(64);

/** Seen red with the organisations left in the order given (no sort): "Allotment" came second. */
test('the calendars: mine first, then each organisation A to Z, each ticked or not', () => {
  const cals = O.calendars('Mine', [{ id: ORG_B, name: 'zebra crossing', edit: false, events: [] }, { id: ORG_A, name: 'Allotment', edit: true, events: [] }], (id) => id !== ORG_B);
  assert.deepEqual(cals.map((c) => [c.id, c.name, c.edit, c.shown]), [['mine', 'Mine', true, true], [ORG_A, 'Allotment', true, true], [ORG_B, 'zebra crossing', false, false]]);
});

/** Seen red with buckets() ignoring `shown`: the ticked-off organisation's event was on the 21st. */
test('the days: each shown calendar\'s events in the days they touch, a calendar ticked off shows nothing', () => {
  const mine = [{ id: hexId('1'), title: 'Dentist', day: '2026-06-21' }];
  const orgs = [
    { id: ORG_A, name: 'Allotment', edit: false, events: [{ id: hexId('2'), title: 'Dig day', day: '2026-06-20', last_day: '2026-06-22', cancelled: false }] },
    { id: ORG_B, name: 'Choir', edit: false, events: [{ id: hexId('3'), title: 'Rehearsal', day: '2026-06-21', cancelled: false }] },
  ];
  const cals = O.calendars('Mine', orgs, (id) => id !== ORG_B);
  const from = day('2026-06-19');
  const days = O.buckets(cals, mine, from, from + 4);
  const titles = days.map((d) => d.map((x) => x.e.title));
  assert.deepEqual(titles, [[], ['Dig day'], ['Dentist', 'Dig day'], ['Dig day'], []], 'a several-day event in each of its days; mine first');
  assert.equal(days[2][1].cal, 1, 'each says which calendar it is in');
  const all = O.buckets(O.calendars('Mine', orgs, () => true), mine, from, from + 4);
  assert.deepEqual(all[2].map((x) => x.e.title), ['Dentist', 'Dig day', 'Rehearsal'], 'ticked on, it shows');
  assert.deepEqual(O.buckets(O.calendars('Mine', orgs, (id) => id !== 'mine'), mine, from, from + 4)[2].map((x) => x.e.title), ['Dig day', 'Rehearsal'], 'mine ticked off, the rest shown');
});

/** A zone with a summer hour that starts at an odd second (as a real one could) and ends on the
 *  hour, counting how often it is asked. */
function zoneWithSummer() {
  const starts = Date.UTC(2026, 2, 29, 1, 0, 7);
  const ends = Date.UTC(2026, 9, 25, 1, 0, 0);
  const z = { calls: 0 };
  z.raw = (ms) => { z.calls++; return ms >= starts && ms < ends ? 7200 : 3600; };
  z.starts = starts;
  z.ends = ends;
  return z;
}

/** Seen red with the halving stopped at the minute (hi - lo > 60): 7 seconds after the change were
 *  read at the old offset. */
test('the zone read once a render answers what the browser answers, to the second, about 57 times a year', () => {
  const z = zoneWithSummer();
  const zone = O.frameZone(z.raw);
  const probes = [z.starts - 1000, z.starts - 1, z.starts, z.starts + 1, z.ends - 1, z.ends, Date.UTC(2026, 0, 1), Date.UTC(2026, 11, 31, 23, 59, 59, 999), Date.UTC(2027, 5, 1)];
  for (let i = 0; i < 2000; i++) probes.push(Date.UTC(2026, 0, 1) + Math.floor(i * 15778.463 * 1000));
  const before = z.calls;
  for (const ms of probes) {
    const want = (ms >= z.starts && ms < z.ends) ? 7200 : 3600;
    assert.equal(zone(ms), want, 'at ' + new Date(ms).toISOString());
  }
  assert.ok(z.calls - before <= 2 * 60, 'two years read, each at most 60 asks: ' + (z.calls - before));
});

/** 1,000 timed weekly events, every one in each week of a month's grid. */
function thousandWeekly() {
  const evs = [];
  for (let i = 0; i < 1000; i++) {
    const at = new Date(2026, 4, 31 + (i % 7), 9 + (i % 8), 0).getTime();
    evs.push({ id: i.toString(16).padStart(32, '0'), title: 'Event ' + i, at, until: at + 3600000, repeat: 'weekly', color: '#3498db', cancelled: false });
  }
  return evs;
}

/** Seen red with buckets() given the browser's own offset (C.localOffsetSecs) rather than a
 *  frameZone: "the zone asked once a year, not per occurrence: 17000". */
test('the budget: 1,000 weekly events in a month\'s 42 days, the zone asked once a year, worked out in well under 3 ms', () => {
  const evs = thousandWeekly();
  const cals = O.calendars('Mine', [{ id: ORG_A, name: 'Allotment', edit: true, events: evs.slice(500) }], () => true);
  const first = day('2026-05-31');
  // The browser's offset, counted, as buckets() asks it when the page gives it no zone (each render).
  const own = C.localOffsetSecs;
  let calls = 0;
  C.localOffsetSecs = (ms) => { calls++; return own(ms); };
  let days;
  try { days = O.buckets(cals, evs.slice(0, 500), first, first + 41); } finally { C.localOffsetSecs = own; }
  assert.equal(days.reduce((n, d) => n + d.length, 0), 6000, 'six weeks of 1,000 weekly events');
  assert.ok(calls <= 60, 'the zone asked once a year, not per occurrence: ' + calls);
  let best = Infinity;
  for (let r = 0; r < 50; r++) {
    const t0 = process.hrtime.bigint();
    O.buckets(cals, evs.slice(0, 500), first, first + 41);
    best = Math.min(best, Number(process.hrtime.bigint() - t0) / 1e6);
  }
  console.log(`1,000 weekly events over 42 days (Node): best of 50 ${best.toFixed(3)} ms`);
  // Each day expanding every event again (42 expansions) would take about 25 ms.
  assert.ok(best < 3, 'well inside a render: ' + best.toFixed(3) + ' ms');
});

/** Seen red with comingUp() keeping events that had ended (no notEnded check): yesterday's came first. */
test('Coming up: the next three, soonest first, a called-off one kept, an ended one not', () => {
  const now = new Date(2026, 5, 21, 12, 0).getTime();
  const at = (d, h) => new Date(2026, 5, d, h, 0).getTime();
  const evs = [
    { id: hexId('1'), title: 'Yesterday', day: '2026-06-20', cancelled: false },
    { id: hexId('2'), title: 'This morning', at: at(21, 9), until: at(21, 10), cancelled: false },
    { id: hexId('3'), title: 'Going on now', at: at(21, 11), until: at(21, 13), cancelled: false },
    { id: hexId('4'), title: 'Called off', day: '2026-06-23', cancelled: true },
    { id: hexId('5'), title: 'Weekly', at: at(1, 18), until: at(1, 19), repeat: 'weekly', cancelled: false },
    { id: hexId('6'), title: 'Next year', day: '2027-03-01', cancelled: false },
  ];
  const next = O.comingUp(evs, now, 3);
  assert.deepEqual(next.map((x) => x.e.title), ['Going on now', 'Weekly', 'Called off']);
  assert.equal(C.dateString(next[1].o.first_day), '2026-06-22', 'a repeat\'s next time, not its first');
  assert.equal(O.comingUp(evs, now, 10).length, 4, 'next year\'s is found too');
});

/** Seen red with link() writing a query (/calendar?org=...): "never a query". */
test('the link from Coming up is in the fragment, never a query, and reads back', () => {
  const url = O.link(ORG_A, '2026-06-21');
  assert.equal(url, '/calendar#org=' + ORG_A + '&day=2026-06-21');
  assert.ok(!url.includes('?'), 'never a query: a fragment is not sent to the server');
  assert.deepEqual(O.parseFragment(url.slice(url.indexOf('#'))), { org: ORG_A, day: '2026-06-21' });
  assert.deepEqual(O.parseFragment('#org=nothex&day=2026-02-30'), { org: null, day: null }, 'nothing that is not one');
  const app = fs.readFileSync(path.join(WEB, 'pages', 'orgs-app.js'), 'utf8');
  assert.match(app, /a\.href = CORG\.link\(orgId, CAL\.dateString\(o\.first_day\)\)/, 'the Organisations page links through it');
  assert.ok(!/calendar\?org=/.test(app), 'and writes no query of its own');
  const html = fs.readFileSync(path.join(WEB, 'pages', 'orgs.html'), 'utf8');
  for (const s of ['/shared/calendar-event.js?v=', '/shared/calendar-orgs.js?v=']) assert.ok(html.indexOf(s) > 0 && html.indexOf(s) < html.indexOf('/pages/orgs-app.js?v='), 'orgs.html loads ' + s + ' before its page');
});

// ── The Calendar page on the real organisation engine ──────────────────────────────────────

/** A person's tab of the engine (the page finds it as window.HosOrgEngine): its window, session. */
function engineTab(x, tabs, name, me, members) {
  const win = {
    indexedDB: tabs.idb.forTab(name),
    navigator: tabs.nav,
    location: { host: 'chat.example', protocol: 'https:' },
    BroadcastChannel: tabs.chans.classFor(name),
    addEventListener: (type, fn) => { (win.fired[type] = win.fired[type] || []).push(fn); },
    fired: {},
    getPqIdentity: async () => ({ dilithiumPublicHex: me.hex, dilithiumSecret: me.secret }),
    pqSignMessage: async (sk, bytes) => x.noble.ml_dsa65.sign(bytes, sk),
    getPqOrgsKey: async () => tabs.key,
    getPqDmKeys: async () => ({ kyberPublicB64: 'my-kyber-key', kyberSecret: null }),
    // Sealing stood in for by base64 (the notes are counted; dm-padding-web seals for real).
    pqDmSeal: async (pub, plaintext) => ({ ek_ct_b64: pub, nonce_b64: 'n', ct_b64: Buffer.from(plaintext).toString('base64') }),
    HosKeyCard: { sealingKey: (_pins, to) => (members.includes(to) ? 'kyber-of-' + to.slice(0, 8) : null) },
  };
  const session = H.relaySession();
  const engine = H.loadEngine(win, undefined, tabs.nav, win.location);
  return { name, win, session, engine, close: async () => {
    (win.fired.pagehide || []).forEach((fn) => fn());
    await H.settle();
    session.close();
    tabs.chans.closeTab(name);
    tabs.locks.release('orgs:' + (await engine.me()).did);
  } };
}

/** One browser: the shared store, lock and channels, and the key its organisations are sealed under. */
async function browser(t) {
  const saved = globalThis.IDBKeyRange;
  globalThis.IDBKeyRange = H.KR; // /shared/org-store.js getRange's default
  t.after(() => { globalThis.IDBKeyRange = saved; });
  const locks = H.sharedLocks();
  return { idb: H.sharedIdb(), locks, nav: { locks }, chans: H.sharedChannels(), key: await crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']) };
}

/** Three organisations as I would hold them: my own (I found it, so I hold calendar.edit, Bo is a
 *  member), Bo's (I am a member, no calendar.edit) and Bo's book club (I am not in it). */
async function threeOrgs(x, me, bo) {
  const T0 = Date.now() - 3_600_000;
  const own = await H.orgLog(x, me, 'Allotment', T0);
  const inv = await own.signAs(me, { act: 'invite', who: bo.pub, role: x.org.MEMBER, until: Date.now() + 86_400_000 }, T0 + 1000);
  await own.signAs(bo, { act: 'accept', invite: inv }, T0 + 2000);
  const bos = await H.orgLog(x, bo, 'Bo\'s choir', T0);
  const inv2 = await bos.signAs(bo, { act: 'invite', who: me.pub, role: x.org.MEMBER, until: Date.now() + 86_400_000 }, T0 + 1000);
  await bos.signAs(me, { act: 'accept', invite: inv2 }, T0 + 2000);
  await bos.signAs(bo, { act: 'event', event: { id: hexId('c'), title: 'Rehearsal', day: '2026-06-21', cancelled: false } }, T0 + 3000);
  const club = await H.orgLog(x, bo, 'Book club', T0);
  await club.signAs(bo, { act: 'event', event: { id: hexId('d'), title: 'Club night', day: '2026-06-21', cancelled: false } }, T0 + 1000);
  return { own, bos, club };
}

/** Wait for the page to have read the organisations (it reads them after its own events open). */
async function orgsRead(page, n) {
  assert.ok(await H.until(() => page.run('orgCals.length') >= n), 'the page read the organisations');
}

const views = (page, d) => JSON.parse(page.run(`JSON.stringify(eventsOn(${JSON.stringify(d)}).filter((v) => !v._quest).map((v) => ({ id: v.id, title: v.title, cal: v.calName, org: v.org, cancelled: v.cancelled })))`));

/** Seen red: with loadOrgs() not filtering on memberOf, "Club night" (a club I am not in) showed;
 * with fillCalendarChoice() offering every organisation, Bo's choir was a choice; with saveEvent()
 * keeping an organisation's event in my own store, no note went out. */
test('the Calendar page on the engine: members see an organisation\'s event, only organisers change it, adding signs and sends it to every member', async (t) => {
  const x = await H.deps();
  const [me, bo] = [H.who(x, 1), H.who(x, 2)];
  const { own, bos, club } = await threeOrgs(x, me, bo);
  const tabs = await browser(t);
  const A = engineTab(x, tabs, 'A', me, [bo.hex]);
  await A.engine.start({ session: A.session, importer: H.importer });
  for (const o of [own, bos, club]) await A.engine.open(o.orgId, o.subs);
  const calIdb = fakeIdb();
  const page = await calendarPage(calIdb, { me: me.hex, engine: A.engine });
  await orgsRead(page, 2);

  // A member sees the organisation's event, named by its calendar; a non-member's is not there.
  assert.deepEqual(views(page, '2026-06-21'), [{ id: hexId('c'), title: 'Rehearsal', cal: 'Bo\'s choir', org: bos.orgId, cancelled: false }], 'Bo\'s choir\'s rehearsal, not the book club\'s night');
  assert.deepEqual(JSON.parse(page.run('JSON.stringify(calendars().map((c) => [c.name, c.edit]))')), [['calendar.mine', true], ['Allotment', true], ['Bo\'s choir', false]]);

  // Without calendar.edit: read-only, no Save, no Cancel event.
  page.run(`openEditEvent(${JSON.stringify(hexId('c'))})`);
  assert.equal(page.el('ef-readonly').hidden, false, 'the read-only line shows');
  assert.equal(page.el('ev-save-btn').style.display, 'none', 'no Save');
  assert.equal(page.el('ev-cancel-btn').style.display, 'none', 'no Cancel event');
  assert.equal(page.el('ev-delete-btn').style.display, 'none', 'no Delete (only my own events are deleted)');
  assert.equal(page.el('ef-title').disabled, true);
  await page.run('saveEvent()');
  page.run('closeModal()');

  // Adding: the Calendar choice is Mine and Allotment (calendar.edit), never Bo's choir.
  page.run("openAddEvent('2026-06-21')");
  assert.equal(page.el('ef-readonly').hidden, true);
  assert.deepEqual(page.el('ef-cal').children.map((o) => o.value), ['mine', own.orgId], 'Mine, then only where I hold calendar.edit');
  assert.notEqual(page.el('ef-cal-field').style.display, 'none', 'the choice shows');
  fill(page, { 'ef-cal': own.orgId, 'ef-title': 'Dig day', 'ef-allday': '1' });
  page.run('toggleCalendar()');
  assert.equal(page.el('ef-remind-field').style.display, 'none', 'no Remind me for an organisation\'s event (rung 3f)');
  await page.run('saveEvent()');
  assert.equal(page.el('ef-error').hidden !== false, true, 'no error: ' + page.el('ef-error').textContent);
  const [dig] = views(page, '2026-06-21').filter((v) => v.title === 'Dig day');
  assert.ok(dig, 'the new event shows in the Calendar');
  assert.equal(dig.cal, 'Allotment');
  assert.equal(page.run('store.events().length'), 0, 'kept in the organisation, not in my own events');
  const st = await A.engine.stateOf(await A.engine.logs((await A.engine.me()).did), own.orgId);
  const rec = st.events.get(dig.id);
  assert.deepEqual(rec.event, { id: dig.id, title: 'Dig day', day: '2026-06-21', color: rec.event.color, cancelled: false }, 'signed as the organisation\'s event: no remind, no updated_at');
  assert.ok(await H.until(() => H.notesOf(x, A.session, rec.entry).length >= 2));
  await H.settle();
  assert.deepEqual(H.notesOf(x, A.session, rec.entry).sort(), [bo.hex, me.hex].sort(), 'sent to every member and my own mailbox, once each');

  // Cancel event: after the hold, signed called off, shown struck through.
  page.run(`openEditEvent(${JSON.stringify(dig.id)})`);
  assert.equal(page.el('ev-cancel-btn').style.display, '', 'Cancel event, for an organiser');
  await page.run('setCancelled(true)');
  const after = views(page, '2026-06-21').find((v) => v.id === dig.id);
  assert.equal(after.cancelled, true, 'called off, still shown');
  page.run(`openEditEvent(${JSON.stringify(dig.id)})`);
  assert.equal(page.el('ev-uncancel-btn').style.display, '', 'and Put it back on offered');
});

/** Seen red with setShown() not saving ("still ticked off after the page opens again"), with the
 * box listening for the wrong event ("ticked off: not shown"), and with openFragment() not ticking
 * the organisation on (its event stayed hidden on the day opened). */
test('the ticks are kept with my own events, and the Coming up link opens its day with the organisation shown', async (t) => {
  const x = await H.deps();
  const [me, bo] = [H.who(x, 1), H.who(x, 2)];
  const { bos } = await threeOrgs(x, me, bo);
  const tabs = await browser(t);
  const A = engineTab(x, tabs, 'A', me, [bo.hex]);
  await A.engine.start({ session: A.session, importer: H.importer });
  await A.engine.open(bos.orgId, bos.subs);
  const calIdb = fakeIdb();
  const page = await calendarPage(calIdb, { me: me.hex, engine: A.engine });
  await orgsRead(page, 1);
  page.run('renderTicks()');
  assert.equal(page.el('cal-ticks').hidden, false, 'the ticks show once there is more than my own calendar');
  // Ticked off the way a person does it: the choir's box unticked, its change fired.
  const rows = page.el('cal-ticks').children.filter((r) => r.className === 'cal-tick');
  assert.deepEqual(rows.map((r) => r.children[1]), [' ' + page.run("i18n.t('calendar.mine')"), ' Bo\'s choir'], 'mine, then each organisation I am in, its name as text');
  const choir = rows[1].children[0];
  assert.equal(choir.checked, true, 'shown until ticked off');
  choir.checked = false;
  choir.dispatch('change');
  assert.deepEqual(views(page, '2026-06-21'), [], 'ticked off: not shown');
  await settle();
  const again = await calendarPage(calIdb, { me: me.hex, engine: A.engine });
  await orgsRead(again, 1);
  assert.equal(again.run(`store.shows(${JSON.stringify(bos.orgId)})`), false, 'still ticked off after the page opens again');
  assert.deepEqual(views(again, '2026-06-21'), []);

  // The link Coming up writes, followed: that day, in the day view, the organisation shown.
  const url = O.link(bos.orgId, '2026-06-21');
  const linked = await calendarPage(calIdb, { me: me.hex, engine: A.engine, hash: url.slice(url.indexOf('#')) });
  await orgsRead(linked, 1);
  assert.equal(linked.run('fmtDate(cursor)'), '2026-06-21', 'that day');
  assert.equal(linked.run('view'), 'day', 'in the day view');
  assert.equal(linked.run(`store.shows(${JSON.stringify(bos.orgId)})`), true, 'the organisation ticked on');
  assert.deepEqual(views(linked, '2026-06-21').map((v) => v.title), ['Rehearsal']);
  assert.deepEqual(linked.replaced, ['/calendar'], 'the fragment taken off the address');
});

/** Seen red with startOrgs() not calling moveHere (the Calendar tab never kept the organisations
 * after the Organisations tab closed: no mailbox read), and with saveEvent() refusing to sign in a
 * tab without the lock (nothing was handed over). */
test('two tabs: the Calendar tab without the lock reads, hands its change over, and keeps them once the other closes', async (t) => {
  const x = await H.deps();
  const [me, bo] = [H.who(x, 1), H.who(x, 2)];
  const { own } = await threeOrgs(x, me, bo);
  const tabs = await browser(t);
  // Tab A is the Organisations page: it holds the lock and keeps them.
  const A = engineTab(x, tabs, 'A', me, [bo.hex]);
  await A.engine.start({ session: A.session, importer: H.importer });
  await A.engine.open(own.orgId, own.subs);
  // Tab B is the Calendar.
  const B = engineTab(x, tabs, 'B', me, [bo.hex]);
  await B.engine.start({ session: B.session, importer: H.importer });
  assert.equal(B.engine.writer.held, false, 'the Calendar tab does not hold the lock');
  const page = await calendarPage(fakeIdb(), { me: me.hex, engine: B.engine });
  await orgsRead(page, 1);
  assert.ok(await H.until(() => tabs.locks.waiting() === 1), 'it waits for the lock in the background');
  page.run("openAddEvent('2026-06-21')");
  assert.deepEqual(page.el('ef-cal').children.map((o) => o.value), ['mine', own.orgId], 'read from what the keeping tab wrote');
  fill(page, { 'ef-cal': own.orgId, 'ef-title': 'Seed swap', 'ef-allday': '1' });
  await page.run('saveEvent()');
  const [swap] = views(page, '2026-06-21');
  assert.equal(swap && swap.title, 'Seed swap', 'shown at once, from its own entry record');
  // The keeping tab takes the handoff in, applies it and sends it.
  const did = (await A.engine.me()).did;
  let entry = null;
  for (let i = 0; i < 200 && !entry; i++) {
    const r = (await A.engine.stateOf(await A.engine.logs(did), own.orgId)).events.get(swap.id);
    entry = r ? r.entry : null;
    if (!entry) await H.settle(20);
  }
  assert.ok(entry, 'the keeping tab took it in');
  assert.ok(await H.until(() => H.notesOf(x, A.session, entry).length >= 2), 'the keeping tab sends it');
  assert.deepEqual(H.notesOf(x, A.session, entry).sort(), [bo.hex, me.hex].sort());
  assert.deepEqual(B.session.sent, [], 'the Calendar tab sent nothing');

  // The Organisations tab closes: the Calendar keeps the organisations and reads the mailbox.
  await A.close();
  assert.ok(await H.until(() => B.engine.writer.held === true), 'the Calendar tab keeps them now');
  assert.ok(await H.until(() => B.session.sent.some((fr) => fr.type === 'dm_fetch')), 'and reads the mailbox');
  await H.settle(300);
  assert.deepEqual(H.notesOf(x, B.session, entry), [], 'nothing sent twice');
});

/** The answers each sent note carried: [{to, rsvp: [{event, n, say}]}], the notes with none left out. */
function answersSent(x, session) {
  return session.sent.filter((fr) => fr.type === 'dm_put').map((fr) => {
    const inner = JSON.parse(Buffer.from(JSON.parse(fr.content).ct_b64, 'base64').toString('utf8'));
    const note = JSON.parse(inner.text.slice(inner.text.indexOf('{')));
    return { to: fr.to, rsvp: (note.rsvp || []).map((r) => ({ event: r.event, n: r.n, say: r.say })) };
  }).filter((s) => s.rsvp.length);
}

/** ANSWERS ON THE WEBSITE'S CALENDAR (rung 3e, docs/design/organisations.md section 8c.2): an
 * organisation's event opened in the form offers Going, Maybe and Can't go for the occurrence
 * clicked; answering keeps it, marks it, counts it, sends it to every other member and my own
 * mailbox, and Who answered names me; my own event offers none.
 * Seen red 2026-12-13 with answerEvent() not calling the engine: "my answer is marked"; and with
 * showAnswers() not taking the occurrence clicked (always the first): "kept as my answer to the
 * third rehearsal".
 */
test('the Calendar page on the engine: Going, Maybe or Can\'t go on an organisation\'s event, counted and sent to every member', async (t) => {
  const x = await H.deps();
  const [me, bo] = [H.who(x, 1), H.who(x, 2)];
  const T0 = Date.now() - 3_600_000;
  const bos = await H.orgLog(x, bo, 'Bo\'s choir', T0);
  const inv = await bos.signAs(bo, { act: 'invite', who: me.pub, role: x.org.MEMBER, until: Date.now() + 86_400_000 }, T0 + 1000);
  await bos.signAs(me, { act: 'accept', invite: inv }, T0 + 2000);
  await bos.signAs(bo, { act: 'event', event: { id: hexId('c'), title: 'Rehearsal', day: '2026-06-07', repeat: 'weekly', cancelled: false } }, T0 + 3000);
  const tabs = await browser(t);
  const A = engineTab(x, tabs, 'A', me, [bo.hex]);
  await A.engine.start({ session: A.session, importer: H.importer });
  await A.engine.open(bos.orgId, bos.subs);
  const page = await calendarPage(fakeIdb(), { me: me.hex, engine: A.engine });
  await orgsRead(page, 1);
  // The rehearsal on the 21st is its third (n 2), as the page's day lists it.
  const [onThe21st] = JSON.parse(page.run('JSON.stringify(eventsOn("2026-06-21").filter((v) => !v._quest).map((v) => [v.id, v.n]))'));
  assert.deepEqual(onThe21st, [hexId('c'), 2], 'the third rehearsal');
  page.run(`openEditEvent(${JSON.stringify(hexId('c'))}, 2)`);
  assert.equal(page.el('ef-answers').hidden, false, 'a member is offered Going, Maybe and Can\'t go');
  assert.ok(await H.until(() => page.el('ef-answer-counts').textContent === 'calendar.answer_none'), 'no answers yet');
  assert.equal(page.el('ef-answer-who-btn').hidden, true, 'nobody to list');
  await page.run("answerEvent('maybe')");
  assert.equal(page.el('ef-error').hidden !== false, true, 'no error: ' + page.el('ef-error').textContent);
  assert.equal(page.el('ef-ans-maybe').classList.contains('primary'), true, 'my answer is marked');
  assert.equal(page.el('ef-ans-yes').classList.contains('primary'), false);
  assert.equal(page.el('ef-answer-counts').textContent, 'calendar.answer_counts', 'counted');
  page.run('toggleWhoAnswered()');
  assert.deepEqual(page.el('ef-answer-list').children.map((li) => li.textContent), ['calendar.answer_line'], 'Who answered lists one line');
  const { ans } = await A.engine.deps();
  const book = await A.engine.answerBook(bos.orgId);
  assert.equal((ans.of(book, (await A.engine.me()).did, hexId('c'), 2) || {}).say, 'maybe', 'kept as my answer to the third rehearsal');
  assert.ok(await H.until(() => answersSent(x, A.session).length >= 2));
  await H.settle();
  const sent = answersSent(x, A.session);
  assert.deepEqual(sent.map((s) => s.to).sort(), [bo.hex, me.hex].sort(), 'sent to Bo and my own mailbox, once each');
  for (const s of sent) assert.deepEqual(s.rsvp, [{ event: hexId('c'), n: 2, say: 'maybe' }]);
  page.run('closeModal()');
  // My own event offers no answers.
  page.run("openAddEvent('2026-06-21')");
  assert.equal(page.el('ef-answers').hidden, true, 'a new event of my own offers none');
});

/** REMINDERS FOR AN ORGANISATION'S EVENT (rung 3f, docs/design/organisations.md section 8c.4), on the
 * real engine: the form's Remind me shows event_form.json's org_remind_default until one is picked
 * and keeps what is picked with my own events; chat-reminders.js's orgsOf reads the store through
 * the engine's peek (never its lock) and the occurrence is due only once I answer Maybe.
 * Seen red 2026-12-14 with peek() answering no answers (books {}): "due once I answer Maybe",
 * actual [], expected [ 'cal:<org>/2026-06-21/<event>/2' ]; and with setOrgRemind() not keeping
 * the pick: "the pick is kept with my own events", actual undefined, expected 10.
 */
test('reminders: an organisation event\'s Remind me is kept here, and the Chat tab rings it only after Maybe', async (t) => {
  const CR = require(path.join(WEB, 'chat', 'chat-reminders.js'));
  const x = await H.deps();
  const [me, bo] = [H.who(x, 1), H.who(x, 2)];
  const T0 = Date.now() - 3_600_000;
  const bos = await H.orgLog(x, bo, 'Bo\'s choir', T0);
  const inv = await bos.signAs(bo, { act: 'invite', who: me.pub, role: x.org.MEMBER, until: Date.now() + 86_400_000 }, T0 + 1000);
  await bos.signAs(me, { act: 'accept', invite: inv }, T0 + 2000);
  await bos.signAs(bo, { act: 'event', event: { id: hexId('c'), title: 'Rehearsal', day: '2026-06-07', repeat: 'weekly', cancelled: false } }, T0 + 3000);
  const tabs = await browser(t);
  const A = engineTab(x, tabs, 'A', me, [bo.hex]);
  await A.engine.start({ session: A.session, importer: H.importer });
  await A.engine.open(bos.orgId, bos.subs);
  const page = await calendarPage(fakeIdb(), { me: me.hex, engine: A.engine });
  await orgsRead(page, 1);
  // The third rehearsal (n 2) starts at midnight on 21 June, in UTC here.
  const utc = () => 0;
  const start = Date.UTC(2026, 5, 21);
  const due = async (now) => CR.dueNow(page.run('store'), await CR.orgsOf(A.engine, now), now, utc, 60, (k) => k).map((d) => d.c.conversation);
  const want = ['cal:' + bos.orgId + '/2026-06-21/' + hexId('c') + '/2'];
  page.run(`openEditEvent(${JSON.stringify(hexId('c'))}, 2)`);
  assert.equal(page.el('ef-org-remind').value, '60', 'the file\'s default, an hour, until one is picked');
  assert.deepEqual(await due(start - 60 * 60000), [], 'not before I answer');
  await page.run("answerEvent('maybe')");
  assert.ok(await H.until(async () => (await A.engine.peek()) !== null));
  assert.deepEqual(await due(start - 60 * 60000), want, 'due once I answer Maybe');
  page.el('ef-org-remind').value = '10';
  page.run('setOrgRemind()');
  assert.equal(page.run(`store.orgRemindOf(${JSON.stringify(bos.orgId)}, ${JSON.stringify(hexId('c'))})`), 10, 'the pick is kept with my own events');
  assert.deepEqual(await due(start - 60 * 60000), [], 'no longer an hour before');
  assert.deepEqual(await due(start - 10 * 60000), want, 'ten minutes before');
});
