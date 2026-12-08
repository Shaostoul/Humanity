// v10 D5: the keeping-entry tag ("the newest entry this device stored among those that keep the key lost") with the
// dropped-note write "at most once for each tag". Rules critic, 2026-12-08, on the delivery critic's day model
// (copied as v10-rules-door.mjs; its policy C_once is v10 as written, counting only dropped-note writes).
// NEW trace N3m: the void-of-a-void of delivery N3/N3b, but the phone (the device that knows) was away days 95-125:
// on day 126 its mailbox (7 days) brings W (day 120) and its catch-up then brings L and U, so it stores W BEFORE L.
// Its keeping entries are then L (in force again) and W (which voided U); the NEWEST STORED is L, the very entry
// the laptop holds together with U. The laptop (L, U; never W) opens briefly twice, each time deleting on
// connecting and closing (N2a's and N3b's pattern).
import { run, daily, once, any, all } from './v10-rules-door.mjs';
const J0 = { id: 'J0', d: 0, kind: 'join' };
const pols = ['C_once', 'C_once_all', 'C_once_void', 'C_once_cycle'];
const show = (title, mk) => { console.log(title); for (const p of pols) { const r = run(mk(), p);
  console.log(`  ${p.padEnd(12)} removed M accepted: ${r.open.padEnd(22)} current M refused: ${r.shut.padEnd(20)} writes ${r.writes} deletes ${r.deletes} | read by unaware ${r.unawareProcessed}, dropped ${r.dropped}`); } };
const sendsAlways = () => true;
const n3 = () => [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }, { id: 'U', d: 110, kind: 'void', voids: ['L'] }, { id: 'W', d: 120, kind: 'void', voids: ['U'] }];
for (const returns of [[130], [130, 200]]) show(`N3m: phone stores W before L (away 95-125); laptop (L, U) opens day${returns.length > 1 ? 's' : ''} ${returns.join(' and ')}, deletes, closes`, () => ({ mSends: sendsAlways, events: n3(),
  devices: { phone: { session: any(daily(1, 94), daily(126, 420)), gets: all },
             laptop: { session: any(daily(1, 115), ...returns.map((r) => once(r, { dark: 'afterReconcile' }))), gets: (e) => e.id !== 'W', mailboxGets: (e) => e.id !== 'W' } } }));
// Control: the phone stores L, U, W in order (delivery's N3b), two laptop returns.
show('N3b control, phone online throughout (stores L, U, W in order); laptop opens days 130 and 200', () => ({ mSends: sendsAlways, events: n3(),
  devices: { phone: { session: daily(1, 420), gets: all },
             laptop: { session: any(daily(1, 115), once(130, { dark: 'afterReconcile' }), once(200, { dark: 'afterReconcile' })), gets: (e) => e.id !== 'W', mailboxGets: (e) => e.id !== 'W' } } }));
// N2 with two returns: L1, L2 concurrent, V1 voids L1; the phone stores L2 before L1 (away 96-108: mailbox brings
// L1 day 100? no: L1 100, L2 105 both in the 7 days; give the phone catch-up order L2, L1) and never needs V1.
show('N2r: L1 and L2 concurrent, V1 voids L1; phone away 99-112 stores L2 before L1 and never V1; laptop (L1, V1) opens days 115 and 200', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L1', d: 100, kind: 'loss', past: ['J0'] }, { id: 'L2', d: 105, kind: 'loss', past: ['J0'] }, { id: 'V1', d: 110, kind: 'void', voids: ['L1'] }],
  devices: { phone: { session: any(daily(1, 98), daily(113, 420)), gets: (e) => e.id !== 'V1', mailboxGets: (e) => e.id !== 'V1' && e.id !== 'L1', catchOrder: ['J0', 'L2', 'L1'] },
             laptop: { session: any(daily(1, 101), once(115, { dark: 'afterReconcile' }), once(200, { dark: 'afterReconcile' })), gets: (e) => e.id !== 'L2', mailboxGets: (e) => e.id !== 'L2' } } }));
