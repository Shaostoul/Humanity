// v11-rules: the delivery critic's v10-delivery-traces.mjs run on the rules critic's v11 copy of the door model.
// Delivery critic, 2026-12-08, v10 check: the v9 traces re-run on v10 (C_once = what the delivery critic proposed; v10 = as written; v10fix = proposed line), and N1/N2 (+ N3, N4, N5) as traces.
import { run, daily, held, once, any, all } from './v11-rules-door.mjs';
const J0 = { id: 'J0', d: 0, kind: 'join' };
const pols = process.argv[2] ? process.argv[2].split(',') : ['v9', 'C_once', 'v10', 'v10fix'];
const show = (title, mk) => { console.log(title); for (const p of pols) { const r = run(mk(), p);
  console.log(`  ${p.padEnd(10)} removed M accepted: ${r.open.padEnd(20)} current M refused: ${r.shut.padEnd(20)} writes ${r.writes} deletes ${r.deletes} wrongDel ${(() => { const w = r.wrongDeletes.split(" "); return w[0] === "-" ? "-" : w.slice(0, 2).join(" ") + (w.length > 2 ? " +" + (w.length - 2) + " more" : ""); })()} | removed-M notes read by unaware device ${r.unawareProcessed}, dropped ${r.dropped}`); } };
const sendsAlways = (d) => true;
// W1: phone stores the removal day 100; laptop last open day 94 opens day 185 only, renewal due. (a) catch-up can bring L; (b) it cannot.
for (const can of [true, false]) show(`W1${can ? 'a' : 'b'}: laptop behind on the removal opens day 185 (catch-up ${can ? 'brings' : 'cannot bring'} L)`, () => ({
  events: [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }], mSends: sendsAlways,
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 94), once(185)), gets: (e) => can || e.id !== 'L' } } }));
// W2: laptop stores L day 100, V (voids L) day 110; the phone (closed 95-130) opens day 131, gets L, not V, goes dark.
for (const [lab, lap] of [['laptop reconnects daily', daily(1, 400)], ['laptop holds ONE connection days 1-400 (desktop)', held(1, 400)]]) show(`W2: late learner; ${lab}`, () => ({
  events: [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }, { id: 'V', d: 110, kind: 'void', voids: ['L'] }],
  devices: { laptop: { session: lap, gets: all }, phone: { session: any(daily(1, 94), once(131)), gets: (e) => e.id !== 'V', mailboxGets: (e) => e.id !== 'V' } } }));
// F1: M joins day 50 (phone closed 45-59), laptop (open 46-51) gives the pass, M removed day 55, laptop closed until 250.
show('F1: pass given by the other device', () => ({ passUntil0: 0, mSends: sendsAlways,
  events: [{ id: 'J', d: 50, kind: 'join' }, { id: 'L', d: 55, kind: 'loss', past: ['J'] }],
  devices: { phone: { session: any(daily(1, 44), daily(60, 400)), gets: all }, laptop: { session: any(daily(46, 51), daily(250, 400)), gets: all } } }));
// S3: M removed day 50; switch off day 60, back on day 70, one device.
show('S3 restore: one device turns the switch back on', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 50, kind: 'loss', past: ['J0'] }], actions: [{ d: 60, act: 'off', by: 'phone' }, { d: 70, act: 'on', by: 'phone' }],
  devices: { phone: { session: daily(1, 400), gets: all } } }));
// R2: L1 day 100, V1 voids it day 110, L2 day 150; laptop last open 140, opens day 200 only.
show('R2: second removal after the undo; laptop behind on L2', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L1', d: 100, kind: 'loss', past: ['J0'] }, { id: 'V1', d: 110, kind: 'void', voids: ['L1'] }, { id: 'L2', d: 150, kind: 'loss', past: ['V1'] }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 140), once(200)), gets: all } } }));
// N1: phone stores L day 50 (row); phone switches the org off day 60; laptop (closed 50-69) opens day 70, turns it back on, closes.
for (const dark of [true, false]) show(`N1: laptop that has not heard of L turns the switch back on day 70 ${dark ? 'and closes at once' : 'and stays to catch up'}`, () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 50, kind: 'loss', past: ['J0'] }], actions: [{ d: 60, act: 'off', by: 'phone' }, { d: 70, act: 'on', by: 'laptop' }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 49), once(70, dark ? { dark: 'afterReconcile' } : {})), gets: all } } }));
// N2: L1 day 100 (row tagged L1), L2 day 105 concurrent, V1 day 110 voids L1 only. Laptop has L1 (open to 101), away until 115:
// (a) the mailbox brings V1 (day 110, under 7 days) but not L2 (day 105, expired) -> it deletes on connecting, then closes;
// (b) same but stays and catches up; (c) away until 125, catch-up streams V1 before L2 and the app closes mid-stream.
const n2ev = () => [J0, { id: 'L1', d: 100, kind: 'loss', past: ['J0'] }, { id: 'L2', d: 105, kind: 'loss', past: ['J0'] }, { id: 'V1', d: 110, kind: 'void', voids: ['L1'] }];
show('N2a: laptop (L1) returns day 115, mailbox brings V1 not L2, closes after Reconciling', () => ({ mSends: sendsAlways, events: n2ev(),
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 101), once(115, { dark: 'afterReconcile' })), gets: all } } }));
show('N2b: same, laptop stays to catch up', () => ({ mSends: sendsAlways, events: n2ev(),
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 101), once(115)), gets: all } } }));
show('N2c: laptop returns day 125, catch-up streams V1 before L2, app closed mid-stream', () => ({ mSends: sendsAlways, events: n2ev(),
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 100), once(125, { stopAfter: 'V1' })), catchOrder: ['J0', 'L1', 'V1', 'L2'], gets: all } } }));
// N3: void of a void (C4' chain). O1 removes M (L, day 100); O2 removes O1 without seeing L (U voids L, day 110);
// O3 removes O2 without seeing U (W voids U, day 120): M lost again by L. Both devices hold everything.
show('N3: void of a void, both devices hold every entry', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }, { id: 'U', d: 110, kind: 'void', voids: ['L'] }, { id: 'W', d: 120, kind: 'void', voids: ['U'] }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: daily(1, 400), gets: all } } }));
show('N3b: void of a void; laptop (L, U) away 116-129 returns day 130 (W expired from the mailbox), closes after Reconciling', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }, { id: 'U', d: 110, kind: 'void', voids: ['L'] }, { id: 'W', d: 120, kind: 'void', voids: ['U'] }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 115), once(130, { dark: 'afterReconcile' })), gets: all } } }));
// N4: the key's two devices on two versions of a page: L counts on the phone's version, is inert on the laptop's.
show('N4: two versions of a page; L inert on the laptop\'s version (truth = the phone\'s view)', () => ({ mSends: sendsAlways, truthView: 'phone',
  events: [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: daily(1, 400), gets: all, inert: new Set(['L']) } } }));
// N5: the row expires (day 287) while M stays removed; a laptop last open day 94 returns day 290, renews before catch-up? (v9: batch after catch-up)
show('N5: laptop away 95-289 returns day 290 after the row expired, closes after Reconciling', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }],
  devices: { phone: { session: daily(1, 420), gets: all }, laptop: { session: any(daily(1, 94), once(290, { dark: 'afterReconcile' })), gets: all } } }));
// v10 additions. N1-clean: M sends nothing until the switch goes back on, so no device has dropped a note of M under
// tag L before the reopening (the case where v10's once-per-tag read is still unspent).
show('N1-clean: as N1 (laptop closes at once), but M sends nothing before day 70', () => ({ mSends: (d) => d >= 70,
  events: [J0, { id: 'L', d: 50, kind: 'loss', past: ['J0'] }], actions: [{ d: 60, act: 'off', by: 'phone' }, { d: 70, act: 'on', by: 'laptop' }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 49), once(70, { dark: 'afterReconcile' })), gets: all } } }));
// N1-held: the knowing phone is a desktop held connected; M's last note before the removal lands after it.
show('N1-held: as N1, the phone holds one connection days 1-400', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 50, kind: 'loss', past: ['J0'] }], actions: [{ d: 60, act: 'off', by: 'phone' }, { d: 70, act: 'on', by: 'laptop' }],
  devices: { phone: { session: held(1, 400), gets: all }, laptop: { session: any(daily(1, 49), once(70, { dark: 'afterReconcile' })), gets: all } } }));
// N2-away: the phone is away 98-110 and returns day 111: its mailbox holds L1, L2, V1 and M's notes of days 98-99
// (sent while M was current); it drops them under keeper L2 with the row present. The laptop then deletes (N2).
show('N2-away: phone away 98-110, then N2a on the laptop at day 115', () => ({ mSends: sendsAlways, events: n2ev(),
  devices: { phone: { session: any(daily(1, 97), daily(111, 400)), gets: all }, laptop: { session: any(daily(1, 101), once(115, { dark: 'afterReconcile' })), gets: all } } }));
// N2-spent: L1 day 100, L2 day 101 (concurrent), V1 day 102 voids L1. The laptop (open to 100) stores L1 and writes the
// row (tag L1). The phone, away 99-103, returns day 104: its mailbox holds L1, L2, V1 and M's notes of days 98-99
// (sent before any row); it stores them (keeper now L2), drops M's two notes with the row present: v10 spends tag L2.
// The laptop returns day 125; its catch-up streams V1 before L2 and the app is closed mid-stream (N2c): it deletes.
show('N2-spent: phone drops M\'s pre-removal notes under keeper L2, then N2c on the laptop at day 125', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L1', d: 100, kind: 'loss', past: ['J0'] }, { id: 'L2', d: 101, kind: 'loss', past: ['J0'] }, { id: 'V1', d: 102, kind: 'void', voids: ['L1'] }],
  devices: { phone: { session: any(daily(1, 98), daily(104, 400)), gets: all },
    laptop: { session: any(daily(1, 100), once(125, { stopAfter: 'V1' })), catchOrder: ['J0', 'L1', 'V1', 'L2'], gets: all } } }));
