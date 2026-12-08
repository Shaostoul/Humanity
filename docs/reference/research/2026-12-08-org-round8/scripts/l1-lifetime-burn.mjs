// L1b (round-eight P1): "never a new entry whose past would reach MAX_ENTRIES - RESERVE: leave out the heads of
// the signer with the most entries in that past (never this phone's own) until it fits". The leave-out fires
// only AT the threshold. A member who lands a chain just UNDER it is built on by every honest phone (they are
// a current member, their entries are valid), and the organisation's whole lifetime is gone: every later
// honest entry's past already holds the chain, own heads included, and nothing fits.
// Caps as the design's laws lower them: MAX_ENTRIES 96 (CAPS_TINY), RESERVE scaled to 8 (threshold 88).
// Round seven's buildable (P1 heads) plus the round-eight leave-out rule emulated on top.
import { mods, keyOf, MIN } from './h7.mjs';
const m = await mods();
const { org, deps } = m;
const reg = (await import('./h7.mjs')).regress;
const MAXE = 96, RESERVE = 8, LIMIT = MAXE - RESERVE;
const O = 0, V1 = 3, V2 = 4, V3 = 5, X = 6;
const ATTACK = process.env.ATTACK !== '0';
const w = await reg.world(m, {});
await w.enrol(O, V1); await w.enrol(O, V2); await w.enrol(O, V3); await w.enrol(O, X);
for (let i = 0; i < 3; i++) await w.sign('listing ' + i, [V1, V2, V3][i], { act: 'listing', name: 'h' + i, level: 'members' });
const pastSize = (st, prev) => {
  const rows = new Map(st.stored.map((r) => [r.id, r]));
  const seen = new Set(); const walk = prev.slice();
  while (walk.length) { const id = walk.pop(); if (seen.has(id) || !rows.has(id)) continue; seen.add(id); for (const p of rows.get(id).sees) walk.push(p); }
  return seen.size; // entries in the past (the founding is not a row here)
};
// Round-eight P1 cap rule over round seven's heads.
function r8heads(st, key, now) {
  let heads = org.buildable(st, key, now);
  const me = st.did(key);
  const rows = new Map(st.stored.map((r) => [r.id, r]));
  for (;;) {
    if (pastSize(st, heads) + 1 < LIMIT) return { heads, fits: true };
    // the signer with the most entries in that past, never this phone's own
    const seen = new Set(); const walk = heads.slice(); const per = new Map();
    while (walk.length) { const id = walk.pop(); if (seen.has(id) || !rows.has(id)) continue; seen.add(id); const d = rows.get(id).did; per.set(d, (per.get(d) || 0) + 1); for (const p of rows.get(id).sees) walk.push(p); }
    const order = [...per.entries()].filter(([d]) => d !== me).sort((a, b) => b[1] - a[1]);
    let dropped = false;
    for (const [d] of order) { const keep = heads.filter((h) => rows.get(h).did !== d); if (keep.length < heads.length) { heads = keep; dropped = true; break; } }
    if (!dropped) return { heads, fits: false };
  }
}
let st = await w.fold();
console.log('honest history before:', pastSize(st, st.stored.map((r) => r.id)), 'entries; threshold', LIMIT, 'of MAX_ENTRIES', MAXE, '| attack', ATTACK);
if (ATTACK) {
  // X: a chain from the honest heads; its last entry follows every honest head, so X's head is the only head.
  const hh = org.buildable(st, keyOf(X), w.clock);
  const k = LIMIT - pastSize(st, hh) - 4; // lands 3 under the threshold after one honest entry
  let prev = hh;
  for (let i = 0; i < k; i++) prev = [await w.sign('X chain ' + i, X, { act: 'listing', name: 'x' + i, level: 'members' }, { prev: i === k - 1 ? [...prev, ...hh] : prev, at: w.clock + i })];
  w.clock += k;
  st = await w.fold();
  console.log('X signed a chain of', k, '; X\'s head buildable for V1 (round seven P1):', org.buildable(st, keyOf(V1), w.clock).some((h) => w.rows.find((r) => r.id === h).k === X));
}
let signed = 0;
for (let step = 0; step < 200; step++) {
  const who = [V1, V2, V3][step % 3];
  st = await w.fold();
  const r = r8heads(st, keyOf(who), w.clock + 1000);
  if (!r.fits) { console.log('step', step, ': P' + who, 'cannot sign anything (own heads only, past', pastSize(st, r.heads), '>= threshold', LIMIT + ')'); break; }
  await w.sign('honest ' + step, who, { act: 'listing', name: 'n' + step, level: 'members' }, { prev: r.heads });
  signed++;
}
st = await w.fold();
const pasts = st.stored.filter((r) => w.rows.find((x) => x.id === r.id)?.k !== X).map((r) => pastSize(st, [r.id]));
console.log('honest entries signed after the attack point:', signed, '| largest honest past:', Math.max(...pasts), '| X entries inside honest pasts:', (() => { const s = new Set(); for (const r of st.stored) if (w.rows.find((x) => x.id === r.id)?.k !== X) { const walk = [r.id]; const seen = new Set(); while (walk.length) { const id = walk.pop(); if (seen.has(id)) continue; seen.add(id); const row = st.stored.find((y) => y.id === id); if (!row) continue; if (w.rows.find((x) => x.id === id)?.k === X) s.add(id); walk.push(...row.sees); } } return s.size; })());
