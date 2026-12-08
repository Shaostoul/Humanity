// v11-rules: v10-rules-fuzz.mjs on the v11 copy of the door model (pre-removal notes dropped too).
// The delivery critic's v9-delivery-fuzz generator, with two changes (rules critic, 2026-12-08): catch-up brings a
// device's missing entries in a RANDOM order (members answer in any order; an entry whose past is missing waits,
// as the model parks it), and sporadic sessions close right after Reconciling more often (darkP up to 0.8).
// Counts, per policy, runs where the removed member's door stays open 30 days or more beyond the best policy.
import { run } from './v11-rules-door.mjs';
let seed = (+(process.argv[2] || 7)) >>> 0;
const rnd = () => { seed = (seed + 0x6D2B79F5) >>> 0; let x = seed; x = Math.imul(x ^ (x >>> 15), x | 1); x ^= x + Math.imul(x ^ (x >>> 7), x | 61); return ((x ^ (x >>> 14)) >>> 0) / 4294967296; };
const ri = (a, b) => a + Math.floor(rnd() * (b - a + 1));
const pols = ['v10', 'v11_noRot', 'v10rules', 'v11', 'B_catch'];
const N = +(process.argv[3] || 3000);
const agg = Object.fromEntries(pols.map((p) => [p, { runs30: 0, maxExcess: 0, shutRuns: 0, maxShutExcess: 0, example: null }]));
const parseDays = (s) => s === 'none' ? 0 : +s.split(' ')[0];
for (let i = 0; i < N; i++) {
  const events = [{ id: 'J0', d: 0, kind: 'join' }]; const n = ri(1, 5); let day = ri(60, 120);
  for (let k = 0; k < n; k++) { day += ri(1, 25); const prior = events.filter((e) => e.kind !== 'join');
    if (!prior.length || rnd() < 0.5) events.push({ id: 'L' + k, d: day, kind: 'loss', past: ['J0'] });
    else events.push({ id: 'V' + k, d: day, kind: 'void', voids: [prior[ri(0, prior.length - 1)].id] }); }
  const mkSession = () => { const kind = ri(0, 2), p = 0.15 + rnd() * 0.7, darkP = rnd() * 0.8, cache = new Map();
    return (d) => { if (kind === 1) return d <= 400 ? { start: 1, end: 400 } : null;
      if (!cache.has(d)) { const open = kind === 0 ? true : rnd() < p; let s = null;
        if (open) { s = { start: d, end: d }; const r = rnd(); if (r < darkP / 2) s.dark = 'afterReconcile'; else if (r < darkP) s.stopAfter = events[ri(1, events.length - 1)].id; }
        cache.set(d, s); } return cache.get(d); }; };
  const perm = () => { const a = events.map((e) => e.id); for (let j = a.length - 1; j > 0; j--) { const k = ri(0, j); [a[j], a[k]] = [a[k], a[j]]; } return a; };
  const sess = { phone: mkSession(), laptop: mkSession() }; const order = { phone: perm(), laptop: perm() };
  for (const k of Object.keys(sess)) { const f = sess[k], memo = []; for (let d = 1; d <= 420; d++) memo[d] = f(d); sess[k] = (d) => memo[d]; }
  const res = {};
  for (const p of pols) res[p] = run({ events, mSends: () => true, days: 420,
    devices: { phone: { session: sess.phone, gets: () => true, catchOrder: order.phone }, laptop: { session: sess.laptop, gets: () => true, catchOrder: order.laptop } } }, p);
  const minOpen = Math.min(...pols.map((p) => parseDays(res[p].open))), minShut = Math.min(...pols.map((p) => parseDays(res[p].shut)));
  for (const p of pols) { const o = parseDays(res[p].open) - minOpen, s = parseDays(res[p].shut) - minShut, A = agg[p];
    if (o >= 30) { A.runs30++; if (!A.example) A.example = `run ${i}: events ${events.map((e) => e.id + '@' + e.d + (e.voids ? '>' + e.voids[0] : '')).join(' ')}; open ${res[p].open} vs best ${minOpen} d`; }
    A.maxExcess = Math.max(A.maxExcess, o); if (s > 0) A.shutRuns++; A.maxShutExcess = Math.max(A.maxShutExcess, s); }
}
console.log(`${N} schedules, seed ${process.argv[2] || 7}: runs where the removed member is accepted 30+ days beyond the best policy`);
for (const p of pols) { const A = agg[p]; console.log(`  ${p.padEnd(13)} runs30 ${String(A.runs30).padStart(4)}  max open excess ${String(A.maxExcess).padStart(3)} d | runs with current-M refused excess ${String(A.shutRuns).padStart(4)}, max ${A.maxShutExcess} d${A.example ? '\n      e.g. ' + A.example : ''}`); }
