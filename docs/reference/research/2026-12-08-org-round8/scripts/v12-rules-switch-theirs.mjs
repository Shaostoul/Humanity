// v12-rules: v12-rules-switch.mjs run on the DELIVERY critic's v12 model (no push-out there: P0-P2 are meaningless on it; v11stack = the tag kept beneath a switch, restored only with its own org_until).
// v12's tag beneath a switch against what the rules critic confirmed before (rules critic, 2026-12-08), on
// v12-rules-door.mjs: the pushed-out case, a genuine restore while the switch was off, the dark-writer guard, p5b.
import { run, daily, once, any, all } from './v12-delivery-door.mjs';
const J0 = { id: 'J0', d: 0, kind: 'join' };
const pols = process.argv[2] ? process.argv[2].split(',') : ['v11', 'v12', 'v11stack'];
const show = (title, mk) => { console.log(title); for (const p of pols) { const r = run(mk(), p);
  console.log(`  ${p.padEnd(5)} removed M accepted: ${r.open.padEnd(20)} current M refused: ${r.shut.padEnd(22)} writes ${r.writes} deletes ${r.deletes} wrongDel ${r.wrongDeletes}`); } };
const sends = () => true, L = { id: 'L', d: 100, kind: 'loss', past: ['J0'] };
const both = () => ({ phone: { session: daily(1, 600), gets: all }, laptop: { session: daily(1, 600), gets: all } });
// P0..P3: M removed day 100 (row tagged L, org_until 287); the organiser pushes L out of every store on day 110
// (S3'), so M is current everywhere and no device can delete the row (the stated case, to day 287).
show('P0 pushed out, no switch (the stated case: refused to the row\'s org_until, day 287)', () => ({ days: 600, mSends: sends, events: [J0, L], pushOut: [{ id: 'L', d: 110 }], devices: both() }));
show('P1 pushed out; the person turns M off day 200 and back on day 210', () => ({ days: 600, mSends: sends, events: [J0, L], pushOut: [{ id: 'L', d: 110 }], devices: both(),
  actions: [{ id: 'o1', d: 200, act: 'off', by: 'phone' }, { d: 210, act: 'on', by: 'phone', prev: 'o1' }] }));
show('P2 pushed out; off day 280, on day 281, off day 450, on day 451', () => ({ days: 700, mSends: sends, events: [J0, L], pushOut: [{ id: 'L', d: 110 }],
  devices: { phone: { session: daily(1, 700), gets: all }, laptop: { session: daily(1, 700), gets: all } },
  actions: [{ id: 'o1', d: 280, act: 'off', by: 'phone' }, { id: 'n1', d: 281, act: 'on', by: 'phone', prev: 'o1' }, { id: 'o2', d: 450, act: 'off', by: 'phone' }, { d: 451, act: 'on', by: 'phone', prev: 'o2' }] }));
// P3: genuine restore while off: L day 100, phone off day 120, V voids L day 150, on day 200 (both hold everything).
const LV = () => [J0, L, { id: 'V', d: 150, kind: 'void', voids: ['L'] }];
show('P3 genuine restore while off; phone turns it on day 200', () => ({ mSends: sends, events: LV(), devices: both(),
  actions: [{ id: 'o1', d: 120, act: 'off', by: 'phone' }, { d: 200, act: 'on', by: 'phone', prev: 'o1' }] }));
// P3b: the laptop never held L (V reached it, L did not: V need not have seen L) turns it on and closes at once.
show('P3b genuine restore; a laptop holding V but never L turns it on day 200 and closes after Reconciling', () => ({ mSends: sends, events: LV(),
  devices: { phone: { session: daily(1, 420), gets: all }, laptop: { session: any(daily(1, 99), once(200, { dark: 'afterReconcile' }), daily(230, 420)), gets: (e) => e.id !== 'L', mailboxGets: (e) => e.id !== 'L' } },
  actions: [{ id: 'o1', d: 120, act: 'off', by: 'phone' }, { d: 200, act: 'on', by: 'laptop', prev: 'o1' }] }));
// P3c: as P3b, but the phone (the only holder of L on this key) is away 195-260.
show('P3c as P3b, the phone (holds L and V) away days 195-260', () => ({ mSends: sends, events: LV(),
  devices: { phone: { session: any(daily(1, 194), daily(261, 420)), gets: all }, laptop: { session: any(daily(1, 99), once(200, { dark: 'afterReconcile' }), daily(230, 420)), gets: (e) => e.id !== 'L', mailboxGets: (e) => e.id !== 'L' } },
  actions: [{ id: 'o1', d: 120, act: 'off', by: 'phone' }, { d: 200, act: 'on', by: 'laptop', prev: 'o1' }] }));
// P4: dark-writer guard: the phone heard of L, never of V (cannot get it), writes; the laptop (L, V) turns the
// switch off day 140 and on day 150.
show('P4 dark writer (phone: L, never V) and a switch off/on by the laptop that holds both', () => ({ mSends: sends, events: [J0, L, { id: 'V', d: 110, kind: 'void', voids: ['L'] }],
  devices: { laptop: { session: daily(1, 420), gets: all }, phone: { session: any(daily(1, 94), daily(131, 420)), gets: (e) => e.id !== 'V', mailboxGets: (e) => e.id !== 'V' } },
  actions: [{ id: 'o1', d: 140, act: 'off', by: 'laptop' }, { d: 150, act: 'on', by: 'laptop', prev: 'o1' }] }));
// P5 (p5b with a switch): rM day 100, dA voids rM day 110, dB voids dA day 120 (M lost by rM). The phone holds all
// (row tagged dB); the laptop never gets dB; the phone turns M off day 130, the laptop turns it on day 140 (dark).
show('P5 p5b with a switch: the laptop (rM, dA, never dB) turns the switch on, closes, then opens daily', () => ({ mSends: sends,
  events: [J0, { id: 'rM', d: 100, kind: 'loss', past: ['J0'] }, { id: 'dA', d: 110, kind: 'void', voids: ['rM'] }, { id: 'dB', d: 120, kind: 'void', voids: ['dA'] }],
  devices: { phone: { session: daily(1, 420), gets: all }, laptop: { session: any(daily(1, 115), once(140, { dark: 'afterReconcile' }), daily(150, 420)), gets: (e) => e.id !== 'dB', mailboxGets: (e) => e.id !== 'dB' } },
  actions: [{ id: 'o1', d: 130, act: 'off', by: 'phone' }, { d: 140, act: 'on', by: 'laptop', prev: 'o1' }] }));
// P6: a switch that outlives the removal row's own org_until. L day 50 (row until 237); the phone turns M off day 60
// (switch until 247); the laptop, which has not heard of L, turns it on day 240 and closes at once.
show('P6 switch kept off past the removal row\'s own org_until; a laptop that has not heard turns it on day 240 (dark)', () => ({ mSends: sends,
  events: [J0, { id: 'L', d: 50, kind: 'loss', past: ['J0'] }],
  devices: { phone: { session: daily(1, 420), gets: all }, laptop: { session: any(daily(1, 49), once(240, { dark: 'afterReconcile' })), gets: all } },
  actions: [{ id: 'o1', d: 60, act: 'off', by: 'phone' }, { d: 240, act: 'on', by: 'laptop', prev: 'o1' }] }));
// P6b: as P6, but the laptop stays connected daily from day 240 and can never obtain L (so it renews).
show('P6b as P6, the laptop stays connected daily from day 240 and can never obtain L', () => ({ mSends: sends,
  events: [J0, { id: 'L', d: 50, kind: 'loss', past: ['J0'] }],
  devices: { phone: { session: daily(1, 420), gets: all }, laptop: { session: any(daily(1, 49), daily(240, 420)), gets: (e) => e.id !== 'L', mailboxGets: (e) => e.id !== 'L' } },
  actions: [{ id: 'o1', d: 60, act: 'off', by: 'phone' }, { d: 240, act: 'on', by: 'laptop', prev: 'o1' }] }));
// P6c: as P6b, with the keeping entry L already named by the phone on an earlier dropped note (an N1 reopening on
// day 70 by the laptop, before the switch: the laptop turns M on... modelled as a first off/on pair days 60/70).
show('P6c as P6b, after an earlier reopening (off 55, laptop on 70 dark: the phone names L on a drop), then off 80, on 240', () => ({ mSends: sends,
  events: [J0, { id: 'L', d: 50, kind: 'loss', past: ['J0'] }],
  devices: { phone: { session: daily(1, 420), gets: all }, laptop: { session: any(daily(1, 49), once(70, { dark: 'afterReconcile' }), daily(240, 420)), gets: (e) => e.id !== 'L', mailboxGets: (e) => e.id !== 'L' } },
  actions: [{ id: 'o0', d: 52, act: 'off', by: 'phone' }, { id: 'n0', d: 70, act: 'on', by: 'laptop', prev: 'o0' }, { id: 'o1', d: 80, act: 'off', by: 'phone' }, { d: 240, act: 'on', by: 'laptop', prev: 'o1' }] }));
