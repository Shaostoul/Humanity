// v13-rules: T1, T3, T6, T4 on the v13 copy of the door model.
// v12-rules: v11-rules-traces.mjs (T1, T3, T6, T4) on the v12 copy of the door model.
// v11 D5 as written (policy v11 of v11-rules-door.mjs: mark on drop, write at the next read naming the newest
// keeping entry, to any depth, not yet named in a dropped-note write; marks and named tags kept) against the rules
// critic's v10 traces T1, T3, T6 and T4, plus the same with the phone on ONE held connection (its marks wait for
// the daily read). Policies: v10 (as the delivery model reads v10), v11_noRot (mark, one tag), v10rules (the rules
// critic's v10 line, write on drop), v11. Rules critic, 2026-12-08.
import { run, daily, held, once, any, all } from './v13-rules-door.mjs';
const J0 = { id: 'J0', d: 0, kind: 'join' };
const pols = process.argv[2] ? process.argv[2].split(',') : ['v12', 'v13'];
const show = (title, mk) => { console.log(title); for (const p of pols) { const r = run(mk(), p);
  const w = r.wrongDeletes === '-' ? [] : r.wrongDeletes.split(' ');
  console.log(`  ${p.padEnd(10)} removed M accepted: ${r.open.padEnd(22)} current M refused: ${r.shut.padEnd(18)} writes ${r.writes} deletes ${r.deletes} reopenings by the behind device ${w.length} (${w.join(' ') || '-'}) | M's notes read as a member's ${r.unawareProcessed}`); } };
const sendsAlways = () => true;
const dark = (d) => once(d, { dark: 'afterReconcile' });
const n3 = [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }, { id: 'U', d: 110, kind: 'void', voids: ['L'] }, { id: 'W', d: 120, kind: 'void', voids: ['U'] }];
for (const [lab, ph] of [['phone reconnects daily', any(daily(1, 94), daily(126, 420))], ['phone holds one connection 126-420', any(daily(1, 94), held(126, 420))]])
  for (const rets of [[130, 200], [130, 160, 200, 260]]) show(`T1 (${lab}) phone stored W before L; laptop (L, U) opens ${rets.join(', ')}, deletes, closes`, () => ({ mSends: sendsAlways, events: n3,
    devices: { phone: { session: ph, gets: all, catchOrder: ['J0', 'W', 'L', 'U'] }, laptop: { session: any(daily(1, 115), ...rets.map(dark)), gets: all } } }));
const n4 = [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }, { id: 'U', d: 105, kind: 'void', voids: ['L'] }, { id: 'W', d: 110, kind: 'void', voids: ['U'] },
  { id: 'Z', d: 115, kind: 'void', voids: ['W'] }, { id: 'Q', d: 120, kind: 'void', voids: ['Z'] }];
show('T3 chain of four voids; laptop (L, U, W, Z) opens 130, 160, 200, deletes, closes', () => ({ mSends: sendsAlways, events: n4,
  devices: { phone: { session: daily(1, 420), gets: all }, laptop: { session: any(daily(1, 116), ...[130, 160, 200].map(dark)), gets: all } } }));
const t6 = [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }, { id: 'V', d: 102, kind: 'void', voids: ['L'] }, { id: 'V2', d: 104, kind: 'void', voids: ['L'] },
  { id: 'K', d: 106, kind: 'void', voids: ['V'] }, { id: 'K2', d: 108, kind: 'void', voids: ['V2'] }, { id: 'Z2', d: 110, kind: 'void', voids: ['K2'] }, { id: 'Q2', d: 112, kind: 'void', voids: ['Z2'] }];
for (const [lab, ph] of [['phone reconnects daily', daily(1, 420)], ['phone holds one connection', held(1, 420)]])
  show(`T6 (${lab}) two undoings, one through a deeper chain; laptop (L, V, V2, K2, Z2, Q2) opens 115, 160, 200, 260, deletes, closes`, () => ({ mSends: sendsAlways, events: t6,
    devices: { phone: { session: ph, gets: all }, laptop: { session: any(daily(1, 105), ...[115, 160, 200, 260].map(dark)), gets: all } } }));
show('T4 behind phone (L, never V) online daily, dropping a current member\'s notes; laptop holds L and V', () => ({ mSends: sendsAlways,
  events: [J0, { id: 'L', d: 100, kind: 'loss', past: ['J0'] }, { id: 'V', d: 110, kind: 'void', voids: ['L'] }],
  devices: { laptop: { session: daily(1, 420), gets: all }, phone: { session: any(daily(1, 94), daily(131, 420)), gets: (e) => e.id !== 'V', mailboxGets: (e) => e.id !== 'V' } } }));
