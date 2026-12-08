// T6 (rules critic, 2026-12-08): two undoings of one removal, one undone simply (K voids V), the other through a
// deeper chain (K2 voids V2, Z2 voids K2, Q2 voids Z2). The phone is online daily and stores every entry in the
// order signed. The laptop (online to day 105: L, V, V2) returns day 115: its mailbox (7 days) brings K2, Z2, Q2
// but not K (day 106), so V stays in force there and M is current; it holds every keeping entry the phone could
// name except K. It deletes on connecting and closes, on days 115, 160 and 200.
import { run, daily, once, any, all } from './v10-rules-door.mjs';
const ev = [{ id: 'J0', d: 0, kind: 'join' }, { id: 'L', d: 100, kind: 'loss', past: ['J0'] },
  { id: 'V', d: 102, kind: 'void', voids: ['L'] }, { id: 'V2', d: 104, kind: 'void', voids: ['L'] }, { id: 'K', d: 106, kind: 'void', voids: ['V'] },
  { id: 'K2', d: 108, kind: 'void', voids: ['V2'] }, { id: 'Z2', d: 110, kind: 'void', voids: ['K2'] }, { id: 'Q2', d: 112, kind: 'void', voids: ['Z2'] }];
for (const p of ['C_once', 'C_fix_nocycle', 'C_once_cycle', 'C_rec_cycle', 'C_fix']) { const r = run({ mSends: () => true, events: ev,
  devices: { phone: { session: daily(1, 420), gets: all }, laptop: { session: any(daily(1, 105), ...[115, 160, 200].map((d) => once(d, { dark: 'afterReconcile' }))), gets: all } } }, p);
  console.log(`${p.padEnd(14)} removed M accepted: ${r.open.padEnd(20)} writes ${r.writes} deletes ${r.deletes} wrongDel ${r.wrongDeletes}`); }
