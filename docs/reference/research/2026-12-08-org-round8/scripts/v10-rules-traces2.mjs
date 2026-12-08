// v10 D5 as written (policy C_once of the copied delivery model: transition trigger, keeping-entry tag, daily read,
// dropped-note write at most once per tag), against traces where the device that knows STORED the entries in an
// order that makes its newest keeping entry one the behind device holds. The behind device CAN catch up every entry
// (gets: all), but closes right after Reconciling on connecting (the pattern of delivery N2a and N3b, which v10
// counts as closed). Variants: C_once_cycle (a dropped-note write names the newest keeping entry not yet named by
// one of its dropped-note writes), C_once_void (prefer a void-of-a-void keeping entry over a loss).
// Rules critic, 2026-12-08.
import { run, daily, once, any, all } from './v10-rules-door.mjs';
const J0 = { id: 'J0', d: 0, kind: 'join' };
const pols = process.argv[2] ? process.argv[2].split(',') : ['C_once', 'C_once_cycle', 'C_once_void', 'C_fix', 'C_fix_nocycle', 'C_rec_cycle'];
const show = (title, mk) => { console.log(title); for (const p of pols) { const r = run(mk(), p);
  console.log(`  ${p.padEnd(12)} removed M accepted: ${r.open.padEnd(22)} current M refused: ${r.shut.padEnd(20)} writes ${r.writes} deletes ${r.deletes} wrongDel ${r.wrongDeletes.split(' ').length > 3 ? r.wrongDeletes.split(' ').slice(0,3).join(' ') + ' ...' : r.wrongDeletes} | M's notes read as a member's by the behind device ${r.unawareProcessed}`); } };
const sendsAlways = () => true;
const dark = (d) => once(d, { dark: 'afterReconcile' });
// T1 (N3m): O1 removes M (L, d100); O2 demotes O1 unseen (U voids L, d110); O3, having seen neither, demotes O2 (W
// voids U, d120): M lost again. Phone away 95-125: day 126 its mailbox (7 days) brings W, catch-up then brings L, U.
const n3 = [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }, { id: 'U', d: 110, kind: 'void', voids: ['L'] }, { id: 'W', d: 120, kind: 'void', voids: ['U'] }];
for (const rets of [[130], [130, 200], [130, 160, 200, 260]]) show(`T1 void of a void, phone stored W before L; laptop (L, U) opens day(s) ${rets.join(', ')}, deletes, closes`, () => ({ mSends: sendsAlways, events: n3,
  devices: { phone: { session: any(daily(1, 94), daily(126, 420)), gets: all, catchOrder: ['J0', 'W', 'L', 'U'] },
             laptop: { session: any(daily(1, 115), ...rets.map(dark)), gets: all } } }));
// T2 (N2r): two removals of M by A and B, neither seeing the other (L1 d100, L2 d105); C demotes A unseen (V1 voids L1,
// d110). Phone away 99-112: its mailbox on day 113 brings L1 and L2 (both under 7 days; it receives L2 first), never V1.
// Laptop (open to 101, holds L1) returns day 115: its mailbox brings V1 (under 7 days), not L2 (day 105, 10 days old).
const n2 = [J0, { id: 'L1', d: 100, kind: 'loss', past: ['J0'] }, { id: 'L2', d: 105, kind: 'loss', past: ['J0'] }, { id: 'V1', d: 110, kind: 'void', voids: ['L1'] }];
for (const rets of [[115], [115, 200]]) show(`T2 concurrent removals, phone stored L2 before L1; laptop (L1, V1) opens day(s) ${rets.join(', ')}, deletes, closes`, () => ({ mSends: sendsAlways, events: n2,
  devices: { phone: { session: any(daily(1, 98), daily(113, 420)), gets: (e) => e.id !== 'V1', mailboxGets: (e) => e.id !== 'V1' && e.id !== 'L1', catchOrder: ['J0', 'L2', 'L1'] },
             laptop: { session: any(daily(1, 101), ...rets.map(dark)), gets: all, mailboxGets: (e) => e.id !== 'L2' } } }));
// T3: chain of depth four, stored in order by the phone: L, U voids L, W voids U, Z voids W, Q voids Z (M lost by L).
// Laptop holds L, U, W, Z (current), returns after Q left the mailbox.
const n4 = [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }, { id: 'U', d: 105, kind: 'void', voids: ['L'] }, { id: 'W', d: 110, kind: 'void', voids: ['U'] },
  { id: 'Z', d: 115, kind: 'void', voids: ['W'] }, { id: 'Q', d: 120, kind: 'void', voids: ['Z'] }];
for (const rets of [[130], [130, 200], [130, 160, 200]]) show(`T3 chain of four voids (Q keeps L in force); laptop (L, U, W, Z) opens day(s) ${rets.join(', ')}, deletes, closes`, () => ({ mSends: sendsAlways, events: n4,
  devices: { phone: { session: daily(1, 420), gets: all }, laptop: { session: any(daily(1, 116), ...rets.map(dark)), gets: all } } }));
// T4: v8's dark-writer guard with the dropped-note write: the phone heard of L, never of its undoing V (it cannot get
// V), stays connected daily, and keeps dropping a CURRENT member's notes. The laptop holds both.
show('T4 behind phone (L, never V) online daily, dropping a current member\'s notes; laptop holds L and V', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }, { id: 'V', d: 110, kind: 'void', voids: ['L'] }],
  devices: { laptop: { session: daily(1, 420), gets: all }, phone: { session: any(daily(1, 94), daily(131, 420)), gets: (e) => e.id !== 'V', mailboxGets: (e) => e.id !== 'V' } } }));
show('T4b same, the laptop reconnects only weekly', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }, { id: 'V', d: 110, kind: 'void', voids: ['L'] }],
  devices: { laptop: { session: (d) => (d % 7 === 0 ? { start: d, end: d } : null), gets: all }, phone: { session: any(daily(1, 94), daily(131, 420)), gets: (e) => e.id !== 'V', mailboxGets: (e) => e.id !== 'V' } } }));
