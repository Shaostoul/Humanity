// v13-rules: the delivery critic's v12-delivery-traces.mjs on the v13 copy of the door model.
// v12-rules: the delivery critic's v12-delivery-traces.mjs run on the rules critic's v12 copy of the door model.
// Delivery critic, 2026-12-08, v12 check (v11-delivery-traces on the v12 model, plus Expiry over 800 days). Earlier header: v11 check: v10's traces re-run on v11 as written (v10fix = the line the v10 check
// proposed; v11 = as written), plus depth and rotation traces, and switch toggled twice by a device that has not heard.
import { run, daily, held, once, any, all } from './v13-rules-door.mjs';
const J0 = { id: 'J0', d: 0, kind: 'join' };
const pols = process.argv[2] ? process.argv[2].split(',') : ['v9', 'v11', 'v11stack', 'v12', 'v12lazy'];
const verbose = process.argv[3] === 'log';
const show = (title, mk) => { console.log(title); for (const p of pols) { const r = run(mk(), p);
  console.log(`  ${p.padEnd(10)} removed M accepted: ${r.open.padEnd(20)} current M refused: ${r.shut.padEnd(18)} writes ${r.writes} (drop ${r.dropWrites}) deletes ${r.deletes} reads ${r.reads} catch-ups ${r.catchUps} wrongDel ${(() => { const w = r.wrongDeletes.split(' '); return w[0] === '-' ? '-' : w.slice(0, 2).join(' ') + (w.length > 2 ? ' +' + (w.length - 2) + ' more' : ''); })()} | unaware read ${r.unawareProcessed}, dropped ${r.dropped}`);
  if (verbose) console.log(`      ${r.log}`); } };
const sendsAlways = () => true;
for (const can of [true, false]) show(`W1${can ? 'a' : 'b'}: laptop behind on the removal opens day 185 (catch-up ${can ? 'brings' : 'cannot bring'} L)`, () => ({
  events: [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }], mSends: sendsAlways,
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 94), once(185)), gets: (e) => can || e.id !== 'L' } } }));
for (const [lab, lap] of [['laptop reconnects daily', daily(1, 400)], ['laptop holds ONE connection days 1-400 (desktop)', held(1, 400)]]) show(`W2: late learner; ${lab}`, () => ({
  events: [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }, { id: 'V', d: 110, kind: 'void', voids: ['L'] }],
  devices: { laptop: { session: lap, gets: all }, phone: { session: any(daily(1, 94), once(131)), gets: (e) => e.id !== 'V', mailboxGets: (e) => e.id !== 'V' } } }));
show('F1: pass given by the other device', () => ({ passUntil0: 0, mSends: sendsAlways,
  events: [{ id: 'J', d: 50, kind: 'join' }, { id: 'L', d: 55, kind: 'loss', past: ['J'] }],
  devices: { phone: { session: any(daily(1, 44), daily(60, 400)), gets: all }, laptop: { session: any(daily(46, 51), daily(250, 400)), gets: all } } }));
show('S3 restore: one device turns the switch back on', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 50, kind: 'loss', past: ['J0'] }], actions: [{ d: 60, act: 'off', by: 'phone' }, { d: 70, act: 'on', by: 'phone' }],
  devices: { phone: { session: daily(1, 400), gets: all } } }));
show('R2: second removal after the undo; laptop behind on L2', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L1', d: 100, kind: 'loss', past: ['J0'] }, { id: 'V1', d: 110, kind: 'void', voids: ['L1'] }, { id: 'L2', d: 150, kind: 'loss', past: ['V1'] }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 140), once(200)), gets: all } } }));
for (const dark of [true, false]) show(`N1: laptop that has not heard of L turns the switch back on day 70 ${dark ? 'and closes at once' : 'and stays to catch up'}`, () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 50, kind: 'loss', past: ['J0'] }], actions: [{ d: 60, act: 'off', by: 'phone' }, { d: 70, act: 'on', by: 'laptop' }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 49), once(70, dark ? { dark: 'afterReconcile' } : {})), gets: all } } }));
const n2ev = () => [J0, { id: 'L1', d: 100, kind: 'loss', past: ['J0'] }, { id: 'L2', d: 105, kind: 'loss', past: ['J0'] }, { id: 'V1', d: 110, kind: 'void', voids: ['L1'] }];
show('N2a: laptop (L1) returns day 115, mailbox brings V1 not L2, closes after Reconciling', () => ({ mSends: sendsAlways, events: n2ev(),
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 101), once(115, { dark: 'afterReconcile' })), gets: all } } }));
show('N2c: laptop returns day 125, catch-up streams V1 before L2, app closed mid-stream', () => ({ mSends: sendsAlways, events: n2ev(),
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 100), once(125, { stopAfter: 'V1' })), catchOrder: ['J0', 'L1', 'V1', 'L2'], gets: all } } }));
show('N3: void of a void, both devices hold every entry', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }, { id: 'U', d: 110, kind: 'void', voids: ['L'] }, { id: 'W', d: 120, kind: 'void', voids: ['U'] }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: daily(1, 400), gets: all } } }));
show('N3b: void of a void; laptop (L, U) away 116-129 returns day 130 (W expired from the mailbox), closes after Reconciling', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }, { id: 'U', d: 110, kind: 'void', voids: ['L'] }, { id: 'W', d: 120, kind: 'void', voids: ['U'] }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 115), once(130, { dark: 'afterReconcile' })), gets: all } } }));
show('N4: two versions of a page; L inert on the laptop\'s version (truth = the phone\'s view)', () => ({ mSends: sendsAlways, truthView: 'phone',
  events: [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: daily(1, 400), gets: all, inert: new Set(['L']) } } }));
show('N4-3: two versions; three keeping entries on the phone\'s version (L1, L2, L3), all inert on the laptop\'s', () => ({ mSends: sendsAlways, truthView: 'phone',
  events: [J0, { id: 'L1', d: 100, kind: 'loss', past: ['J0'] }, { id: 'L2', d: 101, kind: 'loss', past: ['J0'] }, { id: 'L3', d: 102, kind: 'loss', past: ['J0'] }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: daily(1, 400), gets: all, inert: new Set(['L1', 'L2', 'L3']) } } }));
show('N4-held: N4 with the phone held connected days 1-400', () => ({ mSends: sendsAlways, truthView: 'phone',
  events: [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }],
  devices: { phone: { session: held(1, 400), gets: all }, laptop: { session: daily(1, 400), gets: all, inert: new Set(['L']) } } }));
show('N5: laptop away 95-289 returns day 290 after the row expired, closes after Reconciling', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }],
  devices: { phone: { session: daily(1, 420), gets: all }, laptop: { session: any(daily(1, 94), once(290, { dark: 'afterReconcile' })), gets: all } } }));
show('N1-clean: as N1 (laptop closes at once), but M sends nothing before day 70', () => ({ mSends: (d) => d >= 70,
  events: [J0, { id: 'L', d: 50, kind: 'loss', past: ['J0'] }], actions: [{ d: 60, act: 'off', by: 'phone' }, { d: 70, act: 'on', by: 'laptop' }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 49), once(70, { dark: 'afterReconcile' })), gets: all } } }));
show('N1-held: as N1, the phone holds one connection days 1-400', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 50, kind: 'loss', past: ['J0'] }], actions: [{ d: 60, act: 'off', by: 'phone' }, { d: 70, act: 'on', by: 'laptop' }],
  devices: { phone: { session: held(1, 400), gets: all }, laptop: { session: any(daily(1, 49), once(70, { dark: 'afterReconcile' })), gets: all } } }));
show('N2-spent: phone drops M\'s pre-removal notes under keeper L2, then N2c on the laptop at day 125', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L1', d: 100, kind: 'loss', past: ['J0'] }, { id: 'L2', d: 101, kind: 'loss', past: ['J0'] }, { id: 'V1', d: 102, kind: 'void', voids: ['L1'] }],
  devices: { phone: { session: any(daily(1, 98), daily(104, 400)), gets: all },
    laptop: { session: any(daily(1, 100), once(125, { stopAfter: 'V1' })), catchOrder: ['J0', 'L1', 'V1', 'L2'], gets: all } } }));
// ---- v11 additions
// Depth: L, U voids L, W voids U, X voids W, Y voids X (lost again by L and W... see keeping set). The laptop holds the
// chain up to X and is away when Y lands; it returns after Y left the mailbox and closes after Reconciling.
const deep = () => [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }, { id: 'U', d: 105, kind: 'void', voids: ['L'] }, { id: 'W', d: 110, kind: 'void', voids: ['U'] },
  { id: 'X', d: 115, kind: 'void', voids: ['W'] }, { id: 'Y', d: 120, kind: 'void', voids: ['X'] }];
show('N3-depth4: L, U, W, X, Y (each voids the one before); laptop holds up to X, away 119-134, closes after Reconciling', () => ({ mSends: sendsAlways, events: deep(),
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 118), once(135, { dark: 'afterReconcile' })), gets: all } } }));
show('N3-depth4-arrival: as above, the phone stores Y before W (W arrives late through catch-up)', () => ({ mSends: sendsAlways, events: deep(),
  devices: { phone: { session: daily(1, 400), gets: all, mailboxGets: (e) => e.id !== 'W', catchOrder: ['J0', 'L', 'U', 'X', 'Y', 'W'] }, laptop: { session: any(daily(1, 118), once(135, { dark: 'afterReconcile' })), gets: all } } }));
// Switch toggled twice by a device that has not heard of L (the rotation spends L on the first reopening).
show('N1-twice-A: as N1 (dark laptop turns it on day 70); the same laptop turns it off day 80 and on day 81 (dark both), next opens day 300', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 50, kind: 'loss', past: ['J0'] }],
  actions: [{ id: 'o1', d: 60, act: 'off', by: 'phone' }, { id: 'n1', d: 70, act: 'on', by: 'laptop', prev: 'o1' }, { id: 'o2', d: 80, act: 'off', by: 'laptop', prev: 'n1' }, { id: 'n2', d: 81, act: 'on', by: 'laptop', prev: 'o2' }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 49), once(70, { dark: 'afterReconcile' }), once(80, { dark: 'afterReconcile' }), once(81, { dark: 'afterReconcile' }), daily(300, 400)), gets: all } } }));
show('N1-twice-B: phone turns the former member off day 60 and again day 90; the dark laptop turns it on day 70 and day 100, next opens day 300', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 50, kind: 'loss', past: ['J0'] }],
  actions: [{ id: 'o1', d: 60, act: 'off', by: 'phone' }, { id: 'n1', d: 70, act: 'on', by: 'laptop', prev: 'o1' }, { id: 'o2', d: 90, act: 'off', by: 'phone', prev: 'n1' }, { id: 'n2', d: 100, act: 'on', by: 'laptop', prev: 'o2' }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 49), once(70, { dark: 'afterReconcile' }), once(100, { dark: 'afterReconcile' }), daily(300, 400)), gets: all } } }));
show('N2-then-switch: N2a (laptop deletes, phone names L2), then the laptop, still without L2, turns M off day 130 and on day 131 (dark), next opens day 300', () => ({ mSends: sendsAlways, events: n2ev(),
  actions: [{ id: 'o1', d: 130, act: 'off', by: 'laptop' }, { id: 'n1', d: 131, act: 'on', by: 'laptop', prev: 'o1' }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 101), once(115, { dark: 'afterReconcile' }), once(130, { dark: 'afterReconcile' }), once(131, { dark: 'afterReconcile' }), daily(300, 400)), gets: all } } }));
// The mark between drop and read: M's note dropped (M lost), then the undo arrives in the same session's catch-up.
show('Mark-then-undo: door open (N1), phone drops a note day 75 from its mailbox, then catch-up brings V (voids L, day 75)', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 50, kind: 'loss', past: ['J0'] }, { id: 'V', d: 75, kind: 'void', voids: ['L'] }],
  actions: [{ d: 60, act: 'off', by: 'phone' }, { d: 70, act: 'on', by: 'laptop' }],
  devices: { phone: { session: any(daily(1, 69), daily(75, 400)), gets: all, mailboxGets: (e) => e.id !== 'V' }, laptop: { session: any(daily(1, 49), once(70, { dark: 'afterReconcile' })), gets: all } } }));
show('N1-twice-A2: as N1-twice-A, but the laptop turns it off and on again in one short session on day 80', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 50, kind: 'loss', past: ['J0'] }],
  actions: [{ id: 'o1', d: 60, act: 'off', by: 'phone' }, { id: 'n1', d: 70, act: 'on', by: 'laptop', prev: 'o1' }, { id: 'o2', d: 80, act: 'off', by: 'laptop', prev: 'n1' }, { id: 'n2', d: 80, act: 'on', by: 'laptop', prev: 'o2' }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 49), once(70, { dark: 'afterReconcile' }), once(80, { dark: 'afterReconcile' }), daily(300, 400)), gets: all } } }));
show('N1-pre: the phone turned M off on day 40, before the removal L (day 50): no removal row under the switch; the dark laptop turns it on day 70, off and on day 80, next opens day 300', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 50, kind: 'loss', past: ['J0'] }],
  actions: [{ id: 'o1', d: 40, act: 'off', by: 'phone' }, { id: 'n1', d: 70, act: 'on', by: 'laptop', prev: 'o1' }, { id: 'o2', d: 80, act: 'off', by: 'laptop', prev: 'n1' }, { id: 'n2', d: 80, act: 'on', by: 'laptop', prev: 'o2' }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 49), once(70, { dark: 'afterReconcile' }), once(80, { dark: 'afterReconcile' }), daily(300, 400)), gets: all } } }));
show('Restore-truly: M removed (L, day 50), phone turns M off day 60, V (voids L) day 65 restores M, laptop turns M on day 70 (both devices hold everything)', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 50, kind: 'loss', past: ['J0'] }, { id: 'V', d: 65, kind: 'void', voids: ['L'] }],
  actions: [{ id: 'o1', d: 60, act: 'off', by: 'phone' }, { id: 'n1', d: 70, act: 'on', by: 'laptop', prev: 'o1' }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: daily(1, 400), gets: all } } }));
show('Mark-then-undo-held: door open (N1); the held phone drops a live note on day 71, then its catch-up stores V (voids L, day 71) before the daily read', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 50, kind: 'loss', past: ['J0'] }, { id: 'V', d: 71, kind: 'void', voids: ['L'] }],
  actions: [{ d: 60, act: 'off', by: 'phone' }, { d: 70, act: 'on', by: 'laptop' }],
  devices: { phone: { session: held(1, 400), gets: all, mailboxGets: (e) => e.id !== 'V' }, laptop: { session: any(daily(1, 49), once(70, { dark: 'afterReconcile' })), gets: all } } }));
show('Loose: L1 voided twice (U, U2), W voids U (L1 still undone by U2), L3 removes M; phone turns M off day 126; laptop (lacks L3) turns it on day 130, opens on day 135 and closes after Reconciling, then daily from 140', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L1', d: 100, kind: 'loss', past: ['J0'] }, { id: 'U', d: 105, kind: 'void', voids: ['L1'] }, { id: 'U2', d: 106, kind: 'void', voids: ['L1'] }, { id: 'L3', d: 120, kind: 'loss', past: ['J0'] }, { id: 'W', d: 124, kind: 'void', voids: ['U'] }],
  actions: [{ id: 'o1', d: 126, act: 'off', by: 'phone' }, { id: 'n1', d: 130, act: 'on', by: 'laptop', prev: 'o1' }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 118), once(130, { dark: 'afterReconcile' }), once(135, { dark: 'afterReconcile' }), daily(140, 400)), gets: all } } }));
show('Expiry-unobtainable: as Loose, but the laptop can never obtain L3 (every member it reaches lacks it) and opens daily from 135', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L1', d: 100, kind: 'loss', past: ['J0'] }, { id: 'U', d: 105, kind: 'void', voids: ['L1'] }, { id: 'U2', d: 106, kind: 'void', voids: ['L1'] }, { id: 'L3', d: 120, kind: 'loss', past: ['J0'] }, { id: 'W', d: 124, kind: 'void', voids: ['U'] }],
  actions: [{ id: 'o1', d: 126, act: 'off', by: 'phone' }, { id: 'n1', d: 130, act: 'on', by: 'laptop', prev: 'o1' }],
  devices: { phone: { session: daily(1, 400), gets: all }, laptop: { session: any(daily(1, 118), once(130, { dark: 'afterReconcile' }), daily(135, 400)), gets: (e) => e.id !== 'L3' } } }));
show('Expiry-unobtainable-800: as Expiry-unobtainable, run for 800 days (the laptop opens daily to day 800)', () => ({ mSends: sendsAlways, days: 800,
  events: [J0, { id: 'L1', d: 100, kind: 'loss', past: ['J0'] }, { id: 'U', d: 105, kind: 'void', voids: ['L1'] }, { id: 'U2', d: 106, kind: 'void', voids: ['L1'] }, { id: 'L3', d: 120, kind: 'loss', past: ['J0'] }, { id: 'W', d: 124, kind: 'void', voids: ['U'] }],
  actions: [{ id: 'o1', d: 126, act: 'off', by: 'phone' }, { id: 'n1', d: 130, act: 'on', by: 'laptop', prev: 'o1' }],
  devices: { phone: { session: daily(1, 800), gets: all }, laptop: { session: any(daily(1, 118), once(130, { dark: 'afterReconcile' }), daily(135, 800)), gets: (e) => e.id !== 'L3' } } }));
